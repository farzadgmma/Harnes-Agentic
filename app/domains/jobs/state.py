from __future__ import annotations

from enum import StrEnum


class JobStatus(StrEnum):
    QUEUED = "queued"
    RUNNING = "running"
    WAITING_APPROVAL = "waiting_approval"
    PAUSING = "pausing"
    PAUSED = "paused"
    CANCELLING = "cancelling"
    COMPLETED = "completed"
    FAILED = "failed"
    CANCELLED = "cancelled"


TRANSITIONS: dict[JobStatus, set[JobStatus]] = {
    JobStatus.QUEUED: {JobStatus.RUNNING, JobStatus.CANCELLED, JobStatus.FAILED},
    JobStatus.RUNNING: {
        JobStatus.WAITING_APPROVAL, JobStatus.PAUSING, JobStatus.PAUSED,
        JobStatus.CANCELLING, JobStatus.COMPLETED, JobStatus.FAILED,
    },
    JobStatus.WAITING_APPROVAL: {
        JobStatus.RUNNING, JobStatus.PAUSED, JobStatus.CANCELLING,
        JobStatus.CANCELLED, JobStatus.FAILED,
    },
    JobStatus.PAUSING: {JobStatus.PAUSED, JobStatus.CANCELLING, JobStatus.FAILED},
    JobStatus.PAUSED: {JobStatus.QUEUED, JobStatus.CANCELLED, JobStatus.FAILED},
    JobStatus.CANCELLING: {JobStatus.CANCELLED, JobStatus.FAILED},
    JobStatus.COMPLETED: set(),
    JobStatus.FAILED: {JobStatus.QUEUED},
    JobStatus.CANCELLED: set(),
}


def can_transition(current: str | JobStatus, target: str | JobStatus) -> bool:
    try:
        source = JobStatus(current)
        destination = JobStatus(target)
    except ValueError:
        return False
    return destination in TRANSITIONS[source]


def validate_transition(current: str | JobStatus, target: str | JobStatus) -> None:
    if not can_transition(current, target):
        raise ValueError(f"Illegal job state transition: {current} -> {target}")
