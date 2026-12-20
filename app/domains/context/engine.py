from __future__ import annotations

import math
from dataclasses import asdict, dataclass
from typing import Any


@dataclass(frozen=True)
class ContextPolicy:
    reserved_output_tokens: int = 1024
    safety_margin_ratio: float = 0.15
    pinned_context_tokens: int = 512
    project_instructions_tokens: int = 512
    recent_history_ratio: float = 0.35
    max_tool_definitions: int = 24
    compact_at_ratio: float = 0.78

    def validate(self) -> None:
        if self.reserved_output_tokens < 128:
            raise ValueError("reserved_output_tokens must be at least 128.")
        if not 0.05 <= self.safety_margin_ratio <= 0.4:
            raise ValueError("safety_margin_ratio must be between 0.05 and 0.4.")
        if not 0.1 <= self.recent_history_ratio <= 0.8:
            raise ValueError("recent_history_ratio must be between 0.1 and 0.8.")
        if self.max_tool_definitions < 0:
            raise ValueError("max_tool_definitions cannot be negative.")
        if not 0.5 <= self.compact_at_ratio <= 0.95:
            raise ValueError("compact_at_ratio must be between 0.5 and 0.95.")


@dataclass(frozen=True)
class ContextBudget:
    context_limit: int
    prompt_limit: int
    output_reserve: int
    safety_margin: int
    system_budget: int
    project_budget: int
    pinned_budget: int
    tool_budget: int
    memory_budget: int
    retrieval_budget: int
    recent_history_budget: int
    confidence: str = "estimated"

    @property
    def total_allocated(self) -> int:
        return sum((self.prompt_limit, self.output_reserve, self.safety_margin))

    def to_dict(self) -> dict[str, Any]:
        result = asdict(self)
        result["total_allocated"] = self.total_allocated
        return result


def estimate_tokens(value: str | bytes, *, bytes_per_token: float = 3.1) -> int:
    """Conservative fallback only; exact model tokenizer/provider usage takes precedence."""
    if bytes_per_token <= 0:
        raise ValueError("bytes_per_token must be positive.")
    raw = value if isinstance(value, bytes) else value.encode("utf-8")
    return 0 if not raw else max(1, math.ceil(len(raw) / bytes_per_token))


def plan_context_budget(
    context_limit: int,
    policy: ContextPolicy | None = None,
    *,
    exact_tokenizer_available: bool = False,
) -> ContextBudget:
    if context_limit < 1024:
        raise ValueError("Context limit must be at least 1024 tokens.")
    policy = policy or ContextPolicy()
    policy.validate()
    output = min(policy.reserved_output_tokens, max(256, context_limit // 3))
    safety = max(128, math.ceil(context_limit * policy.safety_margin_ratio))
    prompt = context_limit - output - safety
    if prompt < 512:
        raise ValueError("Context limit leaves too little room for input.")
    fixed = {
        "system": min(900, max(256, int(prompt * 0.16))),
        "project": min(policy.project_instructions_tokens, max(128, int(prompt * 0.08))),
        "pinned": min(policy.pinned_context_tokens, max(128, int(prompt * 0.08))),
        "tools": min(max(0, policy.max_tool_definitions * 55), int(prompt * 0.18)),
    }
    remaining = max(0, prompt - sum(fixed.values()))
    memory = int(remaining * 0.18)
    retrieval = int(remaining * 0.22)
    history = max(0, remaining - memory - retrieval)
    confidence = "exact-tokenizer-available" if exact_tokenizer_available else "conservative-byte-estimate"
    return ContextBudget(
        context_limit=context_limit,
        prompt_limit=prompt,
        output_reserve=output,
        safety_margin=safety,
        system_budget=fixed["system"],
        project_budget=fixed["project"],
        pinned_budget=fixed["pinned"],
        tool_budget=fixed["tools"],
        memory_budget=memory,
        retrieval_budget=retrieval,
        recent_history_budget=history,
        confidence=confidence,
    )


def should_compact(estimated_prompt_tokens: int, budget: ContextBudget, policy: ContextPolicy | None = None) -> bool:
    policy = policy or ContextPolicy()
    policy.validate()
    return estimated_prompt_tokens >= int(budget.prompt_limit * policy.compact_at_ratio)


def select_complete_turns(turns: list[dict[str, Any]], token_budget: int) -> list[dict[str, Any]]:
    """Select complete turns from newest to oldest; never slice a tool-call/result group."""
    chosen: list[dict[str, Any]] = []
    used = 0
    for turn in reversed(turns):
        cost = int(turn.get("token_estimate") or estimate_tokens(str(turn.get("content", ""))))
        if chosen and used + cost > token_budget:
            break
        if cost > token_budget and not chosen:
            # Keep one complete oversized current turn; caller must compact its artifacts.
            chosen.insert(0, turn)
            break
        chosen.insert(0, turn)
        used += cost
    return chosen
