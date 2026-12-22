use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Allow,
    Ask,
    Deny,
}

#[derive(Debug, Clone, Serialize)]
pub struct PolicyEvaluation {
    pub tool: String,
    pub action: String,
    pub decision: Decision,
    pub rule_id: String,
    pub reason: String,
    pub hard_deny: bool,
    pub canonical_target: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CanonicalArguments {
    pub json: String,
    pub hash: String,
    pub canonical_target: Option<String>,
}

/// Canonicalizes tool arguments into deterministic JSON (sorted object keys) and hashes it.
pub fn canonical_arguments(arguments: &Value) -> CanonicalArguments {
    let normalized = normalize_json(arguments);
    let json = normalized.to_string();
    let hash = crate::events::sha256_hex(&json);
    let target = normalized
        .get("path")
        .and_then(|v| v.as_str())
        .or_else(|| normalized.get("cwd").and_then(|v| v.as_str()))
        .map(|s| s.to_string());
    CanonicalArguments {
        json,
        hash,
        canonical_target: target,
    }
}

fn normalize_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = serde_json::Map::new();
            for key in keys {
                out.insert(key.clone(), normalize_json(&map[key]));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(normalize_json).collect()),
        other => other.clone(),
    }
}

pub fn tool_action(tool: &str) -> &'static str {
    match tool {
        "fs_list" | "fs_read" | "fs_grep" | "git_status" | "git_diff" | "git_log" => "read",
        "fs_write" => "write",
        "shell_run" | "mcp_call" => "exec",
        _ => "unknown",
    }
}

/// Resolves a user-supplied path strictly inside `root`, including for not-yet-existing files.
/// Canonicalization resolves symlinks, so symlink escapes are rejected as well.
pub fn resolve_under_root(root: &Path, candidate: &str) -> Result<PathBuf, String> {
    if candidate.is_empty() {
        return Err("path must not be empty".to_string());
    }
    if candidate.contains('\0') {
        return Err("path contains a null byte".to_string());
    }
    let root_canon = root
        .canonicalize()
        .map_err(|e| format!("project root '{}' cannot be resolved: {e}", root.display()))?;
    let raw = Path::new(candidate);
    let joined = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        root_canon.join(raw)
    };

    if joined.exists() {
        let canon = joined
            .canonicalize()
            .map_err(|e| format!("path cannot be resolved: {e}"))?;
        if !canon.starts_with(&root_canon) {
            return Err("path resolves outside the project root".to_string());
        }
        return Ok(canon);
    }

    // Walk up to the deepest existing ancestor and validate it, then re-append normal components.
    let mut ancestor: &Path = joined.as_path();
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    while !ancestor.exists() {
        let Some(name) = ancestor.file_name() else {
            return Err("path has no resolvable ancestor inside the project root".to_string());
        };
        suffix.push(name.to_os_string());
        match ancestor.parent() {
            Some(parent) => ancestor = parent,
            None => return Err("path has no resolvable ancestor".to_string()),
        }
    }
    let ancestor_canon = ancestor
        .canonicalize()
        .map_err(|e| format!("path ancestor cannot be resolved: {e}"))?;
    if !ancestor_canon.starts_with(&root_canon) {
        return Err("path resolves outside the project root".to_string());
    }
    let mut result = ancestor_canon;
    for part in suffix.into_iter().rev() {
        let part_path = Path::new(&part);
        let mut comps = part_path.components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(name)), None) => result.push(name),
            _ => return Err("path contains an unsafe component".to_string()),
        }
    }
    if !result.starts_with(&root_canon) {
        return Err("path resolves outside the project root".to_string());
    }
    Ok(result)
}

