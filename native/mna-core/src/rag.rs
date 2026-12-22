use axum::Json;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use flate2::read::{DeflateDecoder, ZlibDecoder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use std::io::Read;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::events::{now, sha256_hex};

pub const EMBED_DIM: usize = 256;
const MAX_INGEST_BYTES: usize = 20 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 5_000_000;
const CHUNK_CHARS: usize = 1200;
const CHUNK_OVERLAP: usize = 150;
const MAX_CHUNKS: usize = 5000;
const MAX_CONTEXT_CHARS: usize = 6000;

// ---------------------------------------------------------------------------
// Text extraction: plain text, HTML/XML, DOCX (zip+XML), PDF (best-effort streams)
// ---------------------------------------------------------------------------

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn decode_entities(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn xml_to_text(xml: &str) -> String {
    let prepared = xml
        .replace("</w:p>", "\n</w:p>")
        .replace("<w:br/>", "\n")
        .replace("<w:br />", "\n")
        .replace("<w:tab/>", "\t")
        .replace("<w:tab />", "\t");
    let mut out = String::new();
    let mut in_tag = false;
    for ch in prepared.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    normalize_text(&decode_entities(&out))
}

fn normalize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut blank_lines = 0usize;
    for line in input.lines() {
        let collapsed = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            blank_lines += 1;
            if blank_lines <= 2 && !out.is_empty() {
                out.push('\n');
            }
        } else {
            blank_lines = 0;
            out.push_str(&collapsed);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

fn read_zip_entry(bytes: &[u8], wanted: &str) -> Result<Vec<u8>, String> {
    if bytes.len() < 22 {
        return Err("zip archive is too small".to_string());
    }
    let search_start = bytes.len().saturating_sub(65_557);
    let mut eocd = None;
    let mut cursor = bytes.len() - 22;
    loop {
        if bytes[cursor..cursor + 4] == *b"PK\x05\x06" {
            eocd = Some(cursor);
            break;
        }
        if cursor == search_start {
            break;
        }
        cursor -= 1;
    }
    let eocd = eocd.ok_or_else(|| "zip end-of-central-directory not found".to_string())?;
    let entries = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as usize;
    let cd_offset = u32::from_le_bytes([
        bytes[eocd + 16],
        bytes[eocd + 17],
        bytes[eocd + 18],
        bytes[eocd + 19],
    ]) as usize;
    let mut offset = cd_offset;
    for _ in 0..entries {
        if offset + 46 > bytes.len() || bytes[offset..offset + 4] != *b"PK\x01\x02" {
            break;
        }
        let method = u16::from_le_bytes([bytes[offset + 10], bytes[offset + 11]]);
        let comp_size = u32::from_le_bytes([
            bytes[offset + 20],
            bytes[offset + 21],
            bytes[offset + 22],
            bytes[offset + 23],
        ]) as usize;
        let name_len = u16::from_le_bytes([bytes[offset + 28], bytes[offset + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[offset + 30], bytes[offset + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[offset + 32], bytes[offset + 33]]) as usize;
        let local_offset = u32::from_le_bytes([
            bytes[offset + 42],
            bytes[offset + 43],
            bytes[offset + 44],
            bytes[offset + 45],
        ]) as usize;
        let name_end = offset + 46 + name_len;
        if name_end > bytes.len() {
            break;
        }
        let name = String::from_utf8_lossy(&bytes[offset + 46..name_end]);
        if name == wanted {
            if local_offset + 30 > bytes.len()
                || bytes[local_offset..local_offset + 4] != *b"PK\x03\x04"
            {
                return Err("invalid zip local file header".to_string());
            }
            let l_name_len =
                u16::from_le_bytes([bytes[local_offset + 26], bytes[local_offset + 27]]) as usize;
            let l_extra_len =
                u16::from_le_bytes([bytes[local_offset + 28], bytes[local_offset + 29]]) as usize;
            let data_start = local_offset + 30 + l_name_len + l_extra_len;
            let data_end = data_start
                .checked_add(comp_size)
                .ok_or_else(|| "zip entry size overflow".to_string())?;
            if data_end > bytes.len() {
                return Err("zip entry data is truncated".to_string());
            }
            let data = &bytes[data_start..data_end];
            let limit = MAX_INGEST_BYTES;
            return match method {
                0 => Ok(data.to_vec()),
                8 => {
                    let decoder = DeflateDecoder::new(data);
                    let mut out = Vec::new();
                    decoder
                        .take(limit as u64 + 1)
                        .read_to_end(&mut out)
                        .map_err(|e| format!("cannot inflate docx entry: {e}"))?;
                    if out.len() > limit {
                        return Err("docx entry expands beyond the size limit".to_string());
                    }
                    Ok(out)
                }
                other => Err(format!("unsupported zip compression method {other}")),
            };
        }
        offset = offset + 46 + name_len + extra_len + comment_len;
    }
    Err(format!("zip entry '{wanted}' not found"))
}

fn extract_docx_text(bytes: &[u8]) -> Result<String, String> {
    let xml = read_zip_entry(bytes, "word/document.xml")?;
    let xml = String::from_utf8_lossy(&xml);
    Ok(xml_to_text(&xml))
}

fn extract_pdf_literal(data: &[u8], start: usize) -> (String, usize) {
    // `start` points at the opening '('.
    let mut out = Vec::new();
    let mut depth = 1usize;
    let mut i = start + 1;
    while i < data.len() && depth > 0 {
        let byte = data[i];
        match byte {
            b'\\' => {
                i += 1;
                if i >= data.len() {
                    break;
                }
                let esc = data[i];
                match esc {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    b'b' | b'f' => out.push(b' '),
                    b'(' | b')' | b'\\' => out.push(esc),
                    b'\r' => {
                        if data.get(i + 1) == Some(&b'\n') {
                            i += 1;
                        }
                    }
                    b'\n' => {}
                    b'0'..=b'7' => {
                        let mut value = (esc - b'0') as u16;
                        let mut digits = 1;
                        while digits < 3
                            && i + 1 < data.len()
                            && (b'0'..=b'7').contains(&data[i + 1])
                        {
                            i += 1;
                            value = value * 8 + (data[i] - b'0') as u16;
                            digits += 1;
                        }
                        out.push((value & 0xff) as u8);
                    }
                    other => out.push(other),
                }
            }
            b'(' => {
                depth += 1;
                out.push(b'(');
            }
            b')' => {
                depth -= 1;
                if depth > 0 {
                    out.push(b')');
                }
            }
            other => out.push(other),
        }
        i += 1;
    }
    (String::from_utf8_lossy(&out).to_string(), i)
}

fn extract_pdf_hex(data: &[u8], start: usize) -> (String, usize) {
    // `start` points at '<'; caller already excluded '<<'.
    let mut hex_digits = Vec::new();
    let mut i = start + 1;
    while i < data.len() && data[i] != b'>' {
        let b = data[i];
        if b.is_ascii_hexdigit() {
            hex_digits.push(b);
        } else if !b.is_ascii_whitespace() {
            return (String::new(), i);
        }
        i += 1;
    }
    if hex_digits.len() < 2 {
        return (String::new(), i + 1);
    }
    if hex_digits.len() % 2 == 1 {
        hex_digits.push(b'0');
    }
    let bytes: Vec<u8> = hex_digits
        .chunks(2)
        .filter_map(|pair| {
            let text = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(text, 16).ok()
        })
        .collect();
    let printable = bytes
        .iter()
        .filter(|b| **b >= 0x20 || **b == b'\n' || **b == b'\t')
        .count();
    if bytes.is_empty() || printable * 2 < bytes.len() {
        return (String::new(), i + 1);
    }
    // UTF-16BE hex strings start with FE FF (often used for CID fonts); decode as UTF-16BE.
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF && bytes.len().is_multiple_of(2) {
        let units: Vec<u16> = bytes[2..]
            .chunks(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        return (String::from_utf16_lossy(&units), i + 1);
    }
    (String::from_utf8_lossy(&bytes).to_string(), i + 1)
}

fn extract_pdf_content_text(stream: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < stream.len() {
        let byte = stream[i];
        match byte {
            b'(' => {
                let (text, next) = extract_pdf_literal(stream, i);
                out.push_str(&text);
                i = next.max(i + 1);
            }
            b'<' if stream.get(i + 1) != Some(&b'<') => {
                let (text, next) = extract_pdf_hex(stream, i);
                out.push_str(&text);
                i = next.max(i + 1);
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'*' | b'\'' | b'"' => {
                let start = i;
                while i < stream.len()
                    && (stream[i].is_ascii_alphabetic() || matches!(stream[i], b'*' | b'\'' | b'"'))
                {
                    i += 1;
                }
                let operator = &stream[start..i];
                if matches!(operator, b"Td" | b"TD" | b"T*" | b"ET" | b"'" | b"\"")
                    && !out.ends_with('\n')
                {
                    out.push('\n');
                } else if matches!(operator, b"Tj" | b"TJ")
                    && !out.is_empty()
                    && !out.ends_with(' ')
                {
                    out.push(' ');
                }
            }
            _ => {
                i += 1;
            }
        }
    }
    out
}

fn extract_pdf_text(bytes: &[u8]) -> Result<String, String> {
    let mut out = String::new();
    let mut index = 0usize;
    while let Some(relative) = find_subslice(&bytes[index..], b"stream") {
        let abs = index + relative;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after = abs + 6;
        if !prev_ok || after >= bytes.len() || !matches!(bytes[after], b'\r' | b'\n' | b' ') {
            index = after;
            continue;
        }
        let mut data_start = after;
        if bytes.get(data_start) == Some(&b'\r') {
            data_start += 1;
        }
        if bytes.get(data_start) == Some(&b'\n') {
            data_start += 1;
        }
        let Some(end_relative) = find_subslice(&bytes[data_start..], b"endstream") else {
            break;
        };
        let data_end = data_start + end_relative;
        let context_start = abs.saturating_sub(400);
        let context = String::from_utf8_lossy(&bytes[context_start..abs]);
        let compressed = context.contains("/FlateDecode") || context.contains("/Fl ");
        let data = &bytes[data_start..data_end];
        let decoded = if compressed {
            let mut buffer = Vec::new();
            if ZlibDecoder::new(data).read_to_end(&mut buffer).is_ok() {
                buffer
            } else {
                let mut fallback = Vec::new();
                let _ = DeflateDecoder::new(data).read_to_end(&mut fallback);
                fallback
            }
        } else {
            data.to_vec()
        };
        if !decoded.is_empty() {
            let text = extract_pdf_content_text(&decoded);
            let cleaned = normalize_text(&text);
            if !cleaned.is_empty() {
                out.push_str(&cleaned);
                out.push_str("\n\n");
            }
        }
        index = data_end + b"endstream".len();
        if out.len() > 5 * 1024 * 1024 {
            break;
        }
    }
    if out.trim().is_empty() {
        return Err(
            "no extractable text found in PDF (scanned/image PDFs require OCR, which is not available)"
                .to_string(),
        );
    }
    Ok(out.trim().to_string())
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "md" | "markdown" => "text/markdown",
        "html" | "htm" => "text/html",
        "json" | "jsonl" => "application/json",
        "csv" => "text/csv",
        "xml" => "application/xml",
        _ => "text/plain",
    }
}

/// Extracts UTF-8 text from a document. PDF and DOCX support is best-effort and bounded.
pub fn extract_text(bytes: &[u8], ext: &str) -> Result<String, String> {
    match ext {
        "pdf" => extract_pdf_text(bytes),
        "docx" => extract_docx_text(bytes),
        "html" | "htm" => Ok(xml_to_text(&String::from_utf8_lossy(bytes))),
        "xml" => Ok(xml_to_text(&String::from_utf8_lossy(bytes))),
        _ => {
            let probe_len = bytes.len().min(8192);
            let nul_count = bytes[..probe_len].iter().filter(|b| **b == 0).count();
            if probe_len > 0 && nul_count * 10 > probe_len {
                return Err("file appears to be binary and cannot be ingested as text".to_string());
            }
            let text = String::from_utf8_lossy(bytes).to_string();
            if text.trim().is_empty() {
                return Err("document contains no extractable text".to_string());
            }
            Ok(text)
        }
    }
}

// ---------------------------------------------------------------------------
// Chunking and local hybrid embeddings
// ---------------------------------------------------------------------------

pub fn chunk_text(text: &str, max_chars: usize, overlap: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total == 0 {
        return Vec::new();
    }
    let max_chars = max_chars.max(100);
    let overlap = overlap.min(max_chars / 2);
    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < total && chunks.len() < MAX_CHUNKS {
        let mut end = (start + max_chars).min(total);
        if end < total {
            let window_start = start + (max_chars * 3) / 4;
            if let Some(relative) = chars[window_start..end]
                .iter()
                .rposition(|c| *c == '\n' || *c == '。' || *c == '.')
            {
                let candidate = window_start + relative + 1;
                if candidate > start {
                    end = candidate;
                }
            }
        }
        let chunk: String = chars[start..end].iter().collect();
        let trimmed = chunk.trim();
        if !trimmed.is_empty() {
            chunks.push(trimmed.to_string());
        }
        if end >= total {
            break;
        }
        let next = end.saturating_sub(overlap);
        start = if next <= start { start + 1 } else { next };
    }
    chunks
}

pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            for lower in ch.to_lowercase() {
                current.push(lower);
            }
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Deterministic local feature-hashing embedding (256 dims). Used as the offline vector signal.
pub fn local_embedding(text: &str) -> Vec<f32> {
    let mut vector = vec![0f32; EMBED_DIM];
    for token in tokenize(text) {
        let digest = Sha256::digest(token.as_bytes());
        let index = u16::from_le_bytes([digest[0], digest[1]]) as usize % EMBED_DIM;
        let sign = if digest[2] & 1 == 0 { 1.0 } else { -1.0 };
        vector[index] += sign;
    }
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 0.0 {
        for value in &mut vector {
            *value /= norm;
        }
    }
    vector
}

fn encode_embedding(vector: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(vector.len() * 4);
    for value in vector {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn decode_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect()
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

// ---------------------------------------------------------------------------
// Persistence and API
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DocumentInfo {
    pub id: String,
    pub collection: String,
    pub title: String,
    pub source_path: Option<String>,
    pub content_hash: String,
    pub size_bytes: i64,
    pub mime: String,
    pub status: String,
    pub chunk_count: i64,
    pub error: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

const SELECT_DOCUMENT: &str = "SELECT id, collection, title, source_path, content_hash, size_bytes, mime, status, chunk_count, error, created_at, updated_at FROM rag_documents";

fn validate_collection(raw: Option<&str>) -> ApiResult<String> {
    let value = raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("default");
    if value.chars().count() > 64 {
        return Err(ApiError::validation(
            "collection must be at most 64 characters",
            "collection",
        ));
    }
    if !value
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
    {
        return Err(ApiError::validation(
            "collection may contain letters, digits, spaces, '-' and '_'",
            "collection",
        ));
    }
    Ok(value.to_string())
}

fn validate_query(raw: Option<&str>) -> ApiResult<String> {
    let value = raw.unwrap_or("").trim();
    if value.is_empty() || value.chars().count() > 64 {
        return Err(ApiError::validation(
            "collection must be 1-64 characters",
            "collection",
        ));
    }
    Ok(value.to_string())
}

async fn load_document(pool: &SqlitePool, id: &str) -> ApiResult<DocumentInfo> {
    let sql = format!("{SELECT_DOCUMENT} WHERE id = ?1");
    sqlx::query_as::<_, DocumentInfo>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiError::not_found("document_not_found", "Document does not exist."))
}

#[derive(Debug, Deserialize)]
pub struct IngestRequest {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub collection: Option<String>,
}

pub async fn ingest_document(
    State(state): State<AppState>,
    Json(request): Json<IngestRequest>,
) -> ApiResult<(StatusCode, Json<DocumentInfo>)> {
    let collection = validate_collection(request.collection.as_deref())?;
    let path_value = request
        .path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let text_value = request.text.as_deref().filter(|s| !s.trim().is_empty());
    if path_value.is_some() == text_value.is_some() {
        return Err(ApiError::validation(
            "Provide exactly one of 'path' or 'text'.",
            "path",
        ));
    }

    let (title, source_path, mime, raw_size, content) = if let Some(path) = path_value {
        let canonical = crate::policy::resolve_under_root(&state.config.project_root, path)
            .map_err(|reason| ApiError::forbidden("rag_path_forbidden", reason))?;
        if !canonical.is_file() {
            return Err(ApiError::validation("path is not a file", "path"));
        }
        let metadata = std::fs::metadata(&canonical).map_err(|e| {
            ApiError::validation(
                format!("cannot stat '{}': {e}", canonical.display()),
                "path",
            )
        })?;
        if metadata.len() as usize > MAX_INGEST_BYTES {
            return Err(ApiError::validation(
                "document exceeds the 20 MiB ingestion limit",
                "path",
            ));
        }
        let bytes = tokio::fs::read(&canonical)
            .await
            .map_err(|e| ApiError::internal(format!("cannot read document: {e}")))?;
        let ext = canonical
            .extension()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let extracted = extract_text(&bytes, &ext).map_err(|e| ApiError::validation(e, "path"))?;
        let title = request
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(200).collect::<String>())
            .or_else(|| {
                canonical
                    .file_name()
                    .map(|s| s.to_string_lossy().chars().take(200).collect::<String>())
            })
            .unwrap_or_else(|| "Document".to_string());
        let mime = mime_for_ext(&ext).to_string();
        (
            title,
            Some(canonical.to_string_lossy().to_string()),
            mime,
            bytes.len() as i64,
            extracted,
        )
    } else {
        let text = text_value.unwrap_or("");
        if text.chars().count() > MAX_TEXT_CHARS {
            return Err(ApiError::validation(
                "text exceeds the 5,000,000 character limit",
                "text",
            ));
        }
        let title = request
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(200).collect::<String>())
            .unwrap_or_else(|| "Pasted text".to_string());
        (
            title,
            None,
            "text/plain".to_string(),
            text.len() as i64,
            text.to_string(),
        )
    };

    let content = if content.chars().count() > MAX_TEXT_CHARS {
        content.chars().take(MAX_TEXT_CHARS).collect::<String>()
    } else {
        content
    };
    let content_hash = sha256_hex(&content);

    // Deduplicate identical content within a collection.
    let existing_id: Option<String> = sqlx::query_scalar(
        "SELECT id FROM rag_documents WHERE collection = ?1 AND content_hash = ?2 AND status = 'ingested' LIMIT 1",
    )
    .bind(&collection)
    .bind(&content_hash)
    .fetch_optional(&state.pool)
    .await?;
    if let Some(existing_id) = existing_id {
        return Ok((
            StatusCode::OK,
            Json(load_document(&state.pool, &existing_id).await?),
        ));
    }

    let chunks = chunk_text(&content, CHUNK_CHARS, CHUNK_OVERLAP);
    if chunks.is_empty() {
        return Err(ApiError::validation(
            "document contains no extractable text",
            "path",
        ));
    }
    let id = format!("doc_{}", &uuid::Uuid::new_v4().simple().to_string()[..16]);
    let timestamp = now();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO rag_documents (id, collection, title, source_path, content_hash, size_bytes, mime, status, chunk_count, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,'ingested',?8,?9,?9)",
    )
    .bind(&id)
    .bind(&collection)
    .bind(&title)
    .bind(&source_path)
    .bind(&content_hash)
    .bind(raw_size)
    .bind(&mime)
    .bind(chunks.len() as i64)
    .bind(timestamp)
    .execute(&mut *tx)
    .await?;
    for (index, chunk) in chunks.iter().enumerate() {
        let embedding = encode_embedding(&local_embedding(chunk));
        sqlx::query(
            "INSERT INTO rag_chunks (id, document_id, chunk_index, content, char_count, embedding) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(format!("chk_{}", &uuid::Uuid::new_v4().simple().to_string()[..16]))
        .bind(&id)
        .bind(index as i64)
        .bind(chunk)
        .bind(chunk.chars().count() as i64)
        .bind(embedding)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    state
        .emit(
            None,
            None,
            "rag.ingested",
            json!({"document_id": id, "title": title, "collection": collection, "chunk_count": chunks.len()}),
        )
        .await?;
    let document = load_document(&state.pool, &id).await?;
    Ok((StatusCode::CREATED, Json(document)))
}

#[derive(Debug, Deserialize)]
pub struct ListDocumentsQuery {
    #[serde(default)]
    pub collection: Option<String>,
}

pub async fn list_documents(
    State(state): State<AppState>,
    Query(query): Query<ListDocumentsQuery>,
) -> ApiResult<Json<Vec<DocumentInfo>>> {
    let collection = query
        .collection
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let documents: Vec<DocumentInfo> = if let Some(collection) = collection {
        let sql = format!("{SELECT_DOCUMENT} WHERE collection = ?1 ORDER BY created_at DESC, id");
        sqlx::query_as(&sql)
            .bind(collection)
            .fetch_all(&state.pool)
            .await?
    } else {
        let sql = format!("{SELECT_DOCUMENT} ORDER BY created_at DESC, id");
        sqlx::query_as(&sql).fetch_all(&state.pool).await?
    };
    Ok(Json(documents))
}

pub async fn get_document(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let document = load_document(&state.pool, &id).await?;
    #[derive(FromRow)]
    struct ChunkPreview {
        chunk_index: i64,
        char_count: i64,
        preview: String,
    }
    let chunks: Vec<ChunkPreview> = sqlx::query_as(
        "SELECT chunk_index, char_count, substr(content, 1, 200) AS preview FROM rag_chunks WHERE document_id = ?1 ORDER BY chunk_index LIMIT 50",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;
    let chunks: Vec<Value> = chunks
        .into_iter()
        .map(|c| json!({"chunk_index": c.chunk_index, "char_count": c.char_count, "preview": c.preview}))
        .collect();
    Ok(Json(json!({"document": document, "chunks": chunks})))
}

pub async fn delete_document(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> ApiResult<Json<Value>> {
    let _ = load_document(&state.pool, &id).await?;
    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM rag_chunks WHERE document_id = ?1")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM rag_documents WHERE id = ?1")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    state
        .emit(None, None, "rag.deleted", json!({"document_id": id}))
        .await?;
    Ok(Json(json!({
        "deleted": true,
        "id": id,
        "note": "Removed from the knowledge base only; the source file was not modified."
    })))
}

#[derive(Debug, Clone, Serialize)]
pub struct RagHit {
    pub document_id: String,
    pub title: String,
    pub collection: String,
    pub source_path: Option<String>,
    pub chunk_index: i64,
    pub content: String,
    pub score: f64,
    pub vector_score: f64,
    pub keyword_score: f64,
}

#[derive(FromRow)]
struct ChunkRow {
    chunk_id: String,
    document_id: String,
    chunk_index: i64,
    content: String,
    embedding: Option<Vec<u8>>,
    title: String,
    collection: String,
    source_path: Option<String>,
}

pub async fn retrieve(
    pool: &SqlitePool,
    query: &str,
    collection: Option<&str>,
    limit: i64,
) -> ApiResult<Vec<RagHit>> {
    let limit = limit.clamp(1, 20);
    let collection_filter = collection.map(str::trim).filter(|s| !s.is_empty());
    let tokens: Vec<String> = tokenize(query).into_iter().take(24).collect();
    if tokens.is_empty() {
        return Ok(Vec::new());
    }

    // Keyword candidates via FTS5 (bm25), ordered best-first.
    let match_query = tokens
        .iter()
        .map(|token| format!("\"{}\"", token.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" OR ");
    let fts_rows: Vec<(String, f64)> = if let Some(collection) = collection_filter {
        sqlx::query_as(
            "SELECT c.id, bm25(rag_chunks_fts) FROM rag_chunks_fts JOIN rag_chunks c ON c.rowid = rag_chunks_fts.rowid JOIN rag_documents d ON d.id = c.document_id WHERE rag_chunks_fts MATCH ?1 AND d.collection = ?2 ORDER BY bm25(rag_chunks_fts) LIMIT 50",
        )
        .bind(&match_query)
        .bind(collection)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT c.id, bm25(rag_chunks_fts) FROM rag_chunks_fts JOIN rag_chunks c ON c.rowid = rag_chunks_fts.rowid WHERE rag_chunks_fts MATCH ?1 ORDER BY bm25(rag_chunks_fts) LIMIT 50",
        )
        .bind(&match_query)
        .fetch_all(pool)
        .await?
    };
    let mut keyword_scores: std::collections::HashMap<String, f64> =
        std::collections::HashMap::new();
    for (position, (chunk_id, _rank)) in fts_rows.into_iter().enumerate() {
        keyword_scores.insert(chunk_id, 1.0 / (1.0 + position as f64 * 0.25));
    }

    // Vector candidates via deterministic local embeddings over the collection.
    let chunks: Vec<ChunkRow> = if let Some(collection) = collection_filter {
        sqlx::query_as(
            "SELECT c.id AS chunk_id, c.document_id, c.chunk_index, c.content, c.embedding, d.title, d.collection, d.source_path FROM rag_chunks c JOIN rag_documents d ON d.id = c.document_id WHERE d.collection = ?1 LIMIT 20000",
        )
        .bind(collection)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT c.id AS chunk_id, c.document_id, c.chunk_index, c.content, c.embedding, d.title, d.collection, d.source_path FROM rag_chunks c JOIN rag_documents d ON d.id = c.document_id LIMIT 20000",
        )
        .fetch_all(pool)
        .await?
    };
    let query_embedding = local_embedding(query);
    let mut hits: Vec<RagHit> = Vec::new();
    for chunk in chunks {
        let vector_score = chunk
            .embedding
            .as_deref()
            .map(decode_embedding)
            .map(|embedding| cosine(&query_embedding, &embedding) as f64)
            .unwrap_or(0.0)
            .max(0.0);
        let keyword_score = keyword_scores.get(&chunk.chunk_id).copied().unwrap_or(0.0);
        if vector_score <= 0.0 && keyword_score <= 0.0 {
            continue;
        }
        let score = 0.65 * vector_score + 0.35 * keyword_score;
        if score < 0.02 {
            continue;
        }
        hits.push(RagHit {
            document_id: chunk.document_id,
            title: chunk.title,
            collection: chunk.collection,
            source_path: chunk.source_path,
            chunk_index: chunk.chunk_index,
            content: chunk.content,
            score: (score * 10000.0).round() / 10000.0,
            vector_score: (vector_score * 10000.0).round() / 10000.0,
            keyword_score: (keyword_score * 10000.0).round() / 10000.0,
        });
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.document_id.cmp(&b.document_id))
            .then_with(|| a.chunk_index.cmp(&b.chunk_index))
    });
    hits.truncate(limit as usize);
    Ok(hits)
}

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    pub query: String,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(default)]
    pub limit: Option<i64>,
}

pub async fn query_knowledge(
    State(state): State<AppState>,
    Json(request): Json<QueryRequest>,
) -> ApiResult<Json<Value>> {
    let query = request.query.trim();
    if query.is_empty() || query.chars().count() > 4000 {
        return Err(ApiError::validation(
            "query must be non-empty and at most 4000 characters",
            "query",
        ));
    }
    let collection = match request
        .collection
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => Some(validate_query(Some(raw))?),
        None => None,
    };
    let hits = retrieve(
        &state.pool,
        query,
        collection.as_deref(),
        request.limit.unwrap_or(5),
    )
    .await?;
    Ok(Json(json!({
        "query": query,
        "collection": collection,
        "count": hits.len(),
        "hits": hits,
    })))
}

/// Formats retrieved chunks into a bounded, citation-numbered context block for chat.
pub async fn context_for_chat(
    pool: &SqlitePool,
    query: &str,
    collection: Option<&str>,
    limit: i64,
) -> ApiResult<Option<(String, Vec<RagHit>)>> {
    let hits = retrieve(pool, query, collection, limit).await?;
    if hits.is_empty() {
        return Ok(None);
    }
    let mut context = String::new();
    for (index, hit) in hits.iter().enumerate() {
        let entry = format!(
            "[{}] {} (collection: {}, chunk {})\n{}\n\n",
            index + 1,
            hit.title,
            hit.collection,
            hit.chunk_index,
            hit.content
        );
        if context.len() + entry.len() > MAX_CONTEXT_CHARS {
            break;
        }
        context.push_str(&entry);
    }
    Ok(Some((context, hits)))
}
