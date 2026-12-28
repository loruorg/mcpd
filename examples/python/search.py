"""Finding runs and counting them in Python: one filter over runs and their
steps, then the same filter under an aggregate.

The regions are read into the documentation at build time.
"""

from mcpd import Mcpd, records
from mcpd.search import all_of, none_of, some_span, where

mcpd = Mcpd(project="support")

# #region filter
# Runs of paying customers that did not succeed, and called the refund tool.
wanted = all_of(
    where("metadata.tier", "in", ["gold", "platinum"]),
    none_of(where("outcome", "eq", "succeeded")),
    some_span(where("entity_name", "eq", "refund_order")),
)

found = mcpd.query_traces(wanted, from_="-7d", sort="cost", limit=20)
for run in found.traces:
    print(run.trace_id, run.name, run.outcome)
# #endregion filter

# #region analytics
# The same runs per release: how many, and how slow, beside the week before.
answer = mcpd.query_analytics(
    "traces",
    [records.Measure("count"), records.Measure("p95", field="duration_ms", label="p95")],
    filter=wanted,
    from_="-7d",
    group_by=["release"],
    compare_previous=True,
)

for row in answer.groups:
    print(row.group, row.values, row.previous)
# #endregion analytics

mcpd.shutdown()
