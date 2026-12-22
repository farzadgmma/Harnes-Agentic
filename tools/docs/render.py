from __future__ import annotations
import csv, io, re, sys, collections, graphlib
from pathlib import Path
from data_reqs import REQS
import data_tasks as D
import data_evidence as E

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
REQ_OUT = DOCS / "requirements" / "REQUIREMENTS.md"
BACKLOG_OUT = DOCS / "delivery" / "BACKLOG.md"
CSV_OUT = DOCS / "delivery" / "backlog.csv"
MILESTONE_OUT = DOCS / "delivery" / "MILESTONES.md"
EVIDENCE_OUT = DOCS / "delivery" / "EVIDENCE-MATRIX.md"
EVIDENCE_CSV_OUT = DOCS / "delivery" / "evidence-matrix.csv"
OWNER = "شرکت مبتکران نیک افزار"
TASK_FIELDS = (
    "id",
    "title",
    "priority",
    "size",
    "milestone",
    "depends_on",
    "legacy_id",
    "requirements",
    "acceptance",
)
MILESTONE_FIELDS = ("id", "title", "objective", "exit_criteria", "out_of_scope")
SIZE_POINTS = {
    "XS": 1,
    "S": 2,
    "M": 4,
    "L": 8,
}  # Relative planning points, not elapsed time.
PRIORITY = {"M": "Must", "S": "Should", "C": "Could"}
VERIFY = {"T": "Test", "I": "Inspection", "D": "Demonstration", "A": "Analysis"}


def front(title, doc_id, lang="fa"):
    return f'---\ntitle: "{title}"\ndoc_id: {doc_id}\ndoc_type: delivery\nstatus: Active\nowner: "{OWNER}"\nlang: {lang}\nversion: 1.0.0\nlast_reviewed: 2026-12-19\ngenerated: true\ngenerator: tools/docs/render.py\n---\n\n'


def validate_data():
    errors = []
    ids = [x[0] for x in D.T]
    if len(ids) != len(set(ids)):
        errors.append("duplicate task ID")
    reqids = [x[0] for x in REQS]
    if len(reqids) != len(set(reqids)):
        errors.append("duplicate requirement ID")
    for i, x in enumerate(D.T):
        if len(x) != len(TASK_FIELDS):
            errors.append(
                f"{x[0]}: expected {len(TASK_FIELDS)} task fields, got {len(x)}"
            )
            continue
        if x[2] not in ("P0", "P1", "P2"):
            errors.append(f"{x[0]}: invalid priority {x[2]}")
        if x[3] not in SIZE_POINTS:
            errors.append(f"{x[0]}: invalid size {x[3]}")
        if not x[8].strip():
            errors.append(f"{x[0]}: missing acceptance criteria")
        if not x[7]:
            errors.append(f"{x[0]}: no requirement link")
        for d in x[5]:
            if d not in set(ids):
                errors.append(f"{x[0]}: unknown dependency {d}")
        for q in x[7]:
            if q not in set(reqids):
                errors.append(f"{x[0]}: unknown requirement {q}")
    for m in D.MILESTONES:
        if len(m) != len(MILESTONE_FIELDS):
            errors.append(f"{m[0]}: expected exactly 5 milestone fields, got {len(m)}")
    milestone_order = {m[0]: i for i, m in enumerate(D.MILESTONES)}
    task_by_id = {x[0]: x for x in D.T}
    for x in D.T:
        if x[4] not in milestone_order:
            errors.append(f"{x[0]}: unknown milestone {x[4]}")
            continue
        for dep in x[5]:
            if (
                dep in task_by_id
                and task_by_id[dep][4] in milestone_order
                and milestone_order[task_by_id[dep][4]] > milestone_order[x[4]]
            ):
                errors.append(
                    f"{x[0]} in {x[4]} depends on later milestone task {dep} in {task_by_id[dep][4]}"
                )
    graph = {x[0]: set(x[5]) for x in D.T}
    try:
        list(graphlib.TopologicalSorter(graph).static_order())
    except graphlib.CycleError as e:
        errors.append(f"dependency cycle: {e}")
    covered = {q for x in D.T for q in x[7]}
    for q in REQS:
        if q[0] not in covered:
            errors.append(f"uncovered requirement {q[0]}")
    return errors


