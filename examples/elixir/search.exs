# Finding runs and counting them in Elixir: one filter over runs and their
# steps, then the same filter under an aggregate.
#
# The regions are read into the documentation at build time.
import Mcpd.Search, only: [all_of: 1, none_of: 1, some_span: 1, where: 3]

{:ok, mcpd} = Mcpd.start_link(project: "support")

# #region filter
# Runs of paying customers that did not succeed, and called the refund tool.
wanted =
  all_of([
    where("metadata.tier", :in, ["gold", "platinum"]),
    none_of([where("outcome", :eq, "succeeded")]),
    some_span(where("entity_name", :eq, "refund_order"))
  ])

{:ok, found} = Mcpd.query_traces(mcpd, wanted, from: "-7d", sort: "cost", limit: 20)

for run <- found.traces do
  IO.puts("#{run.trace_id} #{run.name} #{run.outcome}")
end
# #endregion filter

# #region analytics
# The same runs per release: how many, and how slow, beside the week before.
{:ok, answer} =
  Mcpd.query_analytics(
    mcpd,
    :traces,
    [%{agg: :count}, %{agg: :p95, field: "duration_ms", label: "p95"}],
    filter: wanted,
    from: "-7d",
    group_by: ["release"],
    compare_previous: true
  )

for row <- answer.groups do
  IO.inspect({row.group, row.values, row.previous})
end
# #endregion analytics

Mcpd.shutdown(mcpd)
