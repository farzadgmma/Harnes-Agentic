from __future__ import annotations
import re, sys, graphlib, collections
from pathlib import Path
from data_reqs import REQS
import data_tasks as D
from render import validate_data, validate_evidence

ROOT = Path(__file__).resolve().parents[2]
errors = []
errors.extend(validate_data())
errors.extend(validate_evidence())
# Generated deliverables must exist and be non-empty.
for p in [
    ROOT / "docs/requirements/REQUIREMENTS.md",
    ROOT / "docs/delivery/BACKLOG.md",
    ROOT / "docs/delivery/backlog.csv",
    ROOT / "docs/delivery/MILESTONES.md",
    ROOT / "docs/delivery/EVIDENCE-MATRIX.md",
    ROOT / "docs/delivery/evidence-matrix.csv",
]:
    if not p.exists() or p.stat().st_size == 0:
        errors.append(f"missing/empty deliverable: {p.relative_to(ROOT)}")
# Markdown whitespace and LF checks across documentation, excluding archives.
for p in (ROOT / "docs").rglob("*.md"):
    raw = p.read_bytes()
    if b"\r\n" in raw:
        errors.append(f"CRLF found: {p.relative_to(ROOT)}")
    text = raw.decode("utf-8")
    for no, line in enumerate(text.splitlines(), 1):
        if line.rstrip() != line:
            errors.append(f"trailing whitespace: {p.relative_to(ROOT)}:{no}")
# Local links in markdown, ignoring external URLs, fragments and non-markdown assets.
link_re = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
for p in (ROOT / "docs").rglob("*.md"):
    text = p.read_text(encoding="utf-8")
    for raw in link_re.findall(text):
        target = raw.strip().split("#", 1)[0]
        if (
            not target
            or re.match(r"^[a-z]+://", target, re.I)
            or target.startswith("mailto:")
        ):
            continue
        target = target.replace("%20", " ")
        if not (p.parent / target).resolve().exists():
            errors.append(f"broken link: {p.relative_to(ROOT)} -> {target}")
if errors:
    print("DOC VALIDATION FAILED")
    for e in errors:
        print(" -", e)
    raise SystemExit(1)
print(
    f"DOC VALIDATION PASSED: {len(REQS)} requirements, {len(D.T)} tasks, {len(D.MILESTONES)} milestones; DAG acyclic; refs complete; links/whitespace clean"
)