EVIDENCE_STATUSES = (
    "VERIFIED",
    "INTEGRATION_TESTED",
    "PARTIAL",
    "DESIGNED_ONLY",
    "NOT_STARTED",
    "BLOCKED",
)


def validate_evidence(check_refs=True):
    errors = []
    task_ids = [x[0] for x in D.T]
    evidence_ids = set(E.EVIDENCE)
    for missing in sorted(set(task_ids) - evidence_ids):
        errors.append(f"{missing}: missing evidence entry")
    for extra in sorted(evidence_ids - set(task_ids)):
        errors.append(f"{extra}: evidence entry has no task")
    for task_id, (status, refs, note) in E.EVIDENCE.items():
        if status not in EVIDENCE_STATUSES:
            errors.append(f"{task_id}: invalid evidence status {status}")
        if not isinstance(refs, list) or not refs:
            errors.append(f"{task_id}: evidence refs must be a non-empty list")
            continue
        if not isinstance(note, str) or not note.strip():
            errors.append(f"{task_id}: missing evidence note")
        for ref in refs:
            if not isinstance(ref, str) or not ref.strip():
                errors.append(f"{task_id}: empty evidence ref")
                continue
            if not check_refs:
                continue
            path_text, symbol = (
                (ref.split("#", 1) + [""])[:2] if "#" in ref else (ref, "")
            )
            if Path(path_text).is_absolute() or ".." in Path(path_text).parts:
                errors.append(f"{task_id}: ref must be repository-relative: {ref}")
                continue
            target = ROOT / path_text
            if not target.is_file():
                errors.append(f"{task_id}: evidence path does not exist: {ref}")
                continue
            if symbol and symbol not in target.read_text(
                encoding="utf-8", errors="replace"
            ):
                errors.append(f"{task_id}: evidence symbol not found: {ref}")
    return errors


def render_requirements():
    by_area = collections.OrderedDict(
        [
            ("MDL", "Model Studio"),
            ("CHAT", "Chat and Harness"),
            ("JOB", "Durable Jobs"),
            ("CTX", "Context Fabric"),
            ("AGT", "Agent Orchestration"),
            ("TOOL", "Tools and MCP"),
            ("SEC", "Security"),
            ("OPS", "Operations"),
            ("ARC", "Architecture and API"),
            ("DOC", "Documentation"),
            ("QA", "Quality"),
            ("UI", "User Interface"),
            ("CE", "Creative Engineering"),
            ("REL", "Release"),
        ]
    )
    task_map = collections.defaultdict(list)
    for t in D.T:
        for q in t[7]:
            task_map[q].append(t[0])
    counts = collections.Counter(r[1] for r in REQS)
    out = [
        front("MNA Studio — Requirements and Traceability", "DOC-REQUIREMENTS"),
        "# MNA Studio — Requirements and Traceability\n",
        "> Generated from `tools/docs/data_reqs.py` and `tools/docs/data_tasks.py`. Do not edit generated tables manually.\n",
        f"**تعداد:** {len(REQS)} نیازمندی؛ Must={counts['M']}، Should={counts['S']}، Could={counts['C']}.\n",
        "## قواعد\n",
        "- هر requirement یک شناسه پایدار، منبع و روش verification دارد.\n",
        "- `Must/Should/Could` اولویت محصول است؛ P0/P1/P2 اولویت اجرای task است و این دو یک مفهوم نیستند.\n",
        "- هیچ requirement با بسته‌شدن تسک بدون evidence satisfied نمی‌شود.\n",
        "- وضعیت هر task فقط در Issue tracker ثبت می‌شود؛ این سند وضعیت اجرایی را cache نمی‌کند.\n",
    ]
    for code, name in by_area.items():
        rows = [r for r in REQS if r[0].startswith("REQ-" + code + "-")]
        if not rows:
            continue
        out.append(
            f"\n## {name}\n\n| ID | Priority | Requirement | Source | Verification | Tasks |\n|---|---|---|---|---|---|\n"
        )
        for r in rows:
            related = ", ".join(f"`{x}`" for x in sorted(task_map[r[0]]))
            out.append(
                f"| `{r[0]}` | {PRIORITY[r[1]]} | {r[2]} | {r[3]} | {VERIFY[r[4]]} | {related} |\n"
            )
    out.append(
        "\n## Non-functional requirements\n\n| ID | Priority | Requirement | Source | Verification | Tasks |\n|---|---|---|---|---|---|\n"
    )
    for r in [x for x in REQS if x[0].startswith("NFR-")]:
        related = ", ".join(f"`{x}`" for x in sorted(task_map[r[0]]))
        out.append(
            f"| `{r[0]}` | {PRIORITY[r[1]]} | {r[2]} | {r[3]} | {VERIFY[r[4]]} | {related} |\n"
        )
    REQ_OUT.parent.mkdir(parents=True, exist_ok=True)
    REQ_OUT.write_text("".join(out), encoding="utf-8", newline="\n")