fn command_hard_deny(command: &str) -> Option<&'static str> {
    let lower = command.to_lowercase();
    // Protect running processes (including the user's local inference server) and host integrity.
    const PATTERNS: &[(&str, &str)] = &[
        (
            "stop-process",
            "terminating processes is hard-denied to protect running local services",
        ),
        (
            "taskkill",
            "terminating processes is hard-denied to protect running local services",
        ),
        (
            "kill ",
            "terminating processes is hard-denied to protect running local services",
        ),
        ("shutdown", "power-state changes are hard-denied"),
        ("restart-computer", "power-state changes are hard-denied"),
        ("stop-computer", "power-state changes are hard-denied"),
        ("format ", "disk formatting is hard-denied"),
        ("diskpart", "disk partitioning is hard-denied"),
        ("bcdedit", "boot configuration changes are hard-denied"),
        ("remove-item -recurse", "recursive deletion is hard-denied"),
        ("rm -rf /", "recursive root deletion is hard-denied"),
        ("del /s", "recursive deletion is hard-denied"),
        ("rd /s", "recursive deletion is hard-denied"),
        ("reg delete", "registry deletion is hard-denied"),
        ("net user", "account modification is hard-denied"),
        (
            "set-executionpolicy",
            "host security policy changes are hard-denied",
        ),
        ("invoke-expression", "dynamic code execution is hard-denied"),
        ("iex ", "dynamic code execution is hard-denied"),
        ("downloadstring", "remote payload execution is hard-denied"),
    ];
    PATTERNS
        .iter()
        .find(|(pattern, _)| lower.contains(pattern))
        .map(|(_, reason)| *reason)
}

