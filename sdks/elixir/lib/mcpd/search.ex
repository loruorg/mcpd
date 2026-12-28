defmodule Mcpd.Search do
  @moduledoc """
  Combined filters and analytics (SDK contract 5.0).

      import Mcpd.Search

      slow_and_failed =
        all_of([
          where("outcome", :eq, "failed"),
          where("metadata.tier", :in, ["gold", "platinum"]),
          some_span(where("duration_ms", :gt, 5000))
        ])

      {:ok, page} = Mcpd.query_traces(client, slow_and_failed, from: "-7d")

  Field names are the daemon's. A name it does not have is refused by the
  daemon, with the names it does have.
  """

  alias Mcpd.{Codec, Config, Http, Runs, Worker}

  @typedoc "A filter as the daemon reads it. Build one with the functions here."
  @type filter :: %{String.t() => term()}

  @operators Mcpd.FilterOp.values()

  @doc """
  One condition: `where("duration_ms", :gt, 1500)`.

  A condition on a field with no value is false, so `:ne` and `:not_in` match a
  row that has none. A time is a `DateTime`, an RFC 3339 string, or a string
  relative to now such as `"-24h"`. An operator the contract does not have
  raises `FunctionClauseError`.
  """
  @spec where(String.t(), Mcpd.FilterOp.t(), term()) :: filter()
  def where(field, op, value) when is_binary(field) and op in @operators do
    %{"field" => field, "op" => Atom.to_string(op), "value" => value}
  end

  @doc "The field has a value. For the opposite, `none_of([exists(field)])`."
  @spec exists(String.t()) :: filter()
  def exists(field), do: where(field, :exists, true)

  @doc "Every one of these matches."
  @spec all_of([filter()]) :: filter()
  def all_of(filters) when is_list(filters), do: %{"and" => filters}

  @doc "At least one of these matches."
  @spec any_of([filter()]) :: filter()
  def any_of(filters) when is_list(filters), do: %{"or" => filters}

  @doc "None of these matches."
  @spec none_of([filter()]) :: filter()
  def none_of([filter]), do: %{"not" => filter}
  def none_of(filters) when is_list(filters), do: %{"not" => any_of(filters)}

  @doc "On runs: one step of the run matches. The fields inside are a step's."
  @spec some_span(filter()) :: filter()
  def some_span(filter), do: %{"some_span" => filter}

  @doc "On steps: the run the step belongs to matches. The fields inside are a run's."
  @spec in_trace(filter()) :: filter()
  def in_trace(filter), do: %{"in_trace" => filter}

  @doc """
  The runs that match a filter, or every run for `nil`.

  Options are the other fields of `Mcpd.TraceSearch`: `project`, `from`, `to`,
  `preview`, `sort`, `order`, `limit` and `cursor`. Any other raises
  `ArgumentError` before a request is made.
  """
  @spec query_traces(pid(), filter() | nil, keyword()) ::
          {:ok, Mcpd.TraceListResponse.t()} | {:error, term()}
  def query_traces(client, filter, opts \\ []) do
    opts = Keyword.validate!(opts, [:project, :from, :to, :preview, :sort, :order, :limit, :cursor])
    post(client, "/traces/query", [{:filter, filter} | opts], Mcpd.TraceListResponse)
  end

  @doc """
  The steps, across every run, that match a filter, or every step for `nil`.

  Options are the other fields of `Mcpd.SpanSearch`, as for `query_traces/3`
  without `preview`.
  """
  @spec query_spans(pid(), filter() | nil, keyword()) ::
          {:ok, Mcpd.SpanListResponse.t()} | {:error, term()}
  def query_spans(client, filter, opts \\ []) do
    opts = Keyword.validate!(opts, [:project, :from, :to, :sort, :order, :limit, :cursor])
    post(client, "/spans/query", [{:filter, filter} | opts], Mcpd.SpanListResponse)
  end

  @doc """
  Count, sum and average one signal over a window.

      Mcpd.query_analytics(client, :spans, [%{agg: :p95, field: "duration_ms"}],
        group_by: ["model"], bucket: "1h", from: "-7d")

  `source` is an `Mcpd.QuerySource`. A measure is an `Mcpd.Measure` or a map
  with its fields. Options are the other fields of `Mcpd.AnalyticsQuery`:
  `project`, `filter`, `from`, `to`, `group_by`, `bucket`, `compare_previous`,
  `order` and `limit`. The `group`, `values` and `previous` of a row are maps
  whose keys are the fields and labels of the query, as strings.
  """
  @spec query_analytics(pid(), Mcpd.QuerySource.t(), [Mcpd.Measure.t() | map()], keyword()) ::
          {:ok, Mcpd.AnalyticsResult.t()} | {:error, term()}
  def query_analytics(client, source, measures, opts \\ []) when is_list(measures) do
    opts =
      Keyword.validate!(opts, [
        :project,
        :filter,
        :from,
        :to,
        :group_by,
        :bucket,
        :compare_previous,
        :order,
        :limit
      ])

    post(client, "/analytics/query", [source: source, measures: measures] ++ opts, Mcpd.AnalyticsResult)
  end

  # The project goes in the body, and the client's is the default as in every
  # other read. A field set to `nil` is left out by `Runs.wire/1`.
  defp post(client, path, fields, module) do
    case Worker.config(client) do
      nil ->
        {:error, :no_client}

      config ->
        body = fields |> Map.new() |> Map.update(:project, config.project, &(&1 || config.project))
        opts = [api_key: config.api_key, timeout: config.timeout]

        case Http.post_json(Config.api_url(config, path), Runs.wire(body), opts) do
          {:ok, answer} -> {:ok, Codec.decode(module, answer)}
          {:error, _} = failure -> failure
        end
    end
  end
end
