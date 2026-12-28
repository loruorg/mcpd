"""The dataset case a target is answering, the tools it may call there, and
what an experiment has to reach (SDK contract 5.2)."""

from __future__ import annotations

import dataclasses
import json
from typing import Any, Mapping, Optional, Sequence

from ._generated import (
    DatasetItem,
    ExperimentVerdict,
    PassMarks,
    ScoreThreshold,
    ToolMock,
)
from .transport import McpdError

__all__ = ["CurrentCase", "ExperimentNotPassed", "TOOL_MOCKED_ATTRIBUTE", "UndeclaredTool",
           "pass_marks"]

#: The attribute a tool call answered from a case's `tool_mocks` carries.
TOOL_MOCKED_ATTRIBUTE = "mcpd.tool_mocked"


@dataclasses.dataclass(frozen=True)
class CurrentCase:
    """What `mcpd.current_case()` returns inside an experiment's target."""

    item: DatasetItem
    """The case, as the daemon stores it."""
    turn: Optional[int] = None
    """Which turn is being answered, from 1, for a case with `turns`."""
    thread_id: Optional[str] = None
    """The thread every turn of the case runs on, for a case with `turns`."""


class UndeclaredTool(McpdError):
    """Raised by `call_tool` for a tool the case declares no mock for."""

    def __init__(self, tool: str, item: DatasetItem) -> None:
        declared = list(dict.fromkeys(m.tool for m in item.tool_mocks or []))
        listed = f" It declares: {', '.join(declared)}." if declared else ""
        super().__init__(
            f"case {item.item_id} has no mock for this call to the tool {tool!r}, and a case "
            f"with tool_mocks runs no real tool.{listed} Add a mock for it, or remove "
            f"tool_mocks from the case.")


def _canonical(value: Any) -> str:
    return json.dumps(value, sort_keys=True, default=str)


def mock_for(item: DatasetItem, tool: str, value: Any) -> ToolMock:
    """The mock that answers a call: one with exactly these arguments before
    one that takes any."""
    mocks = [m for m in item.tool_mocks or [] if m.tool == tool]
    for m in mocks:
        if m.input is not None and _canonical(m.input) == _canonical(value):
            return m
    for m in mocks:
        if m.input is None:
            return m
    raise UndeclaredTool(tool, item)


def pass_marks(gates: Sequence[str] = (), min: Optional[Mapping[str, float]] = None,  # noqa: A002
               max: Optional[Mapping[str, float]] = None) -> PassMarks:  # noqa: A002
    """The pass marks an experiment or `assert_passed` takes.

    `gates` names scorers whose every score must be perfect. `min` and `max`
    give the lowest and highest mean per scorer.
    """
    low, high = dict(min or {}), dict(max or {})
    ids = dict.fromkeys([*low, *high])
    return PassMarks(gates=list(gates), thresholds=[
        ScoreThreshold(scorer_id=i, min=low.get(i), max=high.get(i)) for i in ids])


class ExperimentNotPassed(AssertionError):
    """Raised by `assert_passed`. pytest and unittest report it as a failed test."""

    def __init__(self, experiment_id: str, verdict: ExperimentVerdict) -> None:
        failed = [m for m in verdict.marks if not m.passed]
        if failed:
            lines = [f"experiment {experiment_id} does not pass:"]
            lines += [f"  {m.scorer_id} ({getattr(m.kind, 'value', m.kind)}): {m.reason}"
                      for m in failed]
        else:
            lines = [f"experiment {experiment_id} has no pass marks, so nothing says it is good "
                     f"enough. Give assert_passed some, or create the experiment with "
                     f"pass_marks."]
        super().__init__("\n".join(lines))
        self.verdict = verdict
        """The verdict, with every mark and its reason."""