/// Evaluates the built-in policy: hard-deny first, then explicit allow, then ask, then default deny.
pub fn evaluate(project_root: &Path, tool: &str, arguments: &Value) -> PolicyEvaluation {
    let action = tool_action(tool);

    let is_fs_tool = matches!(tool, "fs_list" | "fs_read" | "fs_write" | "fs_grep");
    let mut canonical_target: Option<String> = None;

    if is_fs_tool {
        let candidate = arguments.get("path").and_then(|v| v.as_str()).unwrap_or(
            if tool == "fs_list" || tool == "fs_grep" {
                "."
            } else {
                ""
            },
        );
        match resolve_under_root(project_root, candidate) {
            Ok(resolved) => canonical_target = Some(resolved.to_string_lossy().to_string()),
            Err(reason) => {
                return PolicyEvaluation {
                    tool: tool.to_string(),
                    action: action.to_string(),
                    decision: Decision::Deny,
                    rule_id: "hard_deny.path_confinement".to_string(),
                    reason,
                    hard_deny: true,
                    canonical_target: None,
                };
            }
        }
    }

    if tool == "git_diff"
        && let Some(path) = arguments.get("path").and_then(|v| v.as_str())
    {
        match resolve_under_root(project_root, path) {
            Ok(resolved) => canonical_target = Some(resolved.to_string_lossy().to_string()),
            Err(reason) => {
                return PolicyEvaluation {
                    tool: tool.to_string(),
                    action: action.to_string(),
                    decision: Decision::Deny,
                    rule_id: "hard_deny.path_confinement".to_string(),
                    reason,
                    hard_deny: true,
                    canonical_target: None,
                };
            }
        }
    }

    if tool == "shell_run" {
        let command = arguments
            .get("command")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if let Some(reason) = command_hard_deny(command) {
            return PolicyEvaluation {
                tool: tool.to_string(),
                action: action.to_string(),
                decision: Decision::Deny,
                rule_id: "hard_deny.destructive_shell".to_string(),
                reason: reason.to_string(),
                hard_deny: true,
                canonical_target: None,
            };
        }
        if let Some(cwd) = arguments.get("cwd").and_then(|v| v.as_str()) {
            match resolve_under_root(project_root, cwd) {
                Ok(resolved) => canonical_target = Some(resolved.to_string_lossy().to_string()),
                Err(reason) => {
                    return PolicyEvaluation {
                        tool: tool.to_string(),
                        action: action.to_string(),
                        decision: Decision::Deny,
                        rule_id: "hard_deny.path_confinement".to_string(),
                        reason,
                        hard_deny: true,
                        canonical_target: None,
                    };
                }
            }
        } else {
            canonical_target = Some(project_root.to_string_lossy().to_string());
        }
    }

    let (decision, rule_id, reason) = match (tool, action) {
        ("fs_list" | "fs_read" | "fs_grep" | "git_status" | "git_diff" | "git_log", "read") => (
            Decision::Allow,
            "allow.read_only_tools",
            "Read-only workspace inspection is allowed.",
        ),
        ("fs_write", "write") => (
            Decision::Ask,
            "ask.fs_write",
            "Writing workspace files requires explicit approval bound to the canonical arguments.",
        ),
        ("shell_run", "exec") => (
            Decision::Ask,
            "ask.shell_exec",
            "Shell execution requires explicit approval bound to the exact command.",
        ),
        ("mcp_call", "exec") => (
            Decision::Ask,
            "ask.mcp_call",
            "MCP tool calls require explicit approval bound to the complete server, tool and arguments.",
        ),
        _ => (
            Decision::Deny,
            "default_deny",
            "No policy rule allows this tool; default-deny applies.",
        ),
    };

    PolicyEvaluation {
        tool: tool.to_string(),
        action: action.to_string(),
        decision,
        rule_id: rule_id.to_string(),
        reason: reason.to_string(),
        hard_deny: false,
        canonical_target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn root() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mna-policy-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    #[test]
    fn read_tools_allowed_and_write_asks() {
        let root = root();
        let list = evaluate(&root, "fs_list", &json!({"path": "."}));
        assert_eq!(list.decision, Decision::Allow);
        let write = evaluate(&root, "fs_write", &json!({"path": "a.txt", "content": "x"}));
        assert_eq!(write.decision, Decision::Ask);
        assert_eq!(write.rule_id, "ask.fs_write");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn path_traversal_is_hard_denied() {
        let root = root();
        let ev = evaluate(&root, "fs_read", &json!({"path": "../outside.txt"}));
        assert_eq!(ev.decision, Decision::Deny);
        assert!(ev.hard_deny);
        let abs = evaluate(&root, "fs_read", &json!({"path": "C:\\Windows\\win.ini"}));
        assert_eq!(abs.decision, Decision::Deny);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn destructive_shell_is_hard_denied() {
        let root = root();
        for cmd in [
            "Stop-Process -Id 8656",
            "taskkill /PID 8656 /F",
            "Remove-Item -Recurse C:\\",
            "shutdown /s",
        ] {
            let ev = evaluate(&root, "shell_run", &json!({"command": cmd}));
            assert_eq!(
                ev.decision,
                Decision::Deny,
                "command should be denied: {cmd}"
            );
            assert!(ev.hard_deny);
        }
        let ok = evaluate(&root, "shell_run", &json!({"command": "Get-ChildItem"}));
        assert_eq!(ok.decision, Decision::Ask);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn unknown_tool_is_default_denied() {
        let root = root();
        let ev = evaluate(&root, "mystery_tool", &json!({}));
        assert_eq!(ev.decision, Decision::Deny);
        assert!(!ev.hard_deny);
        assert_eq!(ev.rule_id, "default_deny");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn parse_model_output_handles_fences_and_prose() {
        use crate::agent::{ModelDecision, parse_model_output};
        match parse_model_output(
            "```json\n{\"tool\":\"fs_list\",\"arguments\":{\"path\":\".\"}}\n```",
        ) {
            ModelDecision::Tool(call) => {
                assert_eq!(call.tool, "fs_list");
                assert_eq!(call.arguments["path"], ".");
            }
            other => panic!("expected tool call, got {other:?}"),
        }
        match parse_model_output("{\"final\":\"all done\"}") {
            ModelDecision::Final(answer) => assert_eq!(answer, "all done"),
            other => panic!("expected final, got {other:?}"),
        }
        match parse_model_output(
            "I will check: {\"tool\":\"fs_read\",\"arguments\":{\"path\":\"a.txt\"}} thanks",
        ) {
            ModelDecision::Tool(call) => assert_eq!(call.tool, "fs_read"),
            other => panic!("expected embedded tool call, got {other:?}"),
        }
        match parse_model_output("plain prose answer") {
            ModelDecision::PlainText(text) => assert_eq!(text, "plain prose answer"),
            other => panic!("expected plain text, got {other:?}"),
        }
    }

    #[test]
    fn canonical_arguments_are_key_order_independent() {
        let a = canonical_arguments(&json!({"b": 1, "a": {"z": 2, "y": 3}}));
        let b = canonical_arguments(&json!({"a": {"y": 3, "z": 2}, "b": 1}));
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.json, b.json);
    }

    #[test]
    fn new_file_under_root_is_resolved() {
        let root = root();
        let resolved = resolve_under_root(&root, "sub/new.txt").unwrap();
        assert!(resolved.starts_with(&root));
        let escaped = resolve_under_root(&root, "../evil.txt");
        assert!(escaped.is_err());
        let _ = std::fs::remove_dir_all(root);
    }
}