def render_backlog():
    tasks_by_milestone = collections.defaultdict(list)
    tasks_by_epic = collections.defaultdict(list)
    req_to_tasks = collections.defaultdict(list)
    for t in D.T:
        tasks_by_milestone[t[4]].append(t)
        tasks_by_epic[t[0].split("-")[1]].append(t)
        for q in t[7]:
            req_to_tasks[q].append(t[0])
    out = [
        front("MNA Studio — Backlog", "DOC-BACKLOG"),
        "# MNA Studio — Backlog\n",
        "> Generated from `tools/docs/data_tasks.py`. This file is the canonical task catalogue; execution status lives in the Issue tracker.\n",
        "## قرارداد\n",
        "- **P0:** مانع تکمیل milestone خودش؛ **P1:** اولویت بالا برای تکمیل Beta/RC؛ **P2:** توسعه‌ی اختیاری یا research.\n",
        "- **Size:** XS/S/M/L فقط اندازه نسبی کار است؛ پس از baseline و ظرفیت واقعی تیم کالیبره می‌شود و زمان تحویل نیست.\n",
        "- **Points:** برای مقایسه‌ی نسبی بسته‌ها XS=1، S=2، M=4، L=8؛ این اعداد روز/ساعت نیستند.\n",
        "- هر task باید dependency، requirement و acceptance criteria داشته باشد. Done بدون evidence معتبر نیست.\n",
        "\n## خلاصه milestoneها\n\n| Milestone | هدف | Tasks | P0 | Relative points |\n|---|---|---:|---:|---:|\n",
    ]
    for m in D.MILESTONES:
        xs = tasks_by_milestone[m[0]]
        out.append(
            f"| {m[0]} | {m[1]} | {len(xs)} | {sum(1 for t in xs if t[2] == 'P0')} | {sum(SIZE_POINTS[t[3]] for t in xs)} |\n"
        )
    out.append("\n## Epics\n\n| Epic | Description | Tasks |\n|---|---|---:|\n")
    for k, (name, desc) in D.EPICS.items():
        out.append(f"| `{k}` | {name}: {desc} | {len(tasks_by_epic[k])} |\n")
    out.append("\n## نگاشت شناسه‌های قدیمی\n\n| Legacy ID | New task IDs |\n|---|---|\n")
    legacy = collections.defaultdict(list)
    for t in D.T:
        for old in re.findall(r"(?:P0|CH|CE)-\d+", t[6]):
            legacy[old].append(t[0])
    for k in sorted(legacy):
        out.append(f"| {k} | " + ", ".join(f"`{v}`" for v in legacy[k]) + " |\n")
    out.append("\n## تسک‌ها به تفکیک Epic\n")
    for k, (name, desc) in D.EPICS.items():
        xs = tasks_by_epic[k]
        if not xs:
            continue
        out.append(
            f"\n### {k} — {name}\n\n| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |\n|---|---|---|---|---|---|---|---|---|\n"
        )
        for t in xs:
            deps = ", ".join(f"`{d}`" for d in t[5]) or "—"
            reqs = ", ".join(f"`{q}`" for q in t[7])
            fields = [t[1], t[8]]
            if any("|" in x or "\n" in x for x in fields):
                raise ValueError(f"{t[0]} contains table delimiter/newline")
            out.append(
                f"| `{t[0]}` | {t[1]} | {t[2]} | {t[3]} | {t[4]} | {deps} | {t[8]} | {t[6]} | {reqs} |\n"
            )
    BACKLOG_OUT.parent.mkdir(parents=True, exist_ok=True)
    BACKLOG_OUT.write_text("".join(out), encoding="utf-8", newline="\n")
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(
        [
            "id",
            "title",
            "epic",
            "priority",
            "size",
            "milestone",
            "depends_on",
            "legacy_id",
            "requirements",
            "acceptance_criteria",
        ]
    )
    for t in D.T:
        w.writerow(
            [
                t[0],
                t[1],
                t[0].split("-")[1],
                t[2],
                t[3],
                t[4],
                ";".join(t[5]),
                t[6],
                ";".join(t[7]),
                t[8],
            ]
        )
    CSV_OUT.write_text("\ufeff" + buf.getvalue(), encoding="utf-8", newline="")


