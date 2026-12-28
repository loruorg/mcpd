defmodule Mcpd.SearchTest do
  @moduledoc "Combined filters, the thread list and analytics (contract section 5.0)."
  use ExUnit.Case, async: false

  import Mcpd.Search

  alias Mcpd.FakeDaemon

  @page ~s({"traces":[],"spans":[],"threads":[],"page":{"has_more":false}})

  test "each builder is the document the daemon reads" do
    a = where("outcome", :eq, "failed")
    assert a == %{"field" => "outcome", "op" => "eq", "value" => "failed"}
    assert where("metadata.teamName", :in, ["x"])["op"] == "in"
    assert exists("resource_id") == %{"field" => "resource_id", "op" => "exists", "value" => true}
    assert all_of([a, a]) == %{"and" => [a, a]}
    assert any_of([a]) == %{"or" => [a]}
    assert none_of([a]) == %{"not" => a}
    assert none_of([a, a]) == %{"not" => %{"or" => [a, a]}}
    assert some_span(a) == %{"some_span" => a}
    assert in_trace(a) == %{"in_trace" => a}
    assert_raise FunctionClauseError, fn -> where("name", :like, "x") end
  end

  test "a search sends its filter as built and the client's project" do
    {daemon, c} = start(@page)

    filter = all_of([where("metadata.teamName", :eq, "myTeam"), where("start_time", :gte, ~U[2026-03-01 00:00:00Z])])
    assert {:ok, %Mcpd.TraceListResponse{}} = Mcpd.query_traces(c, filter, from: "-7d", limit: 5)
    assert {:ok, %Mcpd.SpanListResponse{}} = Mcpd.query_spans(c, in_trace(exists("cost")), project: "other")
    assert {:ok, _} = Mcpd.query_spans(c, nil)
    assert_raise ArgumentError, fn -> Mcpd.query_spans(c, nil, preview: true) end

    [first, second, third] = FakeDaemon.requests(daemon)
    assert FakeDaemon.request_line(first) =~ "POST /v1/api/traces/query"

    assert :json.decode(first.body) == %{
             "project" => "shop",
             "from" => "-7d",
             "limit" => 5,
             "filter" => %{
               "and" => [
                 %{"field" => "metadata.teamName", "op" => "eq", "value" => "myTeam"},
                 %{"field" => "start_time", "op" => "gte", "value" => "2026-03-01T00:00:00Z"}
               ]
             }
           }

    assert FakeDaemon.request_line(second) =~ "POST /v1/api/spans/query"

    assert :json.decode(second.body) == %{
             "project" => "other",
             "filter" => %{"in_trace" => %{"field" => "cost", "op" => "exists", "value" => true}}
           }

    assert :json.decode(third.body) == %{"project" => "shop"}
  end

  test "an analytics answer keeps its own keys" do
    {daemon, c} =
      start(
        ~s({"from":"2026-03-01T00:00:00Z","to":"2026-03-02T00:00:00Z","truncated":false,"groups":[) <>
          ~s({"group":{"metadata.teamName":"myTeam"},"values":{"p95_duration_ms":12.5},) <>
          ~s("previous":{"p95_duration_ms":null}}]})
      )

    assert {:ok, %Mcpd.AnalyticsResult{groups: [row]}} =
             Mcpd.query_analytics(c, :traces, [%Mcpd.Measure{agg: :p95, field: "duration_ms"}, %{agg: :count}],
               group_by: ["metadata.teamName"],
               compare_previous: true
             )

    assert row.group == %{"metadata.teamName" => "myTeam"}
    assert row.values == %{"p95_duration_ms" => 12.5}
    assert Map.has_key?(row.previous, "p95_duration_ms")

    [request] = FakeDaemon.requests(daemon)
    assert FakeDaemon.request_line(request) =~ "POST /v1/api/analytics/query"

    assert :json.decode(request.body) == %{
             "project" => "shop",
             "source" => "traces",
             "group_by" => ["metadata.teamName"],
             "compare_previous" => true,
             "measures" => [%{"agg" => "p95", "field" => "duration_ms"}, %{"agg" => "count"}]
           }
  end

  test "the lists send metadata keys as written" do
    {daemon, c} = start(@page)

    assert {:ok, _} =
             Mcpd.list_traces(c, outcome: :blocked, finish_reason: "length", metadata: %{"teamName" => "a", seats: 3})

    assert {:ok, _} = Mcpd.list_spans(c, tool_version: "2.1", mcp_server: "files", min_time_to_first_token_ms: 500)
    assert {:ok, %Mcpd.ThreadListResponse{}} = Mcpd.list_threads(c, min_runs: 2, sort: "cost", tags: ["a", "b"])
    assert_raise ArgumentError, ~r/min_cost/, fn -> Mcpd.list_threads(c, min_cost: 1) end

    assert Enum.map(FakeDaemon.requests(daemon), &target/1) == [
             {"/v1/api/traces",
              %{
                "project" => "shop",
                "outcome" => "blocked",
                "finish_reason" => "length",
                "metadata.teamName" => "a",
                "metadata.seats" => "3"
              }},
             {"/v1/api/spans",
              %{
                "project" => "shop",
                "tool_version" => "2.1",
                "mcp_server" => "files",
                "min_time_to_first_token_ms" => "500"
              }},
             {"/v1/api/threads", %{"project" => "shop", "min_runs" => "2", "sort" => "cost", "tags" => "a,b"}}
           ]
  end

  defp target(request) do
    "GET " <> target = FakeDaemon.request_line(request)
    uri = target |> String.split(" ") |> hd() |> URI.parse()
    {uri.path, URI.decode_query(uri.query)}
  end

  defp start(answer) do
    daemon = FakeDaemon.start(fn _n, _head -> {200, answer} end)
    on_exit(fn -> FakeDaemon.stop(daemon) end)
    {:ok, c} = Mcpd.start_link(endpoint: daemon.endpoint, project: "shop", flush_interval: 60_000)
    {daemon, c}
  end
end
