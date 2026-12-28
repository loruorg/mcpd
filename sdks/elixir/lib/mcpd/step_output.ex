defmodule Mcpd.StepOutput do
  @moduledoc false

  # Sends what a body says while it runs, beside the body, from a process of its
  # own. What was pushed goes to the daemon in order, a batch at a time, and what
  # cannot be sent is tried again until the step ends. The body never hears about
  # any of it: this is for whoever is watching, and the step's output is what the
  # run goes on with.

  # How long the first item of a batch waits for others.
  @gather_ms 100
  # How long a batch that could not be sent waits.
  @again_ms 1_000
  # How long the end of a step waits for the last of it to be sent.
  @flush_ms 5_000
  # The most items one call takes.
  @batch 500
  # The most items kept while the daemon cannot be reached.
  @held 10_000
  # Text is joined to the text before it up to this many bytes.
  @joined 8_192

  alias Mcpd.Http

  # `send` takes an index and a list of items and answers as `Mcpd.append_deltas/4`.
  def start(send) do
    owner = self()

    spawn(fn ->
      Process.monitor(owner)
      loop(%{send: send, held: [], open: false, count: 0, index: 0, due: nil})
    end)
  end

  def push(pid, item), do: send(pid, {:push, item})

  # Send what is left, once, and take nothing more.
  def finish(pid) do
    ref = Process.monitor(pid)
    send(pid, :finish)

    receive do
      {:DOWN, ^ref, :process, ^pid, _} -> :ok
    after
      @flush_ms ->
        Process.demonitor(ref, [:flush])
        stop(pid)
    end
  end

  # Send nothing more.
  def stop(pid), do: Process.exit(pid, :kill)

  # `held` is newest first. `open` is whether text may join the newest: not once
  # it was sent, for the daemon may have it. `due` is when it is sent next.
  defp loop(state) do
    wait = if state.due, do: max(state.due - now(), 0), else: :infinity

    receive do
      {:push, item} -> state |> hold(item) |> schedule(@gather_ms) |> loop()
      :finish -> drain(state)
      {:DOWN, _, :process, _, _} -> :ok
    after
      wait ->
        case drain(%{state | due: nil}) do
          {:ok, state} -> loop(state)
          {:again, state} -> state |> schedule(@again_ms) |> loop()
          :stop -> refuse()
        end
    end
  end

  # Nothing more will be taken. What is pushed is dropped until the step ends.
  defp refuse do
    receive do
      :finish -> :ok
      {:DOWN, _, :process, _, _} -> :ok
      _ -> refuse()
    end
  end

  defp hold(%{open: true, held: [last | rest]} = state, item)
       when is_binary(last) and is_binary(item) and byte_size(last) + byte_size(item) <= @joined,
       do: %{state | held: [last <> item | rest]}

  defp hold(%{count: count} = state, _item) when count >= @held, do: state
  defp hold(state, item), do: %{state | held: [item | state.held], open: true, count: state.count + 1}

  defp schedule(%{due: nil} = state, ms), do: %{state | due: now() + ms}
  defp schedule(state, _ms), do: state

  defp drain(%{held: []} = state), do: {:ok, state}

  defp drain(state) do
    {items, rest} = state.held |> Enum.reverse() |> Enum.split(@batch)

    case state.send.(state.index, items) do
      {:ok, %{full: true}} -> :stop
      {:ok, _} ->
        drain(%{state | held: Enum.reverse(rest), count: length(rest), index: state.index + length(items)})

      # An answer that will not change: the lease is lost, or this daemon does
      # not take the call.
      {:error, {:conflict, _}} -> :stop
      {:error, reason} -> if Http.retryable?(reason), do: {:again, %{state | open: false}}, else: :stop
    end
  end

  defp now, do: System.monotonic_time(:millisecond)
end