def render_milestones():
    by_ms = collections.defaultdict(list)
    for t in D.T:
        by_ms[t[4]].append(t)
    out = [
        front("MNA Studio — Milestones and Exit Criteria", "DOC-MILESTONES"),
        "# MNA Studio — Milestones and Exit Criteria\n",
        "> A milestone closes only when every exit criterion has linked evidence. No calendar dates are invented.\n",
    ]
    for m in D.MILESTONES:
        if len(m) != 5:
            raise ValueError(f"{m[0]} milestone record must have 5 fields")
        mid, title, objective, criteria, out_of_scope = m
        xs = by_ms[mid]
        out.append(
            f"\n## {mid} — {title}\n\n**Objective:** {objective}\n\n**Exit criteria:**\n"
        )
        out.extend(f"- [ ] {x}\n" for x in criteria)
        out.append(
            f"\n**Out of scope:** {out_of_scope}\n\n**Tasks:** {len(xs)}; **relative points:** {sum(SIZE_POINTS[t[3]] for t in xs)}\n\n"
        )
        out.append("| Task ID | Title | Priority | Size |\n|---|---|---|---|\n")
        out.extend(f"| `{t[0]}` | {t[1]} | {t[2]} | {t[3]} |\n" for t in xs)
    MILESTONE_OUT.parent.mkdir(parents=True, exist_ok=True)
    MILESTONE_OUT.write_text("".join(out), encoding="utf-8", newline="\n")


