defmodule Mcpd.RerunTest do
  @moduledoc "Running a run again, against a scripted daemon (contract section 7.4)."
  use ExUnit.Case, async: false

  alias Mcpd.FakeDaemon

  defp against(status, answer) do
    reply = {status, answer |> :json.encode() |> IO.iodata_to_binary()}
    daemon = FakeDaemon.start(fn _n, _head -> reply end)
    {:ok, client} = Mcpd.start_link(endpoint: daemon.endpoint, project: "test", flush_interval: 3_600_000)

    on_exit(fn ->
      Mcpd.shutdown(client)
      FakeDaemon.stop(daemon)
    end)

    {daemon, client}
  end

  test "a rerun sends what it was given and nothing else" do
    {daemon, client} = against(200, %{"run_id" => "run-2", "rerun_of" => "run-1", "rerun_from" => "draft"})

    {:ok, run} =
      Mcpd.rerun_run(client, "run-1",
        from_step: "draft",
        input: %{"n" => 2},
        version: 3,
        repeat_at_most_once: true,
        idempotency_key: "click-1"
      )

    {:ok, _} = Mcpd.rerun_run(client, "run-1")
    {:ok, _} = Mcpd.list_runs(client, user_id: "u-1", from: ~U[2027-01-01 00:00:00Z], rerun_of: "run-1")
    [first, second, third] = FakeDaemon.requests(daemon)
    assert FakeDaemon.request_line(first) =~ "POST /v1/api/runs/run-1/rerun"

    assert :json.decode(first.body) == %{
             "from_step" => "draft",
             "input" => %{"n" => 2},
             "version" => 3,
             "repeat_at_most_once" => true,
             "idempotency_key" => "click-1"
           }

    assert :json.decode(second.body) == %{}
    assert FakeDaemon.request_line(third) =~ "user_id=u-1&from=2027-01-01T00%3A00%3A00Z&rerun_of=run-1"
    assert {run.rerun_of, run.rerun_from} == {"run-1", "draft"}
  end

  test "a rerun names the steps that would run twice" do
    refusal = %{"error" => "would_repeat", "message" => "would repeat charge", "steps" => ["charge"]}
    {_daemon, client} = against(409, refusal)
    assert {:error, {:would_repeat, ["charge"]}} = Mcpd.rerun_run(client, "run-1")
  end

  test "a start and a schedule say whom to tell" do
    {daemon, client} = against(200, %{})
    target = %{url: "https://x.test/h", secret: "sixteen characters", statuses: [:failed]}
    {:ok, _} = Mcpd.start_run(client, "order", priority: 3, on_end: target)
    {:ok, _} = Mcpd.put_schedule(client, "nightly", "order", cron: "@daily", on_end: %{destination_id: "dst_1"})
    [first, second] = daemon |> FakeDaemon.requests() |> Enum.map(&:json.decode(&1.body))

    assert first["priority"] == 3

    assert first["on_end"] == %{
             "url" => "https://x.test/h",
             "secret" => "sixteen characters",
             "statuses" => ["failed"]
           }

    assert second["on_end"] == %{"destination_id" => "dst_1"}
  end
end
