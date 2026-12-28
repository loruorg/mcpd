"""Filters for `query_traces`, `query_spans` and `query_analytics` (SDK contract 5.0).

    from mcpd.search import all_of, some_span, where

    slow_and_failed = all_of(
        where("outcome", "eq", "failed"),
        where("metadata.tier", "in", ["gold", "platinum"]),
        some_span(where("duration_ms", "gt", 5000)),
    )

Field names are the daemon's. A name it does not have is refused by the daemon,
with the names it does have.
"""

from __future__ import annotations

from typing import Any, Dict, Union

from ._generated import FilterOp

__all__ = ["Filter", "all_of", "any_of", "exists", "in_trace", "none_of", "some_span", "where"]

#: A filter as the daemon reads it. Build one with the functions here.
Filter = Dict[str, Any]


def where(field: str, op: Union[FilterOp, str], value: Any) -> Filter:
    """One condition: `where("duration_ms", "gt", 1500)`.

    A condition on a field with no value is false, so `ne` and `not_in` match a
    row that has none. A time is a datetime, an RFC 3339 string, or a string
    relative to now such as `-24h`.
    """
    return {"field": field, "op": FilterOp(op).value, "value": value}


def exists(field: str) -> Filter:
    """The field has a value. For the opposite, `none_of(exists(field))`."""
    return {"field": field, "op": "exists", "value": True}


def all_of(*filters: Filter) -> Filter:
    """Every one of these matches."""
    return {"and": list(filters)}


def any_of(*filters: Filter) -> Filter:
    """At least one of these matches."""
    return {"or": list(filters)}


def none_of(*filters: Filter) -> Filter:
    """None of these matches."""
    return {"not": filters[0] if len(filters) == 1 else {"or": list(filters)}}


def some_span(filter: Filter) -> Filter:  # noqa: A002 - the contract's name
    """On runs: one step of the run matches. The fields inside are a step's."""
    return {"some_span": filter}


def in_trace(filter: Filter) -> Filter:  # noqa: A002 - the contract's name
    """On steps: the run the step belongs to matches. The fields inside are a run's."""
    return {"in_trace": filter}