def render_evidence():
    counts = collections.Counter(v[0] for v in E.EVIDENCE.values())
    by_ms = collections.Counter()
    by_epic = collections.Counter()
    by_epic_status = collections.defaultdict(collections.Counter)
    for t in D.T:
        status = E.EVIDENCE[t[0]][0]
        by_ms[t[4]] += 1
        epic = t[0].split("-")[1]
        by_epic[epic] += 1
        by_epic_status[epic][status] += 1
    out = [
        front("MNA Studio — Evidence Matrix", "DOC-EVIDENCE-MATRIX"),
        "# MNA Studio — Evidence Matrix\n",
        "> Generated from `tools/docs/data_evidence.py`, `tools/docs/data_tasks.py` and repository paths. Do not edit generated tables manually.\n",
        "## Status vocabulary\n",
        "- **VERIFIED:** a configured check or directly observed evidence confirms the task acceptance criteria.\n",
        "- **INTEGRATION_TESTED:** automated tests cover the primary implemented behavior; independent/live acceptance may still be open.\n",
        "- **PARTIAL:** an implementation or test subset exists; acceptance criteria are not complete.\n",
        "- **DESIGNED_ONLY:** design/documentation exists without implementation evidence.\n",
        "- **NOT_STARTED:** no implementation or test evidence.\n",
        "- **BLOCKED:** an external decision, runtime or authority is required.\n",
        f"\n**Tasks:** {len(D.T)}; "
        + "، ".join(f"{s}={counts[s]}" for s in EVIDENCE_STATUSES)
        + ".\n",
        "\n## Summary by milestone\n\n| Milestone | Tasks | VERIFIED | INTEGRATION_TESTED | PARTIAL | DESIGNED_ONLY | NOT_STARTED | BLOCKED |\n|---|---:|---:|---:|---:|---:|---:|---:|\n",
    ]
    for m in D.MILESTONES:
        ms_counts = collections.Counter(
            E.EVIDENCE[t[0]][0] for t in D.T if t[4] == m[0]
        )
        out.append(
            f"| {m[0]} | {by_ms[m[0]]} | "
            + " | ".join(str(ms_counts[s]) for s in EVIDENCE_STATUSES)
            + " |\n"
        )
    out.append(
        "\n## Summary by epic\n\n| Epic | Tasks | "
        + " | ".join(EVIDENCE_STATUSES)
        + " |\n|---|---:|"
        + "---:|" * len(EVIDENCE_STATUSES)
        + "\n"
    )
    for k, (name, desc) in D.EPICS.items():
        if not by_epic[k]:
            continue
        out.append(
            f"| `{k}` — {name} | {by_epic[k]} | "
            + " | ".join(str(by_epic_status[k][s]) for s in EVIDENCE_STATUSES)
            + " |\n"
        )
    out.append("\n## Task evidence\n")
    for k, (name, desc) in D.EPICS.items():
        xs = [t for t in D.T if t[0].split("-")[1] == k]
        if not xs:
            continue
        out.append(
            f"\n### {k} — {name}\n\n| ID | Status | Title | Evidence | Note |\n|---|---|---|---|---|\n"
        )
        for t in xs:
            status, refs, note = E.EVIDENCE[t[0]]
            fields = [t[1], note]
            if any("|" in x or "\n" in x for x in fields):
                raise ValueError(f"{t[0]} contains table delimiter/newline")
            ref_text = "<br>".join(f"`{r}`" for r in refs)
            out.append(f"| `{t[0]}` | {status} | {t[1]} | {ref_text} | {note} |\n")
    EVIDENCE_OUT.parent.mkdir(parents=True, exist_ok=True)
    EVIDENCE_OUT.write_text("".join(out), encoding="utf-8", newline="\n")
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(["id", "title", "epic", "milestone", "status", "evidence_refs", "note"])
    for t in D.T:
        status, refs, note = E.EVIDENCE[t[0]]
        w.writerow([t[0], t[1], t[0].split("-")[1], t[4], status, ";".join(refs), note])
    EVIDENCE_CSV_OUT.write_text("\ufeff" + buf.getvalue(), encoding="utf-8", newline="")


def main():
    errors = validate_data() + validate_evidence(
        check_refs="--skip-ref-check" not in sys.argv[1:]
    )
    if errors:
        raise SystemExit("\n".join(errors))
    render_requirements()
    render_backlog()
    render_milestones()
    render_evidence()
    print(
        f"rendered {len(REQS)} requirements, {len(D.T)} tasks, {len(D.MILESTONES)} milestones, {len(E.EVIDENCE)} evidence entries"
    )


if __name__ == "__main__":
    main()
