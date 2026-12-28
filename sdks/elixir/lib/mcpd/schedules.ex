defmodule Mcpd.Schedules do
  @moduledoc """
  Schedules: runs the daemon starts by itself, on a cron expression or once.

  `put_schedule/4` stores a schedule whole, so a deploy can send the same one
  every time. The daemon works out the fire times and claims each fire in the
  transaction that starts its run. Every function here is also reachable
  through `Mcpd`.

      Mcpd.put_schedule(client, "nightly_report", "report",
        cron: "30 2 * * mon-fri",
        timezone: "Europe/Rome",
        input: %{"day" => "${fire_time}"}
      )
  """

  alias Mcpd.{Runs, Workflow}

  @type client :: pid()
  @type result(t) :: {:ok, t} | {:error, term()}

  @fields [:version, :input, :cron, :timezone, :run_at, :end_at, :overlap, :missed, :on_end]

  @doc """
  Create a schedule, or replace it. One that is paused stays paused.
  `definition` is an id or a `Mcpd.Workflow`.

  Give `cron`, five fields such as `30 2 * * mon-fri` or `@daily` and the like,
  with an IANA `timezone` (default `UTC`), or `run_at`, a `DateTime`, to fire
  once. Options: `input` (a template that can read `${fire_time}` and
  `${schedule_id}`), `version` (absent, each fire runs the highest stored one),
  `correlation`, `end_at`, `overlap` (`:skip` default, `:cancel_previous`,
  `:allow`), `missed` (`:run_once` default, `:skip`), `on_end` (whom to tell
  when a run it started ends, such as `%{destination_id: "dst_1"}`) and
  `project`.
  """
  @spec put_schedule(client(), String.t(), String.t() | Workflow.t(), keyword()) :: result(Mcpd.Schedule.t())
  def put_schedule(client, id, definition, opts) do
    if is_nil(opts[:cron]) == is_nil(opts[:run_at]) do
      raise ArgumentError, "a schedule takes cron or run_at, one of the two"
    end

    definition_id = if match?(%Workflow{}, definition), do: definition.id, else: definition

    # The daemon sets the project of each run to the schedule's own.
    correlation = opts[:correlation] && Map.merge(%{project: opts[:project] || ""}, Map.new(opts[:correlation]))

    doc =
      opts
      |> Keyword.take(@fields)
      |> Map.new()
      |> Map.merge(%{definition_id: definition_id, correlation: correlation})

    Runs.call(client, :put, path(id), scope(opts), doc, Mcpd.Schedule)
  end

  @doc "One schedule, with its next five fire times and the last thing it did."
  @spec get_schedule(client(), String.t(), keyword()) :: result(Mcpd.Schedule.t())
  def get_schedule(client, id, opts \\ []),
    do: Runs.call(client, :get, path(id), scope(opts), nil, Mcpd.Schedule)

  @doc "The project's schedules, by id. Filters: `definition_id`, `limit`, `cursor`, `project`."
  @spec list_schedules(client(), keyword()) :: result(Mcpd.ScheduleListResponse.t())
  def list_schedules(client, filters \\ []),
    do: Runs.call(client, :get, "/schedules", filters, nil, Mcpd.ScheduleListResponse)

  @doc "Delete a schedule and its history. The runs it started stay."
  @spec delete_schedule(client(), String.t(), keyword()) :: :ok | {:error, term()}
  def delete_schedule(client, id, opts \\ []) do
    case Runs.call(client, :delete, path(id), scope(opts), nil, Mcpd.DeleteResult) do
      {:ok, _} -> :ok
      failure -> failure
    end
  end

  @doc "Stop a schedule's fires until it is resumed."
  @spec pause_schedule(client(), String.t(), keyword()) :: result(Mcpd.Schedule.t())
  def pause_schedule(client, id, opts \\ []),
    do: Runs.call(client, :post, path(id) <> "/pause", scope(opts), %{}, Mcpd.Schedule)

  @doc "Start a schedule's fires again, from the first after now. What passed while it was paused is not made up."
  @spec resume_schedule(client(), String.t(), keyword()) :: result(Mcpd.Schedule.t())
  def resume_schedule(client, id, opts \\ []),
    do: Runs.call(client, :post, path(id) <> "/resume", scope(opts), %{}, Mcpd.Schedule)

  @doc "Start one run now, whatever `overlap` says. The next fire does not move. Options: `idempotency_key`, `project`."
  @spec run_schedule(client(), String.t(), keyword()) :: result(Mcpd.Run.t())
  def run_schedule(client, id, opts \\ []),
    do: Runs.call(client, :post, path(id) <> "/run", scope(opts), %{idempotency_key: opts[:idempotency_key]}, Mcpd.Run)

  @doc """
  A schedule's history, newest first: every fire that started, was skipped, was
  missed or failed. Options: `limit`, `cursor`, `project`.
  """
  @spec list_schedule_fires(client(), String.t(), keyword()) :: result(Mcpd.ScheduleFireListResponse.t())
  def list_schedule_fires(client, id, opts \\ []),
    do: Runs.call(client, :get, path(id) <> "/fires", opts, nil, Mcpd.ScheduleFireListResponse)

  defp path(id), do: "/schedules/" <> URI.encode(id, &URI.char_unreserved?/1)
  defp scope(opts), do: if(opts[:project], do: [project: opts[:project]], else: [])
end
