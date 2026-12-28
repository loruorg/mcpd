"""Schedules: runs the daemon starts by itself, on a cron expression or once.

`put` stores a schedule whole, so a deploy can send the same one every time.
The daemon works out the fire times and claims each fire in the transaction
that starts its run.
"""

from __future__ import annotations

from datetime import datetime
from typing import Any, Mapping, Optional, Union
from urllib.parse import quote

from ._generated import (
    Correlation,
    OnEnd,
    Run,
    RunScheduleRequest,
    Schedule,
    ScheduleDocument,
    ScheduleFireListResponse,
    ScheduleListResponse,
    ScheduleMissed,
    ScheduleOverlap,
)
from .runs import _definition_id, _on_end
from .transport import Transport, decode, encode_params
from .workflow import Workflow


class SchedulesApi:
    """Schedules: store, read, pause, resume, run now, and what each fire did."""

    def __init__(self, transport: Transport, project: str) -> None:
        self._transport = transport
        self._project = project

    def _path(self, schedule_id: str, call: str, project: Optional[str], **query: Any) -> str:
        params = encode_params({"project": project or self._project, **query})
        return f"/v1/api/schedules/{quote(schedule_id, safe='')}{call}?{params}"

    def put(self, schedule_id: str, definition: Union[str, Workflow], *, cron: Optional[str] = None,
            timezone: Optional[str] = None, run_at: Optional[datetime] = None, end_at: Optional[datetime] = None,
            version: Optional[int] = None, input: Any = None, correlation: Optional[Mapping[str, Any]] = None,
            overlap: Optional[Union[ScheduleOverlap, str]] = None,
            missed: Optional[Union[ScheduleMissed, str]] = None,
            on_end: Optional[Union[OnEnd, Mapping[str, Any]]] = None, project: Optional[str] = None) -> Schedule:
        """Create a schedule, or replace it. One that is paused stays paused.

        Give `cron`, five fields such as `30 2 * * mon-fri`, with an IANA
        `timezone` (default `UTC`), or `run_at` to fire once. `input` is a
        template that can read `${fire_time}` and `${schedule_id}`. `overlap`
        is what a fire does while a run is still running (default `skip`), and
        `on_end` names the saved destination to tell when a run it started ends.
        `missed` what the fires that passed while no daemon ran come to
        (default `run_once`).
        """
        if (cron is None) == (run_at is None):
            raise ValueError("a schedule takes cron or run_at, one of the two")
        owner = project or self._project
        doc = ScheduleDocument(
            definition_id=_definition_id(definition),
            version=version,
            input=input,
            correlation=Correlation(**{"project": owner, **dict(correlation)}) if correlation is not None else None,
            cron=cron,
            timezone=timezone,
            run_at=run_at,
            end_at=end_at,
            overlap=ScheduleOverlap(overlap) if overlap is not None else None,
            missed=ScheduleMissed(missed) if missed is not None else None,
            on_end=_on_end(on_end),
        )
        return decode(Schedule, self._transport.put(self._path(schedule_id, "", project), doc))

    def get(self, schedule_id: str, *, project: Optional[str] = None) -> Schedule:
        """One schedule, with its next five fire times and the last thing it did."""
        return decode(Schedule, self._transport.get(self._path(schedule_id, "", project)))

    def list(self, *, definition_id: Optional[str] = None, limit: Optional[int] = None,
             cursor: Optional[str] = None, project: Optional[str] = None) -> ScheduleListResponse:
        """The project's schedules, by id."""
        return decode(ScheduleListResponse, self._transport.get("/v1/api/schedules", {
            "project": project or self._project, "definition_id": definition_id, "limit": limit, "cursor": cursor,
        }))

    def delete(self, schedule_id: str, *, project: Optional[str] = None) -> None:
        """Delete a schedule and its history. The runs it started stay."""
        self._transport.request("DELETE", self._path(schedule_id, "", project))

    def pause(self, schedule_id: str, *, project: Optional[str] = None) -> Schedule:
        """Stop its fires until it is resumed."""
        return decode(Schedule, self._transport.post(self._path(schedule_id, "/pause", project), {}))

    def resume(self, schedule_id: str, *, project: Optional[str] = None) -> Schedule:
        """Start them again, from the first after now.

        What passed while it was paused is not made up.
        """
        return decode(Schedule, self._transport.post(self._path(schedule_id, "/resume", project), {}))

    def run(self, schedule_id: str, *, idempotency_key: Optional[str] = None,
            project: Optional[str] = None) -> Run:
        """Start one run now, whatever `overlap` says. The next fire does not move."""
        body = RunScheduleRequest(idempotency_key=idempotency_key)
        return decode(Run, self._transport.post(self._path(schedule_id, "/run", project), body))

    def fires(self, schedule_id: str, *, limit: Optional[int] = None, cursor: Optional[str] = None,
              project: Optional[str] = None) -> ScheduleFireListResponse:
        """Its history, newest first: every fire that started, was skipped, was missed or failed."""
        path = self._path(schedule_id, "/fires", project, limit=limit, cursor=cursor)
        return decode(ScheduleFireListResponse, self._transport.get(path))
