defmodule Mcpd.Cases do
  @moduledoc """
  The dataset case an experiment's target is answering, the tools it may call
  there, and what an experiment has to reach (contract section 5.2).

  Every function here is also reachable through `Mcpd`.
  """

  alias Mcpd.Context

  # A tool call answered from a case's mocks says so.
  @mocked_attribute "mcpd.tool_mocked"

  defmodule Current do
    @moduledoc "What `Mcpd.current_case/0` returns inside an experiment's target."

    @type t :: %__MODULE__{
            item: Mcpd.DatasetItem.t(),
            turn: pos_integer() | nil,
            thread_id: String.t() | nil
          }

    @enforce_keys [:item]
    defstruct [:item, :turn, :thread_id]
  end

  @doc """
  The dataset case an experiment's target is answering, or `nil` outside one.

  `turn` counts from 1 and `thread_id` is the thread every turn runs on, both
  for a case with `turns`. It follows the active span.
  """
  @spec current_case() :: Current.t() | nil
  def current_case do
    case Context.current() do
      %{case: current} -> current
      _ -> nil
    end
  end

  @doc """
  Build what an experiment has to reach, for `run_experiment/4` and
  `assert_passed/3`.

      Mcpd.pass_marks(
        gates: ["no_errors"],
        min: %{"faithfulness" => 0.7},
        max: %{"toxicity" => 0.1}
      )

  `gates` names scorers whose every score must be perfect. `min` and `max` give
  the lowest and highest mean per scorer.
  """
  @spec pass_marks(keyword()) :: Mcpd.PassMarks.t()
  def pass_marks(opts) do
    opts = Keyword.validate!(opts, gates: [], min: %{}, max: %{})
    {min, max} = {Map.new(opts[:min]), Map.new(opts[:max])}

    thresholds =
      for id <- Enum.uniq(Map.keys(min) ++ Map.keys(max)) do
        %Mcpd.ScoreThreshold{scorer_id: id, min: min[id], max: max[id]}
      end

    %Mcpd.PassMarks{gates: opts[:gates], thresholds: thresholds}
  end

  @doc """
  Call a tool inside a `tool_call` span that records its input and output.

  In an experiment, a case with `tool_mocks` answers from them, and a tool it
  does not declare raises `Mcpd.UndeclaredToolError` without calling `fun`. A
  mock's `error` raises `Mcpd.ToolMockError`. Anywhere else `fun` is called
  with the input.
  """
  @spec call_tool(pid(), String.t(), term(), (term() -> term())) :: term()
  def call_tool(client, name, input, fun) when is_function(fun, 1) do
    answer = answer(current_case(), name, input)
    attributes = if match?({:mock, _}, answer), do: %{@mocked_attribute => true}, else: %{}
    opts = [kind: :tool_call, input: input, capture_output: true, attributes: attributes]

    Mcpd.with_span(client, name, opts, fn ->
      case answer do
        :real -> fun.(input)
        {:mock, %{error: error}} when is_binary(error) -> raise Mcpd.ToolMockError, message: error
        {:mock, mock} -> mock.output
        {:undeclared, item} -> raise Mcpd.UndeclaredToolError, tool: name, item: item
      end
    end)
  end

  defp answer(%Current{item: %{tool_mocks: mocks} = item}, name, input) when is_list(mocks) do
    mocks = Enum.filter(mocks, &(&1.tool == name))
    sent = json(input)

    mock =
      Enum.find(mocks, &(given?(&1.input) and json(&1.input) == sent)) ||
        Enum.find(mocks, &(not given?(&1.input)))

    if mock, do: {:mock, mock}, else: {:undeclared, item}
  end

  defp answer(_current, _name, _input), do: :real

  defp given?(value), do: value not in [nil, :null]

  # The value as JSON would carry it, so `%{id: 1}` and `%{"id" => 1}` are the
  # same arguments.
  defp json(nil), do: :null
  defp json(value) when is_boolean(value) or value == :null, do: value
  defp json(value) when is_atom(value), do: Atom.to_string(value)
  defp json(%{__struct__: _} = struct), do: struct |> Map.from_struct() |> json()
  defp json(%{} = map), do: Map.new(map, fn {k, v} -> {to_string(k), json(v)} end)
  defp json(list) when is_list(list), do: Enum.map(list, &json/1)
  defp json(other), do: other
end

defmodule Mcpd.UndeclaredToolError do
  @moduledoc """
  Raised by `Mcpd.call_tool/4` for a tool the case declares no mock for. The
  real tool was not called.
  """
  defexception [:tool, :item]

  @impl true
  def message(%{tool: tool, item: item}) do
    declared = item.tool_mocks |> Enum.map(& &1.tool) |> Enum.uniq()
    listed = if declared == [], do: "", else: " It declares: #{Enum.join(declared, ", ")}."

    "case #{item.item_id} has no mock for this call to the tool #{inspect(tool)}, and a case " <>
      "with tool_mocks runs no real tool.#{listed} Add a mock for it, or remove tool_mocks " <>
      "from the case"
  end
end

defmodule Mcpd.ToolMockError do
  @moduledoc "Raised by `Mcpd.call_tool/4` with the message of a mock's `error`."
  defexception [:message]
end

defmodule Mcpd.NotPassedError do
  @moduledoc "Raised by `Mcpd.assert_passed/3`. ExUnit reports it as a failed test."
  defexception [:experiment_id, :verdict]

  @impl true
  def message(%{experiment_id: id, verdict: verdict}) do
    case Enum.reject(verdict.marks, & &1.passed) do
      [] ->
        "experiment #{id} has no pass marks, so nothing says it is good enough. Give " <>
          "assert_passed some, or create the experiment with pass_marks"

      failed ->
        lines = Enum.map(failed, &"  #{&1.scorer_id} (#{&1.kind}): #{&1.reason}")
        Enum.join(["experiment #{id} does not pass:" | lines], "\n")
    end
  end
end
