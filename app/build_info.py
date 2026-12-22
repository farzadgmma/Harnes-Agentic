from __future__ import annotations

import os
import subprocess
import tomllib
from functools import lru_cache
from pathlib import Path
from typing import Any

from .platform.database import SCHEMA_VERSION

ROOT = Path(__file__).resolve().parents[1]


@lru_cache(maxsize=1)
def _package_version() -> str:
    try:
        with (ROOT / "pyproject.toml").open("rb") as stream:
            project = tomllib.load(stream).get("project", {})
        return str(project.get("version") or "0+unknown")
    except (OSError, tomllib.TOMLDecodeError):
        return "0+unknown"


def _git_metadata() -> tuple[str | None, bool | None]:
    try:
        commit = subprocess.run(
            ["git", "rev-parse", "--short=12", "HEAD"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=2,
            check=True,
        ).stdout.strip()
        status = subprocess.run(
            ["git", "status", "--porcelain", "--untracked-files=normal"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=2,
            check=True,
        ).stdout
        return commit or None, bool(status.strip())
    except (OSError, subprocess.SubprocessError):
        return None, None


APP_VERSION = _package_version()


def get_build_info() -> dict[str, Any]:
    commit, dirty = _git_metadata()
    version = _package_version()
    build_id = os.environ.get("MNA_BUILD_ID", "").strip() or commit or version
    return {
        "product": "MNA Studio",
        "version": version,
        "build_id": build_id,
        "commit": commit,
        "dirty": dirty,
        "schema_version": SCHEMA_VERSION,
    }
