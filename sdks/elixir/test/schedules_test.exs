defmodule Mcpd.SchedulesTest do
  @moduledoc "Schedules against a scripted daemon (contract section 7.6)."
  use ExUnit.Case, async: false

  alias Mcpd.FakeDaemon

  @stored %{
    "project" => "test",
    "schedule_id" => "nightly",
    "definition_id" => "report",
    "cron" => "30 2 * * *",
    "timezone" => "Europe/Rome",
    "overlap" => "allow",
    "missed" => "skip",
    "state" => "active",
    "next_fire_at" => "2027-01-01T01:30:00Z",
    "upcoming" => ["2027-01-01T01:30:00Z", "2027-01-02T01:30:00Z"],
    "created_at" => "2026-12-31T00:00:00Z",
    "updated_at" => "2026-12-31T00:00:00Z"
  }

  defp against(answer) do
    reply = {200, answer |> :json.encode() |> IO.iodata_to_binary()}
    daemon = FakeDaemon.start(fn _n, _head -> reply end)
    {:ok, client} = Mcpd.start_link(endpoint: daemon.endpoint, project: "test", flush_interval: 3_600_000)

    on_exit(fn ->
      Mcpd.shutdown(client)
      FakeDaemon.stop(daemon)
    end)

    {daemon, client}
  end

  defp calls(daemon) do
    for request <- FakeDaemon.requests(daemon) do
      [method, target | _] = request |> FakeDaemon.request_line() |> String.split(" ")
      [path | query] = String.split(target, "?")
      {method, path, query |> Enum.join() |> URI.decode_query()}
    end
  end

  defp body(daemon, n), do: daemon |> FakeDaemon.requests() |> Enum.at(n) |> Map.fetch!(:body) |> :json.decode()

  test "a schedule is stored whole and read back" do
    {daemon, client} = against(@stored)

    {:ok, schedule} =
      Mcpd.put_schedule(client, "nightly", "report",
        cron: "30 2 * * *",
        timezone: "Europe/Rome",
        input: %{"day_of" => "${fire_time}"},
        end_at: ~U[2028-01-01 00:00:00Z],
        overlap: :allow,
        missed: :skip
      )

    {:ok, _} = Mcpd.put_schedule(client, "once", "report", run_at: ~U[2027-01-01 00:00:00Z])
    assert {"PUT", "/v1/api/schedules/nightly", %{"project" => "test"}} = hd(calls(daemon))

    assert body(daemon, 0) == %{
             "definition_id" => "report",
             "cron" => "30 2 * * *",
             "timezone" => "Europe/Rome",
             "input" => %{"day_of" => "${fire_time}"},
             "end_at" => "2028-01-01T00:00:00Z",
             "overlap" => "allow",
             "missed" => "skip"
           }

    assert body(daemon, 1) == %{"definition_id" => "report", "run_at" => "2027-01-01T00:00:00Z"}
    assert schedule.next_fire_at == ~U[2027-01-01 01:30:00Z]
    assert schedule.upcoming == [~U[2027-01-01 01:30:00Z], ~U[2027-01-02 01:30:00Z]]
    assert schedule.state == :active
  end

  test "a schedule takes one kind of time" do
    {_daemon, client} = against(@stored)
    assert_raise ArgumentError, fn -> Mcpd.put_schedule(client, "nightly", "report", []) end

    assert_raise ArgumentError, fn ->
      Mcpd.put_schedule(client, "nightly", "report", cron: "@daily", run_at: DateTime.utc_now())
    end
  end

  test "each call is named by its path" do
    answer = Map.merge(@stored, %{"schedules" => [], "fires" => [], "page" => %{"has_more" => false}, "deleted" => 1})
    {daemon, client} = against(answer)
    {:ok, _} = Mcpd.get_schedule(client, "nightly")
    {:ok, _} = Mcpd.list_schedules(client, definition_id: "report", limit: 5)
    {:ok, _} = Mcpd.pause_schedule(client, "nightly")
    {:ok, _} = Mcpd.resume_schedule(client, "nightly")
    Mcpd.run_schedule(client, "nightly", idempotency_key: "click-1")
    {:ok, _} = Mcpd.list_schedule_fires(client, "nightly", limit: 2)
    :ok = Mcpd.delete_schedule(client, "nightly")

    test = %{"project" => "test"}

    assert calls(daemon) == [
             {"GET", "/v1/api/schedules/nightly", test},
             {"GET", "/v1/api/schedules", Map.merge(test, %{"definition_id" => "report", "limit" => "5"})},
             {"POST", "/v1/api/schedules/nightly/pause", test},
             {"POST", "/v1/api/schedules/nightly/resume", test},
             {"POST", "/v1/api/schedules/nightly/run", test},
             {"GET", "/v1/api/schedules/nightly/fires", Map.put(test, "limit", "2")},
             {"DELETE", "/v1/api/schedules/nightly", test}
           ]

    assert body(daemon, 4) == %{"idempotency_key" => "click-1"}
  end
end
