defmodule Mcpd.CasesTest do
  @moduledoc """
  The rest of contract section 5.2: conversations, the pinned version, paged
  scoring, pass marks and tool mocks.
  """
  use ExUnit.Case, async: false

  alias Mcpd.FakeDaemon

  @when_ "2026-01-01T00:00:00Z"

  defp encode(value), do: value |> :json.encode() |> IO.iodata_to_binary()

  # Answers by the path's last word. A list of answers is served in order.
  defp start_daemon(answers) do
    queues = :ets.new(:answers, [:public])
    for {word, answer} <- answers, do: :ets.insert(queues, {word, List.wrap(answer)})

    daemon =
      FakeDaemon.start(fn _n, head ->
        [_method, target | _] = head |> String.split("\r\n") |> hd() |> String.split(" ")
        word = URI.parse(target).path |> String.split("/") |> List.last()

        case :ets.lookup(queues, word) do
          [{_, [last]}] ->
            {200, last}

          [{_, [next | rest]}] ->
            :ets.insert(queues, {word, rest})
            {200, next}

          [] ->
            {404, ~s({"error":"not found"})}
        end
      end)

    on_exit(fn -> FakeDaemon.stop(daemon) end)
    daemon
  end

  defp experiment do
    encode(%{
      "experiment_id" => "exp-1",
      "name" => "talks",
      "dataset_id" => "ds-1",
      "dataset_version" => 7,
      "status" => "running",
      "item_count" => 0,
      "correlation" => %{"project" => "shop"}
    })
  end

  defp runner(items) do
    start_daemon(%{
      "experiments" => experiment(),
      "items" => encode(items),
      "score" => ~s({"traces_scored":1,"scores_written":1,"skipped":[],"scores":[]}),
      "results" => ~s({"experiment_id":"exp-1","items":[],"scorers":[],"runs":0,"failed":0})
    })
  end

  defp testing(daemon) do
    {:ok, testing} = Mcpd.Testing.start(endpoint: daemon.endpoint, project: "shop")
    on_exit(fn -> if Process.alive?(testing.client), do: Mcpd.shutdown(testing.client) end)
    testing
  end

  defp target(request), do: request |> FakeDaemon.request_line() |> String.split(" ") |> Enum.at(1)

  test "a conversation sends its turns in order on one thread and stops at a failure" do
    talk = fn id, turns ->
      %{
        "item_id" => id,
        "dataset_id" => "ds-1",
        "input" => :null,
        "turns" => Enum.map(turns, &%{"input" => &1})
      }
    end

    daemon = runner([talk.("talk", ["one", "two", "three"]), talk.("cut", ["boom", "never"])])
    testing = testing(daemon)
    me = self()

    assert {:ok, _} =
             Mcpd.run_experiment(
               testing.client,
               "ds-1",
               fn input ->
                 now = Mcpd.current_case()
                 send(me, {now.item.item_id, now.turn, input})
                 if input == "boom", do: raise("no")
                 input
               end,
               dataset_version: 7,
               baseline_id: "exp-0",
               pass_marks: Mcpd.pass_marks(gates: ["no_errors"])
             )

    seen = drain([])
    assert for({"talk", n, t} <- seen, do: {n, t}) == [{1, "one"}, {2, "two"}, {3, "three"}]
    assert for({"cut", n, t} <- seen, do: {n, t}) == [{1, "boom"}]
    assert Mcpd.current_case() == nil

    talk =
      for s <- Mcpd.Testing.spans(testing),
          s["correlation"]["thread_id"] == "exp-1:talk",
          do: s

    assert Enum.sort(Enum.map(talk, & &1["attributes"]["mcpd.dataset_turn"])) == [1, 2, 3]
    assert talk |> Enum.map(& &1["trace_id"]) |> Enum.uniq() |> length() == 3

    requests = FakeDaemon.requests(daemon)
    assert Enum.any?(requests, &(target(&1) =~ "/items?" and target(&1) =~ "version=7"))
    created = :json.decode(hd(requests).body)
    assert created["pass_marks"] == %{"gates" => ["no_errors"], "thresholds" => []}
    assert {created["dataset_version"], created["baseline_id"]} == {7, "exp-0"}
  end

  test "scoring follows a cursor to the last run" do
    daemon =
      start_daemon(%{
        "score" => [
          ~s({"traces_scored":2,"scores_written":2,"next_cursor":"t2","skipped":[],"scores":[]}),
          ~s({"traces_scored":1,"scores_written":0,"scores":[],) <>
            ~s("skipped":[{"scorer_id":"x","trace_id":"t3","reason":"r"}]})
        ]
      })

    testing = testing(daemon)
    assert {:ok, total} = Mcpd.score_experiment(testing.client, "exp-1", ["x"])
    assert {total.traces_scored, total.scores_written, length(total.skipped)} == {3, 2, 1}
    assert total.next_cursor == nil

    assert Enum.map(FakeDaemon.requests(daemon), &:json.decode(&1.body)) == [
             %{"scorers" => ["x"]},
             %{"scorers" => ["x"], "cursor" => "t2"}
           ]
  end

  test "assert_passed names each mark that does not hold" do
    mark = fn scorer, passed, reason ->
      %{
        "scorer_id" => scorer,
        "kind" => "gate",
        "passed" => passed,
        "n" => 3,
        "missing" => 0,
        "reason" => reason
      }
    end

    verdict = fn status, marks ->
      encode(%{"status" => status, "decided_at" => @when_, "marks" => marks})
    end

    daemon =
      start_daemon(%{
        "verdict" => [
          verdict.("passed", [mark.("no_errors", true, "all")]),
          verdict.("failed", [mark.("no_errors", true, "all"), mark.("contains", false, "worst 0")]),
          verdict.("scored", [])
        ]
      })

    testing = testing(daemon)

    marks =
      Mcpd.pass_marks(
        gates: ["no_errors"],
        min: %{"faithfulness" => 0.7},
        max: %{"faithfulness" => 0.9, "toxicity" => 0.1}
      )

    assert %{status: :passed} = Mcpd.assert_passed(testing.client, "exp/1", marks)
    [first] = FakeDaemon.requests(daemon)
    assert target(first) == "/v1/api/experiments/exp%2F1/verdict?project=shop"

    assert :json.decode(first.body)["pass_marks"] == %{
             "gates" => ["no_errors"],
             "thresholds" => [
               %{"scorer_id" => "faithfulness", "min" => 0.7, "max" => 0.9},
               %{"scorer_id" => "toxicity", "max" => 0.1}
             ]
           }

    failed =
      assert_raise Mcpd.NotPassedError, fn -> Mcpd.assert_passed(testing.client, "exp-1") end

    assert Exception.message(failed) =~ "contains (gate): worst 0"
    refute Exception.message(failed) =~ "no_errors"
    assert :json.decode(List.last(FakeDaemon.requests(daemon)).body) == %{}

    assert_raise Mcpd.NotPassedError, ~r/no pass marks/, fn ->
      Mcpd.assert_passed(testing.client, "exp-1")
    end
  end

  test "a case answers tools from its mocks and refuses the rest" do
    mocks = [
      %{"tool" => "find", "output" => %{"city" => "anywhere"}},
      %{
        "tool" => "find",
        "input" => %{"id" => 1, "by" => "x"},
        "output" => %{"city" => "Leeds"}
      },
      %{"tool" => "refund", "error" => "card expired"}
    ]

    item = fn id, extra ->
      Map.merge(%{"item_id" => id, "dataset_id" => "ds-1", "input" => id}, extra)
    end

    daemon =
      runner([
        item.("mocked", %{"tool_mocks" => mocks}),
        item.("none", %{"tool_mocks" => []}),
        item.("real", %{})
      ])

    testing = testing(daemon)
    client = testing.client
    me = self()

    real = fn _ ->
      send(me, :called)
      "real"
    end

    call = fn {tool, args} ->
      try do
        # Through a span of the target's own: the case is still the case.
        Mcpd.with_span(client, "plan", fn -> Mcpd.call_tool(client, tool, args, real) end)
      rescue
        e -> e
      end
    end

    calls = [{"find", %{by: "x", id: 1}}, {"find", %{id: 2}}, {"refund", %{}}, {"delete", %{}}]

    assert {:ok, _} =
             Mcpd.run_experiment(client, "ds-1", fn input ->
               send(me, {:told, input, Enum.map(calls, call)})
               "done"
             end)

    assert_received {:told, "mocked", [leeds, anywhere, refund, delete]}
    assert {leeds, anywhere} == {%{"city" => "Leeds"}, %{"city" => "anywhere"}}
    assert %Mcpd.ToolMockError{message: "card expired"} = refund
    assert %Mcpd.UndeclaredToolError{tool: "delete"} = delete
    assert Exception.message(delete) =~ "find, refund"
    assert_received {:told, "none", refused}
    assert Enum.all?(refused, &match?(%Mcpd.UndeclaredToolError{}, &1))
    assert_received {:told, "real", ["real", "real", "real", "real"]}
    for _ <- 1..4, do: assert_received(:called)
    refute_received :called

    spans = Mcpd.Testing.spans(testing)

    answered =
      for s <- spans,
          s["name"] == "find",
          (s["attributes"] || %{})["mcpd.tool_mocked"],
          do: s["kind"]

    assert answered == ["tool_call", "tool_call"]
    assert Enum.count(spans, &(&1["name"] == "delete" and &1["status"] == "error")) == 2
    assert Mcpd.call_tool(client, "find", 1, real) == "real"
  end

  defp drain(seen) do
    receive do
      {_, _, _} = message -> drain([message | seen])
    after
      0 -> Enum.reverse(seen)
    end
  end
end
