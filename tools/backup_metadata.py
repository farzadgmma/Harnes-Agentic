from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import tempfile
import tomllib
import zipfile
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"
DEFAULT_DESTINATION = Path(os.environ.get("MNA_BACKUP_DIR", r"I:\MNA-Backups\Harnes-Agentic"))
SECRET_KEYS = ("api_key", "apikey", "access_token", "refresh_token", "client_secret", "password", "passwd", "secret", "authorization", "private_key", "runtime_key", "cookie")
SECRET_ASSIGNMENT = re.compile(r"(?i)(api[_-]?key|access[_-]?token|refresh[_-]?token|client[_-]?secret|password|passwd|secret|authorization)(\s*[:=]\s*)([^\s,;\"']+)")
BEARER = re.compile(r"(?i)\bBearer\s+[A-Za-z0-9._~+/=-]+")
KNOWN_TOKEN = re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9_-]{16,})\b")
URL_CREDENTIALS = re.compile(r"(?i)(https?://)[^/@\s:]+:[^/@\s]+@")


def redact_text(value: str) -> str:
    value = BEARER.sub("Bearer [REDACTED]", value)
    value = SECRET_ASSIGNMENT.sub(r"\1\2[REDACTED]", value)
    value = KNOWN_TOKEN.sub("[REDACTED_TOKEN]", value)
    value = URL_CREDENTIALS.sub(r"\1[REDACTED]@", value)
    return value


def sanitise(value: Any, key: str | None = None) -> Any:
    key_name = (key or "").lower().replace("-", "_")
    if any(secret in key_name for secret in SECRET_KEYS):
        return "[REDACTED]"
    if isinstance(value, dict):
        return {str(k): sanitise(v, str(k)) for k, v in value.items()}
    if isinstance(value, list):
        if key_name == "args":
            output = []
            redact_next = False
            for item in value:
                text = str(item)
                if redact_next:
                    output.append("[REDACTED]")
                    redact_next = False
                elif text.lower() in ("--api-key", "--token", "--secret", "--password", "--authorization"):
                    output.append(text)
                    redact_next = True
                elif re.match(r"(?i)^--(?:api-key|token|secret|password|authorization)=", text):
                    output.append(text.split("=", 1)[0] + "=[REDACTED]")
                else:
                    output.append(sanitise(item))
            return output
        return [sanitise(item) for item in value]
    if isinstance(value, str):
        return redact_text(value)
    return value


def read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def session_index() -> dict[str, Any]:
    rows = []
    directory = DATA / "sessions"
    if directory.exists():
        for path in sorted(directory.glob("*.json")):
            try:
                session = read_json(path)
                roles = Counter(str(message.get("role", "unknown")) for message in session.get("messages", []) if isinstance(message, dict))
                rows.append({
                    "id": str(session.get("id") or path.stem),
                    "created_at": session.get("created_at"),
                    "updated_at": session.get("updated_at"),
                    "message_count": sum(roles.values()),
                    "role_counts": dict(sorted(roles.items())),
                })
            except (OSError, ValueError, TypeError):
                rows.append({"id": path.stem, "metadata_status": "unreadable"})
    return {"session_count": len(rows), "sessions": rows, "transcript_bodies_included": False}


def runtime_summary() -> dict[str, Any]:
    path = DATA / "model-runtime.json"
    if not path.exists():
        return {"runtime_state_present": False}
    try:
        raw = read_json(path)
    except (OSError, ValueError):
        return {"runtime_state_present": True, "metadata_status": "unreadable"}
    model_path = str(raw.get("model_path") or "")
    return {
        "runtime_state_present": True,
        "model_filename": Path(model_path).name if model_path else None,
        "port": raw.get("port"),
        "started_at": raw.get("started_at"),
        "pid_included": False,
        "launch_arguments_included": False,
    }


def create_snapshot() -> dict[str, Any]:
    config_path = DATA / "config.json"
    if not config_path.is_file():
        raise FileNotFoundError("The local MNA configuration file is missing.")
    config = sanitise(read_json(config_path))
    config_text = json.dumps(config, ensure_ascii=False, indent=2).encode("utf-8")
    sessions_text = json.dumps(session_index(), ensure_ascii=False, indent=2).encode("utf-8")
    runtime_text = json.dumps(runtime_summary(), ensure_ascii=False, indent=2).encode("utf-8")
    try:
        with (ROOT / "pyproject.toml").open("rb") as stream:
            version = str(tomllib.load(stream).get("project", {}).get("version", "unknown"))
    except (OSError, tomllib.TOMLDecodeError):
        version = "unknown"
    try:
        commit = subprocess.run(["git", "rev-parse", "--short=12", "HEAD"], cwd=ROOT, capture_output=True, text=True, timeout=2, check=True).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        commit = None
    return {
        "snapshot/config.redacted.json": config_text,
        "snapshot/sessions.index.json": sessions_text,
        "snapshot/model-runtime.summary.json": runtime_text,
        "snapshot/about.json": json.dumps({
            "created_at": datetime.now(timezone.utc).isoformat(),
            "project_version": version,
            "git_commit": commit or None,
            "scope": "redacted application metadata; no transcript bodies, runtime keys, logs, cache or process IDs",
        }, ensure_ascii=False, indent=2).encode("utf-8"),
    }


def create_and_verify(destination: Path) -> tuple[Path, int]:
    destination.mkdir(parents=True, exist_ok=True)
    files = create_snapshot()
    checksums = {name: hashlib.sha256(content).hexdigest() for name, content in files.items()}
    manifest = {
        "format": "mna-metadata-backup-v1",
        "file_count": len(files),
        "sha256": checksums,
        "restore_scope": "metadata-only; session transcript bodies and secrets are intentionally excluded",
    }
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S")
    archive = destination / f"mna-metadata-{stamp}.zip"
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as bundle:
        for name, content in files.items():
            bundle.writestr(name, content)
        bundle.writestr("manifest.json", json.dumps(manifest, ensure_ascii=False, indent=2).encode("utf-8"))

    with tempfile.TemporaryDirectory(prefix="mna-backup-verify-", dir=destination) as temp_dir:
        with zipfile.ZipFile(archive, "r") as bundle:
            if bundle.testzip() is not None:
                raise RuntimeError("Backup ZIP integrity check failed.")
            extracted = Path(temp_dir)
            bundle.extractall(extracted)
        restored_manifest = read_json(Path(temp_dir) / "manifest.json")
        for name, expected_hash in restored_manifest["sha256"].items():
            restored = (Path(temp_dir) / name).read_bytes()
            if hashlib.sha256(restored).hexdigest() != expected_hash:
                raise RuntimeError(f"Backup restore hash mismatch: {name}")
            json.loads(restored.decode("utf-8"))
    return archive, len(files)


def main() -> int:
    parser = argparse.ArgumentParser(description="Create and integrity-check a redacted MNA metadata snapshot.")
    parser.add_argument("--destination", type=Path, default=DEFAULT_DESTINATION)
    args = parser.parse_args()
    archive, count = create_and_verify(args.destination)
    print(f"backup_archive={archive}")
    print(f"metadata_files={count}")
    print(f"archive_bytes={archive.stat().st_size}")
    print("archive_integrity_verified=true")
    print("full_transcript_backup=false")
    print("live_application_restore_performed=false")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
