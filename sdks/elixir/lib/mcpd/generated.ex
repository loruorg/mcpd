# GENERATED FILE. DO NOT EDIT.
#
# Produced from spec/mcpd.spec.json by tools/codegen.
# Edit the spec and run `make gen`. `make check` fails if this file drifts.

# credo:disable-for-this-file

defmodule Mcpd.Spec do
  @moduledoc """
  The version of `spec/mcpd.spec.json` every module in this file came from.

  A daemon reports the same string as `spec_version` on `/healthz`. Compare
  the two at connect time. A mismatch caught there names the problem; the
  same mismatch found later shows up as a field missing for no visible
  reason.
  """

  @spec_version "1.0.0"

  @doc "The spec version this SDK was generated from."
  @spec spec_version() :: String.t()
  def spec_version, do: @spec_version

  @key_routes [
    {:post, "/v1/ingest", :ingest},
    {:post, "/v1/api/traces/query", :read},
    {:post, "/v1/api/spans/query", :read},
    {:post, "/v1/api/scores", :write},
    {:delete, "/v1/api/scores/{score_id}", :write},
    {:post, "/v1/api/feedback", :write},
    {:delete, "/v1/api/feedback/{feedback_id}", :write},
    {:post, "/v1/api/review-queue", :write},
    {:patch, "/v1/api/review-queue/{review_id}", :write},
    {:put, "/v1/api/annotation-fields", :write},
    {:post, "/v1/api/analytics/query", :read},
    {:post, "/v1/api/dashboards", :write},
    {:put, "/v1/api/dashboards/{id}", :write},
    {:delete, "/v1/api/dashboards/{id}", :write},
    {:post, "/v1/api/score", :write},
    {:post, "/v1/api/scorer-definitions", :write},
    {:post, "/v1/api/evaluation-rules", :write},
    {:post, "/v1/api/datasets", :write},
    {:patch, "/v1/api/datasets/{dataset_id}", :write},
    {:delete, "/v1/api/datasets/{dataset_id}", :write},
    {:post, "/v1/api/datasets/{dataset_id}/items", :write},
    {:patch, "/v1/api/datasets/{dataset_id}/items/{item_id}", :write},
    {:delete, "/v1/api/datasets/{dataset_id}/items/{item_id}", :write},
    {:post, "/v1/api/datasets/{dataset_id}/import", :write},
    {:post, "/v1/api/datasets/{dataset_id}/capture", :write},
    {:post, "/v1/api/datasets/{dataset_id}/versions", :write},
    {:post, "/v1/api/experiments", :write},
    {:post, "/v1/api/experiments/run", :write},
    {:patch, "/v1/api/experiments/{experiment_id}", :write},
    {:delete, "/v1/api/experiments/{experiment_id}", :write},
    {:post, "/v1/api/experiments/{experiment_id}/score", :write},
    {:post, "/v1/api/threads/{thread_id}/score", :write},
    {:post, "/v1/api/experiments/{experiment_id}/verdict", :write},
    {:post, "/v1/api/prompts", :write},
    {:post, "/v1/api/prompts/{name}/run", :write},
    {:put, "/v1/api/prompts/{name}/labels/{label}", :write},
    {:delete, "/v1/api/prompts/{name}/labels/{label}", :write},
    {:post, "/v1/api/definitions", :write},
    {:post, "/v1/api/runs", :execute},
    {:post, "/v1/api/runs/{run_id}/cancel", :execute},
    {:post, "/v1/api/runs/{run_id}/rerun", :execute},
    {:post, "/v1/api/runs/{run_id}/signal", :execute},
    {:post, "/v1/api/events", :execute},
    {:put, "/v1/api/schedules/{schedule_id}", :execute},
    {:delete, "/v1/api/schedules/{schedule_id}", :execute},
    {:post, "/v1/api/schedules/{schedule_id}/pause", :execute},
    {:post, "/v1/api/schedules/{schedule_id}/resume", :execute},
    {:post, "/v1/api/schedules/{schedule_id}/run", :execute},
    {:post, "/v1/api/workers/register", :worker},
    {:post, "/v1/api/steps/claim", :worker},
    {:post, "/v1/api/steps/{lease_id}/started", :worker},
    {:post, "/v1/api/steps/{lease_id}/heartbeat", :worker},
    {:post, "/v1/api/steps/{lease_id}/deltas", :worker},
    {:post, "/v1/api/steps/{lease_id}/complete", :worker},
    {:post, "/v1/api/steps/{lease_id}/fail", :worker},
    {:post, "/v1/api/monitors/{id}/ack", :write},
    {:post, "/v1/api/monitors", :write},
    {:put, "/v1/api/monitors/{id}", :write},
    {:delete, "/v1/api/monitors/{id}", :write},
    {:post, "/v1/api/monitors/backtest", :read},
    {:post, "/v1/api/slos/{id}/ack", :write},
    {:post, "/v1/api/slos", :write},
    {:put, "/v1/api/slos/{id}", :write},
    {:delete, "/v1/api/slos/{id}", :write},
    {:post, "/v1/api/deliveries/{id}/retry", :write}
  ]

  @doc "The scope each request needs, for every request that is not a GET. A GET needs `:read`."
  @spec key_routes() :: [{atom(), String.t(), Mcpd.KeyScope.t()}]
  def key_routes, do: @key_routes
end

defmodule Mcpd.SpanKind do
  @moduledoc """
  What an operation *is*. The kind drives how a span is rendered in the waterfall, which attributes are meaningful, and which metrics are auto-extracted from it.
  """

  @type t ::
          :agent_run |
          :model_generation |
          :model_step |
          :model_inference |
          :model_chunk |
          :tool_call |
          :client_tool_call |
          :provider_tool_call |
          :mcp_tool_call |
          :handoff |
          :workflow_run |
          :workflow_step |
          :workflow_conditional |
          :workflow_conditional_eval |
          :workflow_parallel |
          :workflow_loop |
          :workflow_sleep |
          :workflow_wait_event |
          :memory_operation |
          :rag_ingestion |
          :rag_embedding |
          :rag_vector_operation |
          :rag_action |
          :graph_action |
          :processor_run |
          :scorer_run |
          :scorer_step |
          :guardrail |
          :retrieval |
          :mapping |
          :skill_resolution |
          :workspace_action |
          :http_request |
          :generic

  @values [
    :agent_run,
    :model_generation,
    :model_step,
    :model_inference,
    :model_chunk,
    :tool_call,
    :client_tool_call,
    :provider_tool_call,
    :mcp_tool_call,
    :handoff,
    :workflow_run,
    :workflow_step,
    :workflow_conditional,
    :workflow_conditional_eval,
    :workflow_parallel,
    :workflow_loop,
    :workflow_sleep,
    :workflow_wait_event,
    :memory_operation,
    :rag_ingestion,
    :rag_embedding,
    :rag_vector_operation,
    :rag_action,
    :graph_action,
    :processor_run,
    :scorer_run,
    :scorer_step,
    :guardrail,
    :retrieval,
    :mapping,
    :skill_resolution,
    :workspace_action,
    :http_request,
    :generic,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:agent_run), do: "agent_run"
  def to_wire(:model_generation), do: "model_generation"
  def to_wire(:model_step), do: "model_step"
  def to_wire(:model_inference), do: "model_inference"
  def to_wire(:model_chunk), do: "model_chunk"
  def to_wire(:tool_call), do: "tool_call"
  def to_wire(:client_tool_call), do: "client_tool_call"
  def to_wire(:provider_tool_call), do: "provider_tool_call"
  def to_wire(:mcp_tool_call), do: "mcp_tool_call"
  def to_wire(:handoff), do: "handoff"
  def to_wire(:workflow_run), do: "workflow_run"
  def to_wire(:workflow_step), do: "workflow_step"
  def to_wire(:workflow_conditional), do: "workflow_conditional"
  def to_wire(:workflow_conditional_eval), do: "workflow_conditional_eval"
  def to_wire(:workflow_parallel), do: "workflow_parallel"
  def to_wire(:workflow_loop), do: "workflow_loop"
  def to_wire(:workflow_sleep), do: "workflow_sleep"
  def to_wire(:workflow_wait_event), do: "workflow_wait_event"
  def to_wire(:memory_operation), do: "memory_operation"
  def to_wire(:rag_ingestion), do: "rag_ingestion"
  def to_wire(:rag_embedding), do: "rag_embedding"
  def to_wire(:rag_vector_operation), do: "rag_vector_operation"
  def to_wire(:rag_action), do: "rag_action"
  def to_wire(:graph_action), do: "graph_action"
  def to_wire(:processor_run), do: "processor_run"
  def to_wire(:scorer_run), do: "scorer_run"
  def to_wire(:scorer_step), do: "scorer_step"
  def to_wire(:guardrail), do: "guardrail"
  def to_wire(:retrieval), do: "retrieval"
  def to_wire(:mapping), do: "mapping"
  def to_wire(:skill_resolution), do: "skill_resolution"
  def to_wire(:workspace_action), do: "workspace_action"
  def to_wire(:http_request), do: "http_request"
  def to_wire(:generic), do: "generic"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("agent_run"), do: {:ok, :agent_run}
  def from_wire("model_generation"), do: {:ok, :model_generation}
  def from_wire("model_step"), do: {:ok, :model_step}
  def from_wire("model_inference"), do: {:ok, :model_inference}
  def from_wire("model_chunk"), do: {:ok, :model_chunk}
  def from_wire("tool_call"), do: {:ok, :tool_call}
  def from_wire("client_tool_call"), do: {:ok, :client_tool_call}
  def from_wire("provider_tool_call"), do: {:ok, :provider_tool_call}
  def from_wire("mcp_tool_call"), do: {:ok, :mcp_tool_call}
  def from_wire("handoff"), do: {:ok, :handoff}
  def from_wire("workflow_run"), do: {:ok, :workflow_run}
  def from_wire("workflow_step"), do: {:ok, :workflow_step}
  def from_wire("workflow_conditional"), do: {:ok, :workflow_conditional}
  def from_wire("workflow_conditional_eval"), do: {:ok, :workflow_conditional_eval}
  def from_wire("workflow_parallel"), do: {:ok, :workflow_parallel}
  def from_wire("workflow_loop"), do: {:ok, :workflow_loop}
  def from_wire("workflow_sleep"), do: {:ok, :workflow_sleep}
  def from_wire("workflow_wait_event"), do: {:ok, :workflow_wait_event}
  def from_wire("memory_operation"), do: {:ok, :memory_operation}
  def from_wire("rag_ingestion"), do: {:ok, :rag_ingestion}
  def from_wire("rag_embedding"), do: {:ok, :rag_embedding}
  def from_wire("rag_vector_operation"), do: {:ok, :rag_vector_operation}
  def from_wire("rag_action"), do: {:ok, :rag_action}
  def from_wire("graph_action"), do: {:ok, :graph_action}
  def from_wire("processor_run"), do: {:ok, :processor_run}
  def from_wire("scorer_run"), do: {:ok, :scorer_run}
  def from_wire("scorer_step"), do: {:ok, :scorer_step}
  def from_wire("guardrail"), do: {:ok, :guardrail}
  def from_wire("retrieval"), do: {:ok, :retrieval}
  def from_wire("mapping"), do: {:ok, :mapping}
  def from_wire("skill_resolution"), do: {:ok, :skill_resolution}
  def from_wire("workspace_action"), do: {:ok, :workspace_action}
  def from_wire("http_request"), do: {:ok, :http_request}
  def from_wire("generic"), do: {:ok, :generic}
  def from_wire(_), do: :error
end

defmodule Mcpd.SpanStatus do
  @moduledoc """
  The outcome of an operation.
  """

  @type t :: :unset | :ok | :error | :cancelled

  @values [
    :unset,
    :ok,
    :error,
    :cancelled,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:unset), do: "unset"
  def to_wire(:ok), do: "ok"
  def to_wire(:error), do: "error"
  def to_wire(:cancelled), do: "cancelled"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("unset"), do: {:ok, :unset}
  def from_wire("ok"), do: {:ok, :ok}
  def from_wire("error"), do: {:ok, :error}
  def from_wire("cancelled"), do: {:ok, :cancelled}
  def from_wire(_), do: :error
end

defmodule Mcpd.SpanOutcome do
  @moduledoc """
  How a step or a run ended, as one word to filter and count by. mcpd derives it from the status, the error, the end time and a guardrail's verdict, so a producer never sends it.
  """

  @type t :: :running | :succeeded | :failed | :cancelled | :blocked

  @values [
    :running,
    :succeeded,
    :failed,
    :cancelled,
    :blocked,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:running), do: "running"
  def to_wire(:succeeded), do: "succeeded"
  def to_wire(:failed), do: "failed"
  def to_wire(:cancelled), do: "cancelled"
  def to_wire(:blocked), do: "blocked"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("running"), do: {:ok, :running}
  def from_wire("succeeded"), do: {:ok, :succeeded}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire("cancelled"), do: {:ok, :cancelled}
  def from_wire("blocked"), do: {:ok, :blocked}
  def from_wire(_), do: :error
end

defmodule Mcpd.QuerySource do
  @moduledoc """
  Which stored signal a query reads.
  """

  @type t :: :traces | :spans | :scores | :feedback | :metrics

  @values [
    :traces,
    :spans,
    :scores,
    :feedback,
    :metrics,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:traces), do: "traces"
  def to_wire(:spans), do: "spans"
  def to_wire(:scores), do: "scores"
  def to_wire(:feedback), do: "feedback"
  def to_wire(:metrics), do: "metrics"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("traces"), do: {:ok, :traces}
  def from_wire("spans"), do: {:ok, :spans}
  def from_wire("scores"), do: {:ok, :scores}
  def from_wire("feedback"), do: {:ok, :feedback}
  def from_wire("metrics"), do: {:ok, :metrics}
  def from_wire(_), do: :error
end

defmodule Mcpd.FilterOp do
  @moduledoc """
  What a filter condition asks of its field. A condition on a field with no value is false, so `ne` and `not_in`, which are its opposites, match a row that has none.
  """

  @type t ::
          :eq |
          :ne |
          :in |
          :not_in |
          :gt |
          :gte |
          :lt |
          :lte |
          :contains |
          :starts_with |
          :exists

  @values [
    :eq,
    :ne,
    :in,
    :not_in,
    :gt,
    :gte,
    :lt,
    :lte,
    :contains,
    :starts_with,
    :exists,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:eq), do: "eq"
  def to_wire(:ne), do: "ne"
  def to_wire(:in), do: "in"
  def to_wire(:not_in), do: "not_in"
  def to_wire(:gt), do: "gt"
  def to_wire(:gte), do: "gte"
  def to_wire(:lt), do: "lt"
  def to_wire(:lte), do: "lte"
  def to_wire(:contains), do: "contains"
  def to_wire(:starts_with), do: "starts_with"
  def to_wire(:exists), do: "exists"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("eq"), do: {:ok, :eq}
  def from_wire("ne"), do: {:ok, :ne}
  def from_wire("in"), do: {:ok, :in}
  def from_wire("not_in"), do: {:ok, :not_in}
  def from_wire("gt"), do: {:ok, :gt}
  def from_wire("gte"), do: {:ok, :gte}
  def from_wire("lt"), do: {:ok, :lt}
  def from_wire("lte"), do: {:ok, :lte}
  def from_wire("contains"), do: {:ok, :contains}
  def from_wire("starts_with"), do: {:ok, :starts_with}
  def from_wire("exists"), do: {:ok, :exists}
  def from_wire(_), do: :error
end

defmodule Mcpd.AggregateFn do
  @moduledoc """
  How a measure turns the rows of a group into one number.
  """

  @type t ::
          :count |
          :count_distinct |
          :sum |
          :mean |
          :min |
          :max |
          :p50 |
          :p90 |
          :p95 |
          :p99 |
          :share

  @values [
    :count,
    :count_distinct,
    :sum,
    :mean,
    :min,
    :max,
    :p50,
    :p90,
    :p95,
    :p99,
    :share,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:count), do: "count"
  def to_wire(:count_distinct), do: "count_distinct"
  def to_wire(:sum), do: "sum"
  def to_wire(:mean), do: "mean"
  def to_wire(:min), do: "min"
  def to_wire(:max), do: "max"
  def to_wire(:p50), do: "p50"
  def to_wire(:p90), do: "p90"
  def to_wire(:p95), do: "p95"
  def to_wire(:p99), do: "p99"
  def to_wire(:share), do: "share"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("count"), do: {:ok, :count}
  def from_wire("count_distinct"), do: {:ok, :count_distinct}
  def from_wire("sum"), do: {:ok, :sum}
  def from_wire("mean"), do: {:ok, :mean}
  def from_wire("min"), do: {:ok, :min}
  def from_wire("max"), do: {:ok, :max}
  def from_wire("p50"), do: {:ok, :p50}
  def from_wire("p90"), do: {:ok, :p90}
  def from_wire("p95"), do: {:ok, :p95}
  def from_wire("p99"), do: {:ok, :p99}
  def from_wire("share"), do: {:ok, :share}
  def from_wire(_), do: :error
end

defmodule Mcpd.WidgetKind do
  @moduledoc """
  How a widget of a dashboard draws its answer.
  """

  @type t :: :number | :series | :breakdown | :table

  @values [
    :number,
    :series,
    :breakdown,
    :table,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:number), do: "number"
  def to_wire(:series), do: "series"
  def to_wire(:breakdown), do: "breakdown"
  def to_wire(:table), do: "table"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("number"), do: {:ok, :number}
  def from_wire("series"), do: {:ok, :series}
  def from_wire("breakdown"), do: {:ok, :breakdown}
  def from_wire("table"), do: {:ok, :table}
  def from_wire(_), do: :error
end

defmodule Mcpd.SignalType do
  @moduledoc """
  The six signals mcpd stores. Every one of them is correlated by trace id, most of them by span id as well, and every one of them passes through the same redaction pipeline.
  """

  @type t :: :span | :log | :metric | :score | :feedback | :aspect_note

  @values [
    :span,
    :log,
    :metric,
    :score,
    :feedback,
    :aspect_note,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:span), do: "span"
  def to_wire(:log), do: "log"
  def to_wire(:metric), do: "metric"
  def to_wire(:score), do: "score"
  def to_wire(:feedback), do: "feedback"
  def to_wire(:aspect_note), do: "aspect_note"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("span"), do: {:ok, :span}
  def from_wire("log"), do: {:ok, :log}
  def from_wire("metric"), do: {:ok, :metric}
  def from_wire("score"), do: {:ok, :score}
  def from_wire("feedback"), do: {:ok, :feedback}
  def from_wire("aspect_note"), do: {:ok, :aspect_note}
  def from_wire(_), do: :error
end

defmodule Mcpd.LogLevel do
  @moduledoc """
  Severity, ordered. Filtering is always `>=`.
  """

  @type t :: :trace | :debug | :info | :warn | :error | :fatal

  @values [
    :trace,
    :debug,
    :info,
    :warn,
    :error,
    :fatal,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:trace), do: "trace"
  def to_wire(:debug), do: "debug"
  def to_wire(:info), do: "info"
  def to_wire(:warn), do: "warn"
  def to_wire(:error), do: "error"
  def to_wire(:fatal), do: "fatal"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("trace"), do: {:ok, :trace}
  def from_wire("debug"), do: {:ok, :debug}
  def from_wire("info"), do: {:ok, :info}
  def from_wire("warn"), do: {:ok, :warn}
  def from_wire("error"), do: {:ok, :error}
  def from_wire("fatal"), do: {:ok, :fatal}
  def from_wire(_), do: :error

  @doc "Ordered severity. Filtering is always `>=`."
  @spec severity(t()) :: integer()
  def severity(:trace), do: 1
  def severity(:debug), do: 5
  def severity(:info), do: 9
  def severity(:warn), do: 13
  def severity(:error), do: 17
  def severity(:fatal), do: 21
end

defmodule Mcpd.MetricKind do
  @moduledoc """
  How a numeric observation aggregates.
  """

  @type t :: :counter | :gauge | :histogram

  @values [
    :counter,
    :gauge,
    :histogram,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:counter), do: "counter"
  def to_wire(:gauge), do: "gauge"
  def to_wire(:histogram), do: "histogram"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("counter"), do: {:ok, :counter}
  def from_wire("gauge"), do: {:ok, :gauge}
  def from_wire("histogram"), do: {:ok, :histogram}
  def from_wire(_), do: :error
end

defmodule Mcpd.SamplingKind do
  @moduledoc """
  How mcpd decides which traces to keep.
  """

  @type t :: :always | :never | :ratio | :deterministic | :tail

  @values [
    :always,
    :never,
    :ratio,
    :deterministic,
    :tail,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:always), do: "always"
  def to_wire(:never), do: "never"
  def to_wire(:ratio), do: "ratio"
  def to_wire(:deterministic), do: "deterministic"
  def to_wire(:tail), do: "tail"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("always"), do: {:ok, :always}
  def from_wire("never"), do: {:ok, :never}
  def from_wire("ratio"), do: {:ok, :ratio}
  def from_wire("deterministic"), do: {:ok, :deterministic}
  def from_wire("tail"), do: {:ok, :tail}
  def from_wire(_), do: :error
end

defmodule Mcpd.RedactionMode do
  @moduledoc """
  What happens to a value a redaction rule matched.
  """

  @type t :: :drop | :mask | :partial | :hash

  @values [
    :drop,
    :mask,
    :partial,
    :hash,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:drop), do: "drop"
  def to_wire(:mask), do: "mask"
  def to_wire(:partial), do: "partial"
  def to_wire(:hash), do: "hash"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("drop"), do: {:ok, :drop}
  def from_wire("mask"), do: {:ok, :mask}
  def from_wire("partial"), do: {:ok, :partial}
  def from_wire("hash"), do: {:ok, :hash}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScoreSource do
  @moduledoc """
  Where a score came from. Kept separate from the scorer's identity so the same scorer can run in more than one context.
  """

  @type t :: :live | :offline | :experiment | :manual

  @values [
    :live,
    :offline,
    :experiment,
    :manual,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:live), do: "live"
  def to_wire(:offline), do: "offline"
  def to_wire(:experiment), do: "experiment"
  def to_wire(:manual), do: "manual"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("live"), do: {:ok, :live}
  def from_wire("offline"), do: {:ok, :offline}
  def from_wire("experiment"), do: {:ok, :experiment}
  def from_wire("manual"), do: {:ok, :manual}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScorerKind do
  @moduledoc """
  How a scorer reaches its answer.
  """

  @type t :: :code | :judge | :criterion | :custom

  @values [
    :code,
    :judge,
    :criterion,
    :custom,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:code), do: "code"
  def to_wire(:judge), do: "judge"
  def to_wire(:criterion), do: "criterion"
  def to_wire(:custom), do: "custom"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("code"), do: {:ok, :code}
  def from_wire("judge"), do: {:ok, :judge}
  def from_wire("criterion"), do: {:ok, :criterion}
  def from_wire("custom"), do: {:ok, :custom}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScoreDirection do
  @moduledoc """
  Which way a scorer's value is better. A comparison reads a fall in `toxicity` as an improvement and a fall in `faithfulness` as a regression.
  """

  @type t :: :higher_is_better | :lower_is_better

  @values [
    :higher_is_better,
    :lower_is_better,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:higher_is_better), do: "higher_is_better"
  def to_wire(:lower_is_better), do: "lower_is_better"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("higher_is_better"), do: {:ok, :higher_is_better}
  def from_wire("lower_is_better"), do: {:ok, :lower_is_better}
  def from_wire(_), do: :error
end

defmodule Mcpd.FeedbackKind do
  @moduledoc """
  The shape of a human judgement.
  """

  @type t :: :thumbs | :rating | :correction | :tag | :comment | :annotation

  @values [
    :thumbs,
    :rating,
    :correction,
    :tag,
    :comment,
    :annotation,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:thumbs), do: "thumbs"
  def to_wire(:rating), do: "rating"
  def to_wire(:correction), do: "correction"
  def to_wire(:tag), do: "tag"
  def to_wire(:comment), do: "comment"
  def to_wire(:annotation), do: "annotation"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("thumbs"), do: {:ok, :thumbs}
  def from_wire("rating"), do: {:ok, :rating}
  def from_wire("correction"), do: {:ok, :correction}
  def from_wire("tag"), do: {:ok, :tag}
  def from_wire("comment"), do: {:ok, :comment}
  def from_wire("annotation"), do: {:ok, :annotation}
  def from_wire(_), do: :error
end

defmodule Mcpd.EntityKind do
  @moduledoc """
  The named thing a span belongs to. Bounded and low-cardinality, so it is safe as a metric label.
  """

  @type t :: :agent | :workflow | :tool | :model | :scorer | :processor | :pipeline | :service

  @values [
    :agent,
    :workflow,
    :tool,
    :model,
    :scorer,
    :processor,
    :pipeline,
    :service,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:agent), do: "agent"
  def to_wire(:workflow), do: "workflow"
  def to_wire(:tool), do: "tool"
  def to_wire(:model), do: "model"
  def to_wire(:scorer), do: "scorer"
  def to_wire(:processor), do: "processor"
  def to_wire(:pipeline), do: "pipeline"
  def to_wire(:service), do: "service"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("agent"), do: {:ok, :agent}
  def from_wire("workflow"), do: {:ok, :workflow}
  def from_wire("tool"), do: {:ok, :tool}
  def from_wire("model"), do: {:ok, :model}
  def from_wire("scorer"), do: {:ok, :scorer}
  def from_wire("processor"), do: {:ok, :processor}
  def from_wire("pipeline"), do: {:ok, :pipeline}
  def from_wire("service"), do: {:ok, :service}
  def from_wire(_), do: :error
end

defmodule Mcpd.ExperimentStatus do
  @moduledoc """
  Where an experiment run has got to.
  """

  @type t :: :pending | :running | :succeeded | :failed | :cancelled

  @values [
    :pending,
    :running,
    :succeeded,
    :failed,
    :cancelled,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:pending), do: "pending"
  def to_wire(:running), do: "running"
  def to_wire(:succeeded), do: "succeeded"
  def to_wire(:failed), do: "failed"
  def to_wire(:cancelled), do: "cancelled"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("pending"), do: {:ok, :pending}
  def from_wire("running"), do: {:ok, :running}
  def from_wire("succeeded"), do: {:ok, :succeeded}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire("cancelled"), do: {:ok, :cancelled}
  def from_wire(_), do: :error
end

defmodule Mcpd.AuditResult do
  @moduledoc """
  Whether authorisation let the request through.
  """

  @type t :: :allowed | :refused

  @values [
    :allowed,
    :refused,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:allowed), do: "allowed"
  def to_wire(:refused), do: "refused"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("allowed"), do: {:ok, :allowed}
  def from_wire("refused"), do: {:ok, :refused}
  def from_wire(_), do: :error
end

defmodule Mcpd.RunStatus do
  @moduledoc """
  Where a run is. Only `running` can move; the other four are terminal, and a terminal run holds no deadline, no wait and no live attempt.
  """

  @type t :: :running | :succeeded | :failed | :timed_out | :cancelled

  @values [
    :running,
    :succeeded,
    :failed,
    :timed_out,
    :cancelled,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:running), do: "running"
  def to_wire(:succeeded), do: "succeeded"
  def to_wire(:failed), do: "failed"
  def to_wire(:timed_out), do: "timed_out"
  def to_wire(:cancelled), do: "cancelled"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("running"), do: {:ok, :running}
  def from_wire("succeeded"), do: {:ok, :succeeded}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire("timed_out"), do: {:ok, :timed_out}
  def from_wire("cancelled"), do: {:ok, :cancelled}
  def from_wire(_), do: :error
end

defmodule Mcpd.AttemptStatus do
  @moduledoc """
  Where one attempt at one step is. Four states are live, four say how the step ended, and `suspended` is between the two. The daemon never shows a live attempt on an ended run.
  """

  @type t ::
          :pending |
          :leased |
          :started |
          :orphaned |
          :succeeded |
          :failed |
          :timed_out |
          :skipped |
          :suspended

  @values [
    :pending,
    :leased,
    :started,
    :orphaned,
    :succeeded,
    :failed,
    :timed_out,
    :skipped,
    :suspended,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:pending), do: "pending"
  def to_wire(:leased), do: "leased"
  def to_wire(:started), do: "started"
  def to_wire(:orphaned), do: "orphaned"
  def to_wire(:succeeded), do: "succeeded"
  def to_wire(:failed), do: "failed"
  def to_wire(:timed_out), do: "timed_out"
  def to_wire(:skipped), do: "skipped"
  def to_wire(:suspended), do: "suspended"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("pending"), do: {:ok, :pending}
  def from_wire("leased"), do: {:ok, :leased}
  def from_wire("started"), do: {:ok, :started}
  def from_wire("orphaned"), do: {:ok, :orphaned}
  def from_wire("succeeded"), do: {:ok, :succeeded}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire("timed_out"), do: {:ok, :timed_out}
  def from_wire("skipped"), do: {:ok, :skipped}
  def from_wire("suspended"), do: {:ok, :suspended}
  def from_wire(_), do: :error
end

defmodule Mcpd.StepKind do
  @moduledoc """
  What a step attempt is an attempt at. `task` and `agent` are claimable. A `wait` row is written by the event that resumes it or the deadline that ends it, so a wait's output and status read like any other step's.
  """

  @type t :: :task | :agent | :wait | :subworkflow

  @values [
    :task,
    :agent,
    :wait,
    :subworkflow,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:task), do: "task"
  def to_wire(:agent), do: "agent"
  def to_wire(:wait), do: "wait"
  def to_wire(:subworkflow), do: "subworkflow"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("task"), do: {:ok, :task}
  def from_wire("agent"), do: {:ok, :agent}
  def from_wire("wait"), do: {:ok, :wait}
  def from_wire("subworkflow"), do: {:ok, :subworkflow}
  def from_wire(_), do: :error
end

defmodule Mcpd.ConstructKind do
  @moduledoc """
  What a run's cursor names: the construct at its current position in the definition's `steps`. Every kind except `end` is a node kind a definition can declare.
  """

  @type t ::
          :task |
          :agent |
          :sleep |
          :sleep_until |
          :wait_event |
          :parallel |
          :foreach |
          :loop |
          :subworkflow |
          :end

  @values [
    :task,
    :agent,
    :sleep,
    :sleep_until,
    :wait_event,
    :parallel,
    :foreach,
    :loop,
    :subworkflow,
    :end,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:task), do: "task"
  def to_wire(:agent), do: "agent"
  def to_wire(:sleep), do: "sleep"
  def to_wire(:sleep_until), do: "sleep_until"
  def to_wire(:wait_event), do: "wait_event"
  def to_wire(:parallel), do: "parallel"
  def to_wire(:foreach), do: "foreach"
  def to_wire(:loop), do: "loop"
  def to_wire(:subworkflow), do: "subworkflow"
  def to_wire(:end), do: "end"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("task"), do: {:ok, :task}
  def from_wire("agent"), do: {:ok, :agent}
  def from_wire("sleep"), do: {:ok, :sleep}
  def from_wire("sleep_until"), do: {:ok, :sleep_until}
  def from_wire("wait_event"), do: {:ok, :wait_event}
  def from_wire("parallel"), do: {:ok, :parallel}
  def from_wire("foreach"), do: {:ok, :foreach}
  def from_wire("loop"), do: {:ok, :loop}
  def from_wire("subworkflow"), do: {:ok, :subworkflow}
  def from_wire("end"), do: {:ok, :end}
  def from_wire(_), do: :error
end

defmodule Mcpd.Effect do
  @moduledoc """
  What running a step body twice would cost, which is what the daemon branches on when a lease is lost. Default `at_least_once`.
  """

  @type t :: :at_least_once | :at_most_once

  @values [
    :at_least_once,
    :at_most_once,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:at_least_once), do: "at_least_once"
  def to_wire(:at_most_once), do: "at_most_once"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("at_least_once"), do: {:ok, :at_least_once}
  def from_wire("at_most_once"), do: {:ok, :at_most_once}
  def from_wire(_), do: :error
end

defmodule Mcpd.TimerKind do
  @moduledoc """
  Every deadline the daemon keeps. Each one is a row the tick fires, and each firing is a transaction that moves the run.
  """

  @type t ::
          :sleep |
          :lease_expiry |
          :reclaim |
          :run_timeout |
          :step_timeout |
          :wait_timeout |
          :retry

  @values [
    :sleep,
    :lease_expiry,
    :reclaim,
    :run_timeout,
    :step_timeout,
    :wait_timeout,
    :retry,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:sleep), do: "sleep"
  def to_wire(:lease_expiry), do: "lease_expiry"
  def to_wire(:reclaim), do: "reclaim"
  def to_wire(:run_timeout), do: "run_timeout"
  def to_wire(:step_timeout), do: "step_timeout"
  def to_wire(:wait_timeout), do: "wait_timeout"
  def to_wire(:retry), do: "retry"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("sleep"), do: {:ok, :sleep}
  def from_wire("lease_expiry"), do: {:ok, :lease_expiry}
  def from_wire("reclaim"), do: {:ok, :reclaim}
  def from_wire("run_timeout"), do: {:ok, :run_timeout}
  def from_wire("step_timeout"), do: {:ok, :step_timeout}
  def from_wire("wait_timeout"), do: {:ok, :wait_timeout}
  def from_wire("retry"), do: {:ok, :retry}
  def from_wire(_), do: :error
end

defmodule Mcpd.RunEventKind do
  @moduledoc """
  What a row in a run's event log records. Every row is written in the transaction that made the change it describes, so a reader that has seen sequence number n has seen every change below it.
  """

  @type t ::
          :run_started |
          :run_cursor |
          :step_leased |
          :step_started |
          :step_finished |
          :step_failed |
          :step_skipped |
          :run_waiting |
          :run_resumed |
          :run_ended

  @values [
    :run_started,
    :run_cursor,
    :step_leased,
    :step_started,
    :step_finished,
    :step_failed,
    :step_skipped,
    :run_waiting,
    :run_resumed,
    :run_ended,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:run_started), do: "run_started"
  def to_wire(:run_cursor), do: "run_cursor"
  def to_wire(:step_leased), do: "step_leased"
  def to_wire(:step_started), do: "step_started"
  def to_wire(:step_finished), do: "step_finished"
  def to_wire(:step_failed), do: "step_failed"
  def to_wire(:step_skipped), do: "step_skipped"
  def to_wire(:run_waiting), do: "run_waiting"
  def to_wire(:run_resumed), do: "run_resumed"
  def to_wire(:run_ended), do: "run_ended"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("run_started"), do: {:ok, :run_started}
  def from_wire("run_cursor"), do: {:ok, :run_cursor}
  def from_wire("step_leased"), do: {:ok, :step_leased}
  def from_wire("step_started"), do: {:ok, :step_started}
  def from_wire("step_finished"), do: {:ok, :step_finished}
  def from_wire("step_failed"), do: {:ok, :step_failed}
  def from_wire("step_skipped"), do: {:ok, :step_skipped}
  def from_wire("run_waiting"), do: {:ok, :run_waiting}
  def from_wire("run_resumed"), do: {:ok, :run_resumed}
  def from_wire("run_ended"), do: {:ok, :run_ended}
  def from_wire(_), do: :error
end

defmodule Mcpd.DefinitionKind do
  @moduledoc """
  What kind of thing a definition describes.
  """

  @type t :: :workflow

  @values [
    :workflow,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:workflow), do: "workflow"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("workflow"), do: {:ok, :workflow}
  def from_wire(_), do: :error
end

defmodule Mcpd.EventOutcome do
  @moduledoc """
  What the daemon did with a published event.
  """

  @type t :: :delivered | :parked | :duplicate

  @values [
    :delivered,
    :parked,
    :duplicate,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:delivered), do: "delivered"
  def to_wire(:parked), do: "parked"
  def to_wire(:duplicate), do: "duplicate"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("delivered"), do: {:ok, :delivered}
  def from_wire("parked"), do: {:ok, :parked}
  def from_wire("duplicate"), do: {:ok, :duplicate}
  def from_wire(_), do: :error
end

defmodule Mcpd.ConflictReason do
  @moduledoc """
  Why a worker call about a lease answered 409. Each reason tells the worker something different to do next.
  """

  @type t :: :fenced | :already_applied | :not_started | :run_terminal

  @values [
    :fenced,
    :already_applied,
    :not_started,
    :run_terminal,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:fenced), do: "fenced"
  def to_wire(:already_applied), do: "already_applied"
  def to_wire(:not_started), do: "not_started"
  def to_wire(:run_terminal), do: "run_terminal"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("fenced"), do: {:ok, :fenced}
  def from_wire("already_applied"), do: {:ok, :already_applied}
  def from_wire("not_started"), do: {:ok, :not_started}
  def from_wire("run_terminal"), do: {:ok, :run_terminal}
  def from_wire(_), do: :error
end

defmodule Mcpd.StepErrorClass do
  @moduledoc """
  How a step failed, which decides whether the daemon retries it.
  """

  @type t :: :retryable | :fatal | :invalid_input | :unservable | :cancelled

  @values [
    :retryable,
    :fatal,
    :invalid_input,
    :unservable,
    :cancelled,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:retryable), do: "retryable"
  def to_wire(:fatal), do: "fatal"
  def to_wire(:invalid_input), do: "invalid_input"
  def to_wire(:unservable), do: "unservable"
  def to_wire(:cancelled), do: "cancelled"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("retryable"), do: {:ok, :retryable}
  def from_wire("fatal"), do: {:ok, :fatal}
  def from_wire("invalid_input"), do: {:ok, :invalid_input}
  def from_wire("unservable"), do: {:ok, :unservable}
  def from_wire("cancelled"), do: {:ok, :cancelled}
  def from_wire(_), do: :error
end

defmodule Mcpd.OnError do
  @moduledoc """
  What happens to a run when a node fails after its retries. Default `fail_run`.
  """

  @type t :: :fail_run | :continue

  @values [
    :fail_run,
    :continue,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:fail_run), do: "fail_run"
  def to_wire(:continue), do: "continue"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("fail_run"), do: {:ok, :fail_run}
  def from_wire("continue"), do: {:ok, :continue}
  def from_wire(_), do: :error
end

defmodule Mcpd.Backoff do
  @moduledoc """
  How the delay between retries grows.
  """

  @type t :: :fixed | :exponential

  @values [
    :fixed,
    :exponential,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:fixed), do: "fixed"
  def to_wire(:exponential), do: "exponential"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("fixed"), do: {:ok, :fixed}
  def from_wire("exponential"), do: {:ok, :exponential}
  def from_wire(_), do: :error
end

defmodule Mcpd.WaitTimeout do
  @moduledoc """
  What a wait does when its deadline passes with no event. Default `fail`.
  """

  @type t :: :fail | :continue

  @values [
    :fail,
    :continue,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:fail), do: "fail"
  def to_wire(:continue), do: "continue"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("fail"), do: {:ok, :fail}
  def from_wire("continue"), do: {:ok, :continue}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScheduleOverlap do
  @moduledoc """
  What a schedule does when a fire comes due while a run it started is still running. Default `skip`.
  """

  @type t :: :skip | :cancel_previous | :allow

  @values [
    :skip,
    :cancel_previous,
    :allow,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:skip), do: "skip"
  def to_wire(:cancel_previous), do: "cancel_previous"
  def to_wire(:allow), do: "allow"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("skip"), do: {:ok, :skip}
  def from_wire("cancel_previous"), do: {:ok, :cancel_previous}
  def from_wire("allow"), do: {:ok, :allow}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScheduleMissed do
  @moduledoc """
  What the fires that passed while no daemon was running come to. A fire handled more than 60 seconds after its time was missed. Default `run_once`.
  """

  @type t :: :run_once | :skip

  @values [
    :run_once,
    :skip,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:run_once), do: "run_once"
  def to_wire(:skip), do: "skip"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("run_once"), do: {:ok, :run_once}
  def from_wire("skip"), do: {:ok, :skip}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScheduleState do
  @moduledoc """
  Where a schedule is.
  """

  @type t :: :active | :paused | :finished

  @values [
    :active,
    :paused,
    :finished,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:active), do: "active"
  def to_wire(:paused), do: "paused"
  def to_wire(:finished), do: "finished"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("active"), do: {:ok, :active}
  def from_wire("paused"), do: {:ok, :paused}
  def from_wire("finished"), do: {:ok, :finished}
  def from_wire(_), do: :error
end

defmodule Mcpd.FireTrigger do
  @moduledoc """
  What asked for a fire.
  """

  @type t :: :schedule | :manual

  @values [
    :schedule,
    :manual,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:schedule), do: "schedule"
  def to_wire(:manual), do: "manual"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("schedule"), do: {:ok, :schedule}
  def from_wire("manual"), do: {:ok, :manual}
  def from_wire(_), do: :error
end

defmodule Mcpd.FireOutcome do
  @moduledoc """
  What became of a fire.
  """

  @type t :: :started | :skipped | :missed | :failed

  @values [
    :started,
    :skipped,
    :missed,
    :failed,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:started), do: "started"
  def to_wire(:skipped), do: "skipped"
  def to_wire(:missed), do: "missed"
  def to_wire(:failed), do: "failed"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("started"), do: {:ok, :started}
  def from_wire("skipped"), do: {:ok, :skipped}
  def from_wire("missed"), do: {:ok, :missed}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire(_), do: :error
end

defmodule Mcpd.ValueKind do
  @moduledoc """
  The JSON type of a value. Used where mcpd reports the shape of something it holds without returning the thing itself.
  """

  @type t :: :null | :boolean | :number | :string | :array | :object

  @values [
    :null,
    :boolean,
    :number,
    :string,
    :array,
    :object,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:null), do: "null"
  def to_wire(:boolean), do: "boolean"
  def to_wire(:number), do: "number"
  def to_wire(:string), do: "string"
  def to_wire(:array), do: "array"
  def to_wire(:object), do: "object"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("null"), do: {:ok, :null}
  def from_wire("boolean"), do: {:ok, :boolean}
  def from_wire("number"), do: {:ok, :number}
  def from_wire("string"), do: {:ok, :string}
  def from_wire("array"), do: {:ok, :array}
  def from_wire("object"), do: {:ok, :object}
  def from_wire(_), do: :error
end

defmodule Mcpd.MonitorWatch do
  @moduledoc """
  What a monitor measures over its window.
  """

  @type t ::
          :error_rate |
          :latency_p95 |
          :cost |
          :trace_count |
          :score_mean |
          :step_count_divergence |
          :run_repetition |
          :metric |
          :measure

  @values [
    :error_rate,
    :latency_p95,
    :cost,
    :trace_count,
    :score_mean,
    :step_count_divergence,
    :run_repetition,
    :metric,
    :measure,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:error_rate), do: "error_rate"
  def to_wire(:latency_p95), do: "latency_p95"
  def to_wire(:cost), do: "cost"
  def to_wire(:trace_count), do: "trace_count"
  def to_wire(:score_mean), do: "score_mean"
  def to_wire(:step_count_divergence), do: "step_count_divergence"
  def to_wire(:run_repetition), do: "run_repetition"
  def to_wire(:metric), do: "metric"
  def to_wire(:measure), do: "measure"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("error_rate"), do: {:ok, :error_rate}
  def from_wire("latency_p95"), do: {:ok, :latency_p95}
  def from_wire("cost"), do: {:ok, :cost}
  def from_wire("trace_count"), do: {:ok, :trace_count}
  def from_wire("score_mean"), do: {:ok, :score_mean}
  def from_wire("step_count_divergence"), do: {:ok, :step_count_divergence}
  def from_wire("run_repetition"), do: {:ok, :run_repetition}
  def from_wire("metric"), do: {:ok, :metric}
  def from_wire("measure"), do: {:ok, :measure}
  def from_wire(_), do: :error
end

defmodule Mcpd.MonitorCompare do
  @moduledoc """
  Which way a monitor's threshold is breached.
  """

  @type t :: :above | :below

  @values [
    :above,
    :below,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:above), do: "above"
  def to_wire(:below), do: "below"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("above"), do: {:ok, :above}
  def from_wire("below"), do: {:ok, :below}
  def from_wire(_), do: :error
end

defmodule Mcpd.MonitorCondition do
  @moduledoc """
  Where a monitor or an objective stands. A tripped condition latches: it stays tripped until the number recovers, and too little data never clears it, because silence is not recovery.
  """

  @type t :: :nominal | :tripped | :acknowledged | :insufficient

  @values [
    :nominal,
    :tripped,
    :acknowledged,
    :insufficient,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:nominal), do: "nominal"
  def to_wire(:tripped), do: "tripped"
  def to_wire(:acknowledged), do: "acknowledged"
  def to_wire(:insufficient), do: "insufficient"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("nominal"), do: {:ok, :nominal}
  def from_wire("tripped"), do: {:ok, :tripped}
  def from_wire("acknowledged"), do: {:ok, :acknowledged}
  def from_wire("insufficient"), do: {:ok, :insufficient}
  def from_wire(_), do: :error
end

defmodule Mcpd.MonitorGroupBy do
  @moduledoc """
  What a grouped monitor splits on. Each value is judged by itself and has its own alert.
  """

  @type t :: :agent | :tool | :model

  @values [
    :agent,
    :tool,
    :model,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:agent), do: "agent"
  def to_wire(:tool), do: "tool"
  def to_wire(:model), do: "model"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("agent"), do: {:ok, :agent}
  def from_wire("tool"), do: {:ok, :tool}
  def from_wire("model"), do: {:ok, :model}
  def from_wire(_), do: :error
end

defmodule Mcpd.AlertSource do
  @moduledoc """
  Where a monitor or an objective is defined.
  """

  @type t :: :config | :stored

  @values [
    :config,
    :stored,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:config), do: "config"
  def to_wire(:stored), do: "stored"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("config"), do: {:ok, :config}
  def from_wire("stored"), do: {:ok, :stored}
  def from_wire(_), do: :error
end

defmodule Mcpd.DestinationChannel do
  @moduledoc """
  How a destination is reached.
  """

  @type t :: :webhook | :slack | :pagerduty | :email

  @values [
    :webhook,
    :slack,
    :pagerduty,
    :email,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:webhook), do: "webhook"
  def to_wire(:slack), do: "slack"
  def to_wire(:pagerduty), do: "pagerduty"
  def to_wire(:email), do: "email"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("webhook"), do: {:ok, :webhook}
  def from_wire("slack"), do: {:ok, :slack}
  def from_wire("pagerduty"), do: {:ok, :pagerduty}
  def from_wire("email"), do: {:ok, :email}
  def from_wire(_), do: :error
end

defmodule Mcpd.DeliveryState do
  @moduledoc """
  Where a notification stands.
  """

  @type t :: :pending | :delivered | :dead

  @values [
    :pending,
    :delivered,
    :dead,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:pending), do: "pending"
  def to_wire(:delivered), do: "delivered"
  def to_wire(:dead), do: "dead"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("pending"), do: {:ok, :pending}
  def from_wire("delivered"), do: {:ok, :delivered}
  def from_wire("dead"), do: {:ok, :dead}
  def from_wire(_), do: :error
end

defmodule Mcpd.TextSearch do
  @moduledoc """
  What the `q` parameter matches on this deployment's storage backend. Reported by `GET /v1/api/capabilities` so a search box can say what it searches instead of leaving a reader to infer it from a result set.
  """

  @type t :: :none | :substring | :words

  @values [
    :none,
    :substring,
    :words,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:none), do: "none"
  def to_wire(:substring), do: "substring"
  def to_wire(:words), do: "words"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("none"), do: {:ok, :none}
  def from_wire("substring"), do: {:ok, :substring}
  def from_wire("words"), do: {:ok, :words}
  def from_wire(_), do: :error
end

defmodule Mcpd.Partitioning do
  @moduledoc """
  How the storage backend cuts each signal table on its anchor time. It decides whether expiring a day of data is a metadata operation on one part or a row-by-row delete.
  """

  @type t :: :none | :day | :month

  @values [
    :none,
    :day,
    :month,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:none), do: "none"
  def to_wire(:day), do: "day"
  def to_wire(:month), do: "month"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("none"), do: {:ok, :none}
  def from_wire("day"), do: {:ok, :day}
  def from_wire("month"), do: {:ok, :month}
  def from_wire(_), do: :error
end

defmodule Mcpd.Facet do
  @moduledoc """
  A dimension a filter box can offer values for. The set is closed on purpose: each one is a column or a parsed field the daemon keeps a distinct-value list for as signals arrive, so answering is a read of a small table rather than a scan of every span in the retention window.
  """

  @type t ::
          :entity_kind |
          :entity_name |
          :service_name |
          :environment |
          :tag |
          :metric_name |
          :metric_label_key |
          :metric_label_value

  @values [
    :entity_kind,
    :entity_name,
    :service_name,
    :environment,
    :tag,
    :metric_name,
    :metric_label_key,
    :metric_label_value,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:entity_kind), do: "entity_kind"
  def to_wire(:entity_name), do: "entity_name"
  def to_wire(:service_name), do: "service_name"
  def to_wire(:environment), do: "environment"
  def to_wire(:tag), do: "tag"
  def to_wire(:metric_name), do: "metric_name"
  def to_wire(:metric_label_key), do: "metric_label_key"
  def to_wire(:metric_label_value), do: "metric_label_value"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("entity_kind"), do: {:ok, :entity_kind}
  def from_wire("entity_name"), do: {:ok, :entity_name}
  def from_wire("service_name"), do: {:ok, :service_name}
  def from_wire("environment"), do: {:ok, :environment}
  def from_wire("tag"), do: {:ok, :tag}
  def from_wire("metric_name"), do: {:ok, :metric_name}
  def from_wire("metric_label_key"), do: {:ok, :metric_label_key}
  def from_wire("metric_label_value"), do: {:ok, :metric_label_value}
  def from_wire(_), do: :error
end

defmodule Mcpd.DeltaSignal do
  @moduledoc """
  A signal that can be polled for what has arrived. Only the three that carry a server-set arrival time: a score and a piece of feedback are stamped with the caller's own timestamp, so a watermark over them would either skip a late row or repeat every row for ever.
  """

  @type t :: :traces | :spans | :logs

  @values [
    :traces,
    :spans,
    :logs,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:traces), do: "traces"
  def to_wire(:spans), do: "spans"
  def to_wire(:logs), do: "logs"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("traces"), do: {:ok, :traces}
  def from_wire("spans"), do: {:ok, :spans}
  def from_wire("logs"), do: {:ok, :logs}
  def from_wire(_), do: :error
end

defmodule Mcpd.AspectReadiness do
  @moduledoc """
  How far the daemon has got with one aspect for one entity. It is computed from the rows that are stored and never recorded, so it cannot go stale, and it is per entity and per aspect rather than global: one agent can have goal themes to read while its behaviour notes are still collecting.
  """

  @type t :: :collecting | :processing | :ready

  @values [
    :collecting,
    :processing,
    :ready,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:collecting), do: "collecting"
  def to_wire(:processing), do: "processing"
  def to_wire(:ready), do: "ready"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("collecting"), do: {:ok, :collecting}
  def from_wire("processing"), do: {:ok, :processing}
  def from_wire("ready"), do: {:ok, :ready}
  def from_wire(_), do: :error
end

defmodule Mcpd.ThemeState do
  @moduledoc """
  What happened to a theme between the previous snapshot and this one. The daemon matches themes across consecutive snapshots by their wording, so a theme keeps its id while its wording holds, and this records what that match found. It is computed from the two clusterings alone and never from a trace attribute.
  """

  @type t :: :birth | :continue | :split | :merge | :resurrection | :death

  @values [
    :birth,
    :continue,
    :split,
    :merge,
    :resurrection,
    :death,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:birth), do: "birth"
  def to_wire(:continue), do: "continue"
  def to_wire(:split), do: "split"
  def to_wire(:merge), do: "merge"
  def to_wire(:resurrection), do: "resurrection"
  def to_wire(:death), do: "death"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("birth"), do: {:ok, :birth}
  def from_wire("continue"), do: {:ok, :continue}
  def from_wire("split"), do: {:ok, :split}
  def from_wire("merge"), do: {:ok, :merge}
  def from_wire("resurrection"), do: {:ok, :resurrection}
  def from_wire("death"), do: {:ok, :death}
  def from_wire(_), do: :error
end

defmodule Mcpd.ThemeNodeKind do
  @moduledoc """
  What one node of a theme flow stands for. A stage holds its themes, at most one noise node and at most one overflow node, and the three together account for every trace in the stage, which is what lets the shares add up to one.
  """

  @type t :: :theme | :noise | :other

  @values [
    :theme,
    :noise,
    :other,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:theme), do: "theme"
  def to_wire(:noise), do: "noise"
  def to_wire(:other), do: "other"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("theme"), do: {:ok, :theme}
  def from_wire("noise"), do: {:ok, :noise}
  def from_wire("other"), do: {:ok, :other}
  def from_wire(_), do: :error
end

defmodule Mcpd.SnapshotLandmarkReason do
  @moduledoc """
  Why one snapshot is in a landmark selection. A timeline draws a couple of dozen points over a range that may hold thousands of passes, so the daemon chooses them and says why, rather than handing back the newest few and leaving the reader to assume that is the whole story.
  """

  @type t :: :range_start | :range_end | :time_sample

  @values [
    :range_start,
    :range_end,
    :time_sample,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:range_start), do: "range_start"
  def to_wire(:range_end), do: "range_end"
  def to_wire(:time_sample), do: "time_sample"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("range_start"), do: {:ok, :range_start}
  def from_wire("range_end"), do: {:ok, :range_end}
  def from_wire("time_sample"), do: {:ok, :time_sample}
  def from_wire(_), do: :error
end

defmodule Mcpd.KeyScope do
  @moduledoc """
  What an account API key may do. The same six scopes the daemon's configured keys carry, under the same names as the `auth` value of each endpoint.
  """

  @type t :: :ingest | :read | :write | :admin | :execute | :worker

  @values [
    :ingest,
    :read,
    :write,
    :admin,
    :execute,
    :worker,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:ingest), do: "ingest"
  def to_wire(:read), do: "read"
  def to_wire(:write), do: "write"
  def to_wire(:admin), do: "admin"
  def to_wire(:execute), do: "execute"
  def to_wire(:worker), do: "worker"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("ingest"), do: {:ok, :ingest}
  def from_wire("read"), do: {:ok, :read}
  def from_wire("write"), do: {:ok, :write}
  def from_wire("admin"), do: {:ok, :admin}
  def from_wire("execute"), do: {:ok, :execute}
  def from_wire("worker"), do: {:ok, :worker}
  def from_wire(_), do: :error
end

defmodule Mcpd.OrgRole do
  @moduledoc """
  What a member may do in an organisation. Each role maps onto the six key scopes on every project the organisation owns, unless a project role says otherwise.
  """

  @type t :: :owner | :admin | :member | :viewer

  @values [
    :owner,
    :admin,
    :member,
    :viewer,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:owner), do: "owner"
  def to_wire(:admin), do: "admin"
  def to_wire(:member), do: "member"
  def to_wire(:viewer), do: "viewer"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("owner"), do: {:ok, :owner}
  def from_wire("admin"), do: {:ok, :admin}
  def from_wire("member"), do: {:ok, :member}
  def from_wire("viewer"), do: {:ok, :viewer}
  def from_wire(_), do: :error
end

defmodule Mcpd.ProjectRole do
  @moduledoc """
  A role on one project that replaces a member's organisation role there. Owners and admins keep their reach on every project whatever a project role says.
  """

  @type t :: :none | :viewer | :member | :admin

  @values [
    :none,
    :viewer,
    :member,
    :admin,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:none), do: "none"
  def to_wire(:viewer), do: "viewer"
  def to_wire(:member), do: "member"
  def to_wire(:admin), do: "admin"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("none"), do: {:ok, :none}
  def from_wire("viewer"), do: {:ok, :viewer}
  def from_wire("member"), do: {:ok, :member}
  def from_wire("admin"), do: {:ok, :admin}
  def from_wire(_), do: :error
end

defmodule Mcpd.SsoProvider do
  @moduledoc """
  How an organisation's members log in with single sign-on.
  """

  @type t :: :oidc | :github

  @values [
    :oidc,
    :github,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:oidc), do: "oidc"
  def to_wire(:github), do: "github"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("oidc"), do: {:ok, :oidc}
  def from_wire("github"), do: {:ok, :github}
  def from_wire(_), do: :error
end

defmodule Mcpd.PromptKind do
  @moduledoc """
  The shape of a prompt's body.
  """

  @type t :: :text | :chat

  @values [
    :text,
    :chat,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:text), do: "text"
  def to_wire(:chat), do: "chat"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("text"), do: {:ok, :text}
  def from_wire("chat"), do: {:ok, :chat}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScorerDefinitionKind do
  @moduledoc """
  How a stored scorer definition reaches its answer.
  """

  @type t :: :judge | :code | :rubric

  @values [
    :judge,
    :code,
    :rubric,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:judge), do: "judge"
  def to_wire(:code), do: "code"
  def to_wire(:rubric), do: "rubric"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("judge"), do: {:ok, :judge}
  def from_wire("code"), do: {:ok, :code}
  def from_wire("rubric"), do: {:ok, :rubric}
  def from_wire(_), do: :error
end

defmodule Mcpd.ReviewStatus do
  @moduledoc """
  Where an item in the review queue has got to.
  """

  @type t :: :pending | :reviewed | :dismissed

  @values [
    :pending,
    :reviewed,
    :dismissed,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:pending), do: "pending"
  def to_wire(:reviewed), do: "reviewed"
  def to_wire(:dismissed), do: "dismissed"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("pending"), do: {:ok, :pending}
  def from_wire("reviewed"), do: {:ok, :reviewed}
  def from_wire("dismissed"), do: {:ok, :dismissed}
  def from_wire(_), do: :error
end

defmodule Mcpd.PlanId do
  @moduledoc """
  A plan of hosted mcpd. A daemon you run yourself has no plans and no limits from one.
  """

  @type t :: :free | :pro | :scale | :enterprise

  @values [
    :free,
    :pro,
    :scale,
    :enterprise,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:free), do: "free"
  def to_wire(:pro), do: "pro"
  def to_wire(:scale), do: "scale"
  def to_wire(:enterprise), do: "enterprise"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("free"), do: {:ok, :free}
  def from_wire("pro"), do: {:ok, :pro}
  def from_wire("scale"), do: {:ok, :scale}
  def from_wire("enterprise"), do: {:ok, :enterprise}
  def from_wire(_), do: :error
end

defmodule Mcpd.DatasetItemChangeKind do
  @moduledoc """
  What happened to a dataset case.
  """

  @type t :: :created | :updated | :deleted

  @values [
    :created,
    :updated,
    :deleted,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:created), do: "created"
  def to_wire(:updated), do: "updated"
  def to_wire(:deleted), do: "deleted"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("created"), do: {:ok, :created}
  def from_wire("updated"), do: {:ok, :updated}
  def from_wire("deleted"), do: {:ok, :deleted}
  def from_wire(_), do: :error
end

defmodule Mcpd.ImportFormat do
  @moduledoc """
  How an imported file is written.
  """

  @type t :: :csv | :jsonl

  @values [
    :csv,
    :jsonl,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:csv), do: "csv"
  def to_wire(:jsonl), do: "jsonl"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("csv"), do: {:ok, :csv}
  def from_wire("jsonl"), do: {:ok, :jsonl}
  def from_wire(_), do: :error
end

defmodule Mcpd.VerdictStatus do
  @moduledoc """
  What an experiment's pass marks say.
  """

  @type t :: :passed | :failed | :scored

  @values [
    :passed,
    :failed,
    :scored,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:passed), do: "passed"
  def to_wire(:failed), do: "failed"
  def to_wire(:scored), do: "scored"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("passed"), do: {:ok, :passed}
  def from_wire("failed"), do: {:ok, :failed}
  def from_wire("scored"), do: {:ok, :scored}
  def from_wire(_), do: :error
end

defmodule Mcpd.PassMarkKind do
  @moduledoc """
  Which kind of pass mark a result is for.
  """

  @type t :: :gate | :threshold

  @values [
    :gate,
    :threshold,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:gate), do: "gate"
  def to_wire(:threshold), do: "threshold"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("gate"), do: {:ok, :gate}
  def from_wire("threshold"), do: {:ok, :threshold}
  def from_wire(_), do: :error
end

defmodule Mcpd.ScorerScope do
  @moduledoc """
  What a scorer reads.
  """

  @type t :: :run | :thread

  @values [
    :run,
    :thread,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:run), do: "run"
  def to_wire(:thread), do: "thread"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("run"), do: {:ok, :run}
  def from_wire("thread"), do: {:ok, :thread}
  def from_wire(_), do: :error
end

defmodule Mcpd.ModelSettingsSource do
  @moduledoc """
  Where the model a project uses comes from.
  """

  @type t :: :project | :daemon | :none

  @values [
    :project,
    :daemon,
    :none,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:project), do: "project"
  def to_wire(:daemon), do: "daemon"
  def to_wire(:none), do: "none"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("project"), do: {:ok, :project}
  def from_wire("daemon"), do: {:ok, :daemon}
  def from_wire("none"), do: {:ok, :none}
  def from_wire(_), do: :error
end

defmodule Mcpd.AnnotationFieldKind do
  @moduledoc """
  What a reviewer fills an annotation field with.
  """

  @type t :: :text | :number | :boolean | :choice

  @values [
    :text,
    :number,
    :boolean,
    :choice,
  ]

  @doc "Every value, in declaration order."
  @spec values() :: [t()]
  def values, do: @values

  @doc "The wire representation of a value."
  @spec to_wire(t()) :: String.t()
  def to_wire(:text), do: "text"
  def to_wire(:number), do: "number"
  def to_wire(:boolean), do: "boolean"
  def to_wire(:choice), do: "choice"

  @doc """
  Parse a wire value.

  Returns `:error` on an unknown value rather than raising: a newer daemon
  may send a value this build has never heard of, and an SDK that crashes on
  one it does not recognise breaks the agent it is meant to be observing.
  """
  @spec from_wire(String.t()) :: {:ok, t()} | :error
  def from_wire("text"), do: {:ok, :text}
  def from_wire("number"), do: {:ok, :number}
  def from_wire("boolean"), do: {:ok, :boolean}
  def from_wire("choice"), do: {:ok, :choice}
  def from_wire(_), do: :error
end

defmodule Mcpd.InputTokenDetails do
  @moduledoc """
  Input tokens broken down by how the provider billed them. Every field is optional; absent means the provider did not report it, which is different from zero.
  """

  @type t :: %__MODULE__{
          text: non_neg_integer() | nil,
          cache_read: non_neg_integer() | nil,
          cache_write: non_neg_integer() | nil,
          cache_write_5m: non_neg_integer() | nil,
          cache_write_1h: non_neg_integer() | nil,
          audio: non_neg_integer() | nil,
          image: non_neg_integer() | nil
        }

  defstruct [
    text: nil,
    cache_read: nil,
    cache_write: nil,
    cache_write_5m: nil,
    cache_write_1h: nil,
    audio: nil,
    image: nil,
  ]
end

defmodule Mcpd.OutputTokenDetails do
  @moduledoc """
  Output tokens broken down by kind.
  """

  @type t :: %__MODULE__{
          text: non_neg_integer() | nil,
          reasoning: non_neg_integer() | nil,
          audio: non_neg_integer() | nil,
          image: non_neg_integer() | nil
        }

  defstruct [
    text: nil,
    reasoning: nil,
    audio: nil,
    image: nil,
  ]
end

defmodule Mcpd.TokenUsage do
  @moduledoc """
  Token counts for one model call. Totals are authoritative; the detail breakdowns explain them and are what cost is actually computed from.
  """

  @type t :: %__MODULE__{
          input_tokens: non_neg_integer() | nil,
          output_tokens: non_neg_integer() | nil,
          total_tokens: non_neg_integer() | nil,
          input_details: Mcpd.InputTokenDetails.t() | nil,
          output_details: Mcpd.OutputTokenDetails.t() | nil
        }

  defstruct [
    input_tokens: nil,
    output_tokens: nil,
    total_tokens: nil,
    input_details: nil,
    output_details: nil,
  ]
end

defmodule Mcpd.Cost do
  @moduledoc """
  What a span cost, in a single currency. mcpd computes this from a price book at ingest and stores the result, so a later price change never silently rewrites history.
  """

  @type t :: %__MODULE__{
          currency: String.t(),
          is_estimated: boolean(),
          input_cost: float() | nil,
          output_cost: float() | nil,
          total_cost: float() | nil,
          price_book: String.t() | nil
        }

  defstruct [
    currency: "USD",
    is_estimated: true,
    input_cost: nil,
    output_cost: nil,
    total_cost: nil,
    price_book: nil,
  ]
end

defmodule Mcpd.ModelParameters do
  @moduledoc """
  The sampling settings a caller chose for one model call. Recorded because a run nobody can reproduce is a run nobody can debug, and the seed and the sampling settings are what a replay has to match. Every field is what the caller asked for, never what the provider did with it. None of them carries prompt or completion text, so a producer running with payload capture off still records all of them.
  """

  @type t :: %__MODULE__{
          has_response_format: boolean(),
          temperature: float() | nil,
          top_p: float() | nil,
          top_k: non_neg_integer() | nil,
          max_tokens: non_neg_integer() | nil,
          seed: integer() | nil,
          stop_sequences: [String.t()] | nil
        }

  defstruct [
    has_response_format: false,
    temperature: nil,
    top_p: nil,
    top_k: nil,
    max_tokens: nil,
    seed: nil,
    stop_sequences: nil,
  ]
end

defmodule Mcpd.SpanError do
  @moduledoc """
  Why a span failed.
  """

  @type t :: %__MODULE__{
          message: String.t(),
          kind: String.t() | nil,
          stack: String.t() | nil,
          domain: String.t() | nil,
          retryable: boolean() | nil,
          details: term() | nil
        }

  @enforce_keys [:message]
  defstruct [
    message: nil,
    kind: nil,
    stack: nil,
    domain: nil,
    retryable: nil,
    details: nil,
  ]
end

defmodule Mcpd.Correlation do
  @moduledoc """
  The descriptive context a signal belongs to. Every field here is queryable and most are safe as metric labels; the high-cardinality ones (`user_id`, `session_id`, `request_id`) are queryable but blocked from metric labels by the cardinality filter.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          environment: String.t() | nil,
          service_name: String.t() | nil,
          service_version: String.t() | nil,
          session_id: String.t() | nil,
          thread_id: String.t() | nil,
          user_id: String.t() | nil,
          resource_id: String.t() | nil,
          run_id: String.t() | nil,
          request_id: String.t() | nil,
          experiment_id: String.t() | nil,
          release: String.t() | nil
        }

  @enforce_keys [:project]
  defstruct [
    project: nil,
    environment: nil,
    service_name: nil,
    service_version: nil,
    session_id: nil,
    thread_id: nil,
    user_id: nil,
    resource_id: nil,
    run_id: nil,
    request_id: nil,
    experiment_id: nil,
    release: nil,
  ]
end

defmodule Mcpd.SpanLink do
  @moduledoc """
  A reference from this span to another, in this trace or a different one. Links express causality that parentage cannot: a batch job caused by twenty requests has twenty links and one parent.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          span_id: String.t() | nil,
          kind: String.t() | nil,
          attributes: term() | nil
        }

  @enforce_keys [:trace_id]
  defstruct [
    trace_id: nil,
    span_id: nil,
    kind: nil,
    attributes: nil,
  ]
end

defmodule Mcpd.Page do
  @moduledoc """
  Cursor pagination. Cursors are opaque and stable; never construct one by hand.
  """

  @type t :: %__MODULE__{
          has_more: boolean(),
          next_cursor: String.t() | nil,
          total: non_neg_integer() | nil
        }

  @enforce_keys [:has_more]
  defstruct [
    has_more: nil,
    next_cursor: nil,
    total: nil,
  ]
end

defmodule Mcpd.IngestBatch do
  @moduledoc """
  One batch of signals sent to the native ingest endpoint. Any combination of the six signals may appear in a single batch; mcpd sorts them out. Supplying `ingest_key` makes the whole batch idempotent, so a client that retries after a timeout never double-counts.
  """

  @type t :: %__MODULE__{
          spans: [Mcpd.Span.t()] | nil,
          logs: [Mcpd.LogRecord.t()] | nil,
          metrics: [Mcpd.MetricPoint.t()] | nil,
          scores: [Mcpd.Score.t()] | nil,
          feedback: [Mcpd.Feedback.t()] | nil,
          aspect_notes: [Mcpd.AspectNote.t()] | nil,
          ingest_key: String.t() | nil
        }

  defstruct [
    spans: nil,
    logs: nil,
    metrics: nil,
    scores: nil,
    feedback: nil,
    aspect_notes: nil,
    ingest_key: nil,
  ]
end

defmodule Mcpd.IngestError do
  @moduledoc """
  Why one signal in a batch was refused.
  """

  @type t :: %__MODULE__{
          signal: Mcpd.SignalType.t(),
          index: non_neg_integer(),
          message: String.t()
        }

  @enforce_keys [:signal, :index, :message]
  defstruct [
    signal: nil,
    index: nil,
    message: nil,
  ]
end

defmodule Mcpd.IngestResult do
  @moduledoc """
  What mcpd did with a batch. Counts are per signal, and `rejected` is never silently zero: a signal mcpd could not store is always reported with a reason.
  """

  @type t :: %__MODULE__{
          accepted: non_neg_integer(),
          rejected: non_neg_integer(),
          duplicate: non_neg_integer(),
          errors: [Mcpd.IngestError.t()] | nil
        }

  @enforce_keys [:accepted, :rejected, :duplicate]
  defstruct [
    accepted: nil,
    rejected: nil,
    duplicate: nil,
    errors: nil,
  ]
end

defmodule Mcpd.TraceListResponse do
  @moduledoc """
  A page of traces.
  """

  @type t :: %__MODULE__{
          traces: [Mcpd.Trace.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:traces, :page]
  defstruct [
    traces: [],
    page: nil,
  ]
end

defmodule Mcpd.TraceSearch do
  @moduledoc """
  A list of runs, by a filter that combines conditions freely.
  """

  @type t :: %__MODULE__{
          project: String.t() | nil,
          filter: term() | nil,
          from: String.t() | nil,
          to: String.t() | nil,
          preview: boolean() | nil,
          sort: String.t() | nil,
          order: String.t() | nil,
          limit: non_neg_integer() | nil,
          cursor: String.t() | nil
        }

  defstruct [
    project: nil,
    filter: nil,
    from: nil,
    to: nil,
    preview: nil,
    sort: nil,
    order: nil,
    limit: nil,
    cursor: nil,
  ]
end

defmodule Mcpd.SpanSearch do
  @moduledoc """
  A list of steps, by a filter that combines conditions freely.
  """

  @type t :: %__MODULE__{
          project: String.t() | nil,
          filter: term() | nil,
          from: String.t() | nil,
          to: String.t() | nil,
          sort: String.t() | nil,
          order: String.t() | nil,
          limit: non_neg_integer() | nil,
          cursor: String.t() | nil
        }

  defstruct [
    project: nil,
    filter: nil,
    from: nil,
    to: nil,
    sort: nil,
    order: nil,
    limit: nil,
    cursor: nil,
  ]
end

defmodule Mcpd.ThreadSummary do
  @moduledoc """
  One conversation thread: the runs that carry its `thread_id`, added up. Totals are of the runs the request asked about.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          thread_id: String.t(),
          run_count: non_neg_integer(),
          error_count: non_neg_integer(),
          blocked_count: non_neg_integer(),
          started_at: DateTime.t(),
          last_active_at: DateTime.t(),
          input_tokens: non_neg_integer(),
          output_tokens: non_neg_integer(),
          user_count: non_neg_integer(),
          total_cost: float() | nil,
          user_id: String.t() | nil,
          resource_id: String.t() | nil,
          last_trace_id: String.t() | nil,
          last_name: String.t() | nil,
          last_outcome: Mcpd.SpanOutcome.t() | nil,
          last_input_preview: String.t() | nil
        }

  @enforce_keys [:project, :thread_id, :run_count, :error_count, :blocked_count, :started_at, :last_active_at, :input_tokens, :output_tokens, :user_count]
  defstruct [
    project: nil,
    thread_id: nil,
    run_count: nil,
    error_count: nil,
    blocked_count: nil,
    started_at: nil,
    last_active_at: nil,
    input_tokens: nil,
    output_tokens: nil,
    user_count: nil,
    total_cost: nil,
    user_id: nil,
    resource_id: nil,
    last_trace_id: nil,
    last_name: nil,
    last_outcome: nil,
    last_input_preview: nil,
  ]
end

defmodule Mcpd.ThreadListResponse do
  @moduledoc """
  A page of threads.
  """

  @type t :: %__MODULE__{
          threads: [Mcpd.ThreadSummary.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:threads, :page]
  defstruct [
    threads: [],
    page: nil,
  ]
end

defmodule Mcpd.TraceDetail do
  @moduledoc """
  One trace and everything attached to it.
  """

  @type t :: %__MODULE__{
          trace: Mcpd.Trace.t(),
          spans: [Mcpd.Span.t()],
          logs: [Mcpd.LogRecord.t()] | nil,
          scores: [Mcpd.Score.t()] | nil,
          feedback: [Mcpd.Feedback.t()] | nil
        }

  @enforce_keys [:trace, :spans]
  defstruct [
    trace: nil,
    spans: [],
    logs: nil,
    scores: nil,
    feedback: nil,
  ]
end

defmodule Mcpd.SpanListResponse do
  @moduledoc """
  A page of spans.
  """

  @type t :: %__MODULE__{
          spans: [Mcpd.Span.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:spans, :page]
  defstruct [
    spans: [],
    page: nil,
  ]
end

defmodule Mcpd.LogListResponse do
  @moduledoc """
  A page of log records.
  """

  @type t :: %__MODULE__{
          logs: [Mcpd.LogRecord.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:logs, :page]
  defstruct [
    logs: [],
    page: nil,
  ]
end

defmodule Mcpd.MetricSeriesPoint do
  @moduledoc """
  One bucket of an aggregated series.
  """

  @type t :: %__MODULE__{
          timestamp: DateTime.t(),
          value: float(),
          count: non_neg_integer() | nil,
          exemplar_trace_id: String.t() | nil
        }

  @enforce_keys [:timestamp, :value]
  defstruct [
    timestamp: nil,
    value: nil,
    count: nil,
    exemplar_trace_id: nil,
  ]
end

defmodule Mcpd.MetricHistogram do
  @moduledoc """
  A histogram metric read back as distributions: the buckets of every point in the window added up, one distribution per label combination, with quantiles read from the merged counts.

  Bucketed points from OpenTelemetry are added bucket by bucket; for a cumulative stream only the growth across the window counts. Points with one value each, such as mcpd's own derived durations, give exact quantiles and are placed into OpenTelemetry's default boundaries.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          points_read: non_neg_integer(),
          truncated: boolean(),
          series: [Mcpd.HistogramSeries.t()],
          unit: String.t() | nil
        }

  @enforce_keys [:name, :points_read, :truncated, :series]
  defstruct [
    name: nil,
    points_read: nil,
    truncated: nil,
    series: [],
    unit: nil,
  ]
end

defmodule Mcpd.HistogramSeries do
  @moduledoc """
  One merged distribution.
  """

  @type t :: %__MODULE__{
          bounds: [float()],
          counts: [non_neg_integer()],
          count: non_neg_integer(),
          exact: boolean(),
          points_skipped: non_neg_integer(),
          labels: term() | nil,
          sum: float() | nil,
          min: float() | nil,
          max: float() | nil,
          p50: float() | nil,
          p90: float() | nil,
          p95: float() | nil,
          p99: float() | nil
        }

  @enforce_keys [:bounds, :counts, :count, :exact, :points_skipped]
  defstruct [
    bounds: [],
    counts: [],
    count: nil,
    exact: nil,
    points_skipped: nil,
    labels: nil,
    sum: nil,
    min: nil,
    max: nil,
    p50: nil,
    p90: nil,
    p95: nil,
    p99: nil,
  ]
end

defmodule Mcpd.MetricPointListResponse do
  @moduledoc """
  A page of stored metric points, as they were recorded.
  """

  @type t :: %__MODULE__{
          points: [Mcpd.MetricPoint.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:points, :page]
  defstruct [
    points: [],
    page: nil,
  ]
end

defmodule Mcpd.MetricSeries do
  @moduledoc """
  One line on a chart: a single label combination over time.
  """

  @type t :: %__MODULE__{
          points: [Mcpd.MetricSeriesPoint.t()],
          labels: term() | nil
        }

  @enforce_keys [:points]
  defstruct [
    points: [],
    labels: nil,
  ]
end

defmodule Mcpd.MetricSeriesResponse do
  @moduledoc """
  An aggregated metric query result.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          bucket: String.t(),
          series: [Mcpd.MetricSeries.t()],
          unit: String.t() | nil
        }

  @enforce_keys [:name, :bucket, :series]
  defstruct [
    name: nil,
    bucket: nil,
    series: [],
    unit: nil,
  ]
end

defmodule Mcpd.ScoreListResponse do
  @moduledoc """
  A page of scores.
  """

  @type t :: %__MODULE__{
          scores: [Mcpd.Score.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:scores, :page]
  defstruct [
    scores: [],
    page: nil,
  ]
end

defmodule Mcpd.FeedbackListResponse do
  @moduledoc """
  A page of feedback.
  """

  @type t :: %__MODULE__{
          feedback: [Mcpd.Feedback.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:feedback, :page]
  defstruct [
    feedback: [],
    page: nil,
  ]
end

defmodule Mcpd.LatencyStats do
  @moduledoc """
  Latency distribution over a window, in milliseconds.
  """

  @type t :: %__MODULE__{
          p50: float() | nil,
          p90: float() | nil,
          p95: float() | nil,
          p99: float() | nil,
          mean: float() | nil,
          max: float() | nil
        }

  defstruct [
    p50: nil,
    p90: nil,
    p95: nil,
    p99: nil,
    mean: nil,
    max: nil,
  ]
end

defmodule Mcpd.GroupedStat do
  @moduledoc """
  One row of a grouped breakdown.
  """

  @type t :: %__MODULE__{
          key: String.t(),
          count: non_neg_integer(),
          error_count: non_neg_integer(),
          total_cost: float() | nil,
          input_tokens: non_neg_integer() | nil,
          output_tokens: non_neg_integer() | nil,
          latency: Mcpd.LatencyStats.t() | nil
        }

  @enforce_keys [:key, :count, :error_count]
  defstruct [
    key: nil,
    count: nil,
    error_count: nil,
    total_cost: nil,
    input_tokens: nil,
    output_tokens: nil,
    latency: nil,
  ]
end

defmodule Mcpd.AnalyticsSummary do
  @moduledoc """
  Headline numbers for a window. One request backs the overview screen.
  """

  @type t :: %__MODULE__{
          from: DateTime.t(),
          to: DateTime.t(),
          trace_count: non_neg_integer(),
          span_count: non_neg_integer(),
          error_count: non_neg_integer(),
          error_rate: float(),
          latency: Mcpd.LatencyStats.t(),
          input_tokens: non_neg_integer(),
          output_tokens: non_neg_integer(),
          total_cost: float(),
          currency: String.t(),
          groups: [Mcpd.GroupedStat.t()] | nil
        }

  @enforce_keys [:from, :to, :trace_count, :span_count, :error_count, :error_rate, :latency, :input_tokens, :output_tokens, :total_cost]
  defstruct [
    from: nil,
    to: nil,
    trace_count: nil,
    span_count: nil,
    error_count: nil,
    error_rate: nil,
    latency: nil,
    input_tokens: nil,
    output_tokens: nil,
    total_cost: nil,
    currency: "USD",
    groups: nil,
  ]
end

defmodule Mcpd.CostBucket do
  @moduledoc """
  Spend in one time bucket for one group.
  """

  @type t :: %__MODULE__{
          timestamp: DateTime.t(),
          key: String.t(),
          total_cost: float(),
          input_tokens: non_neg_integer() | nil,
          output_tokens: non_neg_integer() | nil
        }

  @enforce_keys [:timestamp, :key, :total_cost]
  defstruct [
    timestamp: nil,
    key: nil,
    total_cost: nil,
    input_tokens: nil,
    output_tokens: nil,
  ]
end

defmodule Mcpd.CostBreakdown do
  @moduledoc """
  Where the money went.
  """

  @type t :: %__MODULE__{
          from: DateTime.t(),
          to: DateTime.t(),
          total_cost: float(),
          groups: [Mcpd.GroupedStat.t()],
          currency: String.t(),
          series: [Mcpd.CostBucket.t()] | nil
        }

  @enforce_keys [:from, :to, :total_cost, :groups]
  defstruct [
    from: nil,
    to: nil,
    total_cost: nil,
    groups: [],
    currency: "USD",
    series: nil,
  ]
end

defmodule Mcpd.Measure do
  @moduledoc """
  One number to report for each group and each bucket.
  """

  @type t :: %__MODULE__{
          agg: Mcpd.AggregateFn.t(),
          field: String.t() | nil,
          label: String.t() | nil,
          filter: term() | nil
        }

  @enforce_keys [:agg]
  defstruct [
    agg: nil,
    field: nil,
    label: nil,
    filter: nil,
  ]
end

defmodule Mcpd.AnalyticsQuery do
  @moduledoc """
  A question about a window of one signal.
  """

  @type t :: %__MODULE__{
          source: Mcpd.QuerySource.t(),
          measures: [Mcpd.Measure.t()],
          project: String.t() | nil,
          filter: term() | nil,
          from: String.t() | nil,
          to: String.t() | nil,
          group_by: [String.t()] | nil,
          bucket: String.t() | nil,
          compare_previous: boolean() | nil,
          order: String.t() | nil,
          limit: non_neg_integer() | nil
        }

  @enforce_keys [:source, :measures]
  defstruct [
    source: nil,
    measures: [],
    project: nil,
    filter: nil,
    from: nil,
    to: nil,
    group_by: nil,
    bucket: nil,
    compare_previous: nil,
    order: nil,
    limit: nil,
  ]
end

defmodule Mcpd.AnalyticsRow do
  @moduledoc """
  The numbers of one group, or of one group in one bucket.
  """

  @type t :: %__MODULE__{
          values: term(),
          timestamp: DateTime.t() | nil,
          group: term() | nil,
          previous: term() | nil
        }

  @enforce_keys [:values]
  defstruct [
    values: nil,
    timestamp: nil,
    group: nil,
    previous: nil,
  ]
end

defmodule Mcpd.AnalyticsResult do
  @moduledoc """
  The answer to an `AnalyticsQuery`.
  """

  @type t :: %__MODULE__{
          from: DateTime.t(),
          to: DateTime.t(),
          groups: [Mcpd.AnalyticsRow.t()],
          truncated: boolean(),
          bucket_seconds: non_neg_integer() | nil,
          series: [Mcpd.AnalyticsRow.t()] | nil
        }

  @enforce_keys [:from, :to, :groups, :truncated]
  defstruct [
    from: nil,
    to: nil,
    groups: [],
    truncated: nil,
    bucket_seconds: nil,
    series: nil,
  ]
end

defmodule Mcpd.Widget do
  @moduledoc """
  One question on a dashboard and how its answer is drawn. The dashboard gives it the project and the window.
  """

  @type t :: %__MODULE__{
          title: String.t(),
          kind: Mcpd.WidgetKind.t(),
          source: Mcpd.QuerySource.t(),
          measures: [Mcpd.Measure.t()],
          filter: term() | nil,
          group_by: [String.t()] | nil,
          bucket: String.t() | nil,
          compare_previous: boolean() | nil,
          order: String.t() | nil,
          limit: non_neg_integer() | nil,
          wide: boolean() | nil
        }

  @enforce_keys [:title, :kind, :source, :measures]
  defstruct [
    title: nil,
    kind: nil,
    source: nil,
    measures: [],
    filter: nil,
    group_by: nil,
    bucket: nil,
    compare_previous: nil,
    order: nil,
    limit: nil,
    wide: nil,
  ]
end

defmodule Mcpd.Dashboard do
  @moduledoc """
  A saved set of widgets that a project's readers share. Whoever may read the project may open it, so a link to one works for the whole team.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          project: String.t(),
          name: String.t(),
          window: String.t(),
          widgets: [Mcpd.Widget.t()],
          version: non_neg_integer(),
          created_at: DateTime.t(),
          updated_at: DateTime.t()
        }

  @enforce_keys [:id, :project, :name, :window, :widgets, :version, :created_at, :updated_at]
  defstruct [
    id: nil,
    project: nil,
    name: nil,
    window: nil,
    widgets: [],
    version: nil,
    created_at: nil,
    updated_at: nil,
  ]
end

defmodule Mcpd.PutDashboardRequest do
  @moduledoc """
  A dashboard to create, or to replace a stored one with.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          widgets: [Mcpd.Widget.t()],
          window: String.t() | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:name, :widgets]
  defstruct [
    name: nil,
    widgets: [],
    window: nil,
    version: nil,
  ]
end

defmodule Mcpd.DeleteResult do
  @moduledoc """
  What a deletion removed.
  """

  @type t :: %__MODULE__{
          deleted: non_neg_integer()
        }

  @enforce_keys [:deleted]
  defstruct [
    deleted: nil,
  ]
end

defmodule Mcpd.HealthStatus do
  @moduledoc """
  Whether the server is alive and able to serve.
  """

  @type t :: %__MODULE__{
          status: String.t(),
          version: String.t(),
          spec_version: String.t(),
          uptime_seconds: non_neg_integer(),
          storage: String.t() | nil,
          detail: String.t() | nil,
          signup: boolean() | nil,
          accounts: boolean() | nil,
          sso: boolean() | nil
        }

  @enforce_keys [:status, :version, :spec_version, :uptime_seconds]
  defstruct [
    status: nil,
    version: nil,
    spec_version: nil,
    uptime_seconds: nil,
    storage: nil,
    detail: nil,
    signup: nil,
    accounts: nil,
    sso: nil,
  ]
end

defmodule Mcpd.ScorerInfo do
  @moduledoc """
  One scorer mcpd can run, as described to a caller.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          description: String.t(),
          needs_config: boolean(),
          kind: Mcpd.ScorerKind.t(),
          direction: Mcpd.ScoreDirection.t(),
          scope: Mcpd.ScorerScope.t(),
          config_keys: [String.t()],
          available: boolean()
        }

  @enforce_keys [:id, :description, :needs_config, :kind, :direction, :scope, :config_keys]
  defstruct [
    id: nil,
    description: nil,
    needs_config: nil,
    kind: nil,
    direction: nil,
    scope: nil,
    config_keys: [],
    available: true,
  ]
end

defmodule Mcpd.ScorerConfig do
  @moduledoc """
  Settings shared by the scorers that need them. Every field is optional; a scorer that needs one and does not get it declines instead of guessing.
  """

  @type t :: %__MODULE__{
          forbidden: [String.t()],
          keywords: [String.t()],
          expected_tools: [String.t()],
          forbidden_tools: [String.t()],
          context: [String.t()],
          rubric: [Mcpd.RubricCriterion.t()],
          available_tools: [String.t()],
          case_sensitive: boolean(),
          needle: String.t() | nil,
          expected: String.t() | nil,
          max_ms: float() | nil,
          max_cost: float() | nil,
          max_tool_calls: non_neg_integer() | nil,
          span_kind: Mcpd.SpanKind.t() | nil,
          span_name: String.t() | nil,
          tool_name: String.t() | nil,
          pattern: String.t() | nil,
          trajectory_match: String.t() | nil,
          max_steps: non_neg_integer() | nil,
          min_chars: non_neg_integer() | nil,
          max_chars: non_neg_integer() | nil,
          json_schema: term() | nil
        }

  @enforce_keys [:forbidden, :keywords, :expected_tools, :forbidden_tools, :context, :rubric, :available_tools]
  defstruct [
    forbidden: [],
    keywords: [],
    expected_tools: [],
    forbidden_tools: [],
    context: [],
    rubric: [],
    available_tools: [],
    case_sensitive: false,
    needle: nil,
    expected: nil,
    max_ms: nil,
    max_cost: nil,
    max_tool_calls: nil,
    span_kind: nil,
    span_name: nil,
    tool_name: nil,
    pattern: nil,
    trajectory_match: nil,
    max_steps: nil,
    min_chars: nil,
    max_chars: nil,
    json_schema: nil,
  ]
end

defmodule Mcpd.ScoreRunRequest do
  @moduledoc """
  A request to run scorers over runs that are already stored.

  Scoring reads stored runs rather than running inline, so an evaluation can never add latency to the request it is judging, and a scorer that fails can never fail a user's request.
  """

  @type t :: %__MODULE__{
          trace_ids: [String.t()],
          scorers: [String.t()],
          dry_run: boolean(),
          project: String.t() | nil,
          from: DateTime.t() | nil,
          limit: non_neg_integer() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          span: Mcpd.StepFilter.t() | nil,
          source: Mcpd.ScoreSource.t() | nil
        }

  @enforce_keys [:trace_ids, :scorers]
  defstruct [
    trace_ids: [],
    scorers: [],
    dry_run: false,
    project: nil,
    from: nil,
    limit: nil,
    config: nil,
    span: nil,
    source: nil,
  ]
end

defmodule Mcpd.SkippedScorer do
  @moduledoc """
  A scorer that declined to answer on one run.
  """

  @type t :: %__MODULE__{
          scorer_id: String.t(),
          trace_id: String.t(),
          reason: String.t()
        }

  @enforce_keys [:scorer_id, :trace_id, :reason]
  defstruct [
    scorer_id: nil,
    trace_id: nil,
    reason: nil,
  ]
end

defmodule Mcpd.ScoreRunResult do
  @moduledoc """
  What one scoring pass did.
  """

  @type t :: %__MODULE__{
          traces_scored: non_neg_integer(),
          scores_written: non_neg_integer(),
          skipped: [Mcpd.SkippedScorer.t()],
          scores: [Mcpd.Score.t()],
          next_cursor: String.t() | nil
        }

  @enforce_keys [:traces_scored, :scores_written, :skipped, :scores]
  defstruct [
    traces_scored: nil,
    scores_written: nil,
    skipped: [],
    scores: [],
    next_cursor: nil,
  ]
end

defmodule Mcpd.ScorerDelta do
  @moduledoc """
  How one scorer moved between two experiments.
  """

  @type t :: %__MODULE__{
          scorer_id: String.t(),
          baseline_n: non_neg_integer(),
          candidate_n: non_neg_integer(),
          decidable: boolean(),
          direction: Mcpd.ScoreDirection.t(),
          regressed: boolean(),
          baseline_mean: float() | nil,
          candidate_mean: float() | nil,
          delta: float() | nil,
          ci_low: float() | nil,
          ci_high: float() | nil,
          p_value: float() | nil
        }

  @enforce_keys [:scorer_id, :baseline_n, :candidate_n, :decidable, :direction]
  defstruct [
    scorer_id: nil,
    baseline_n: nil,
    candidate_n: nil,
    decidable: nil,
    direction: nil,
    regressed: false,
    baseline_mean: nil,
    candidate_mean: nil,
    delta: nil,
    ci_low: nil,
    ci_high: nil,
    p_value: nil,
  ]
end

defmodule Mcpd.ExperimentComparison do
  @moduledoc """
  Two experiments, compared.

  The point of an experiment is the comparison, so this reports the delta per scorer beside the sample sizes. A mean that moved on four runs is noise, and printing the counts next to it is what stops it being read as a result.
  """

  @type t :: %__MODULE__{
          baseline: String.t(),
          candidate: String.t(),
          scorers: [Mcpd.ScorerDelta.t()],
          regressed: boolean()
        }

  @enforce_keys [:baseline, :candidate, :scorers, :regressed]
  defstruct [
    baseline: nil,
    candidate: nil,
    scorers: [],
    regressed: nil,
  ]
end

defmodule Mcpd.CaptureRequest do
  @moduledoc """
  A request to turn stored runs into dataset cases.
  """

  @type t :: %__MODULE__{
          trace_ids: [String.t()],
          use_output_as_expected: boolean()
        }

  @enforce_keys [:trace_ids]
  defstruct [
    trace_ids: [],
    use_output_as_expected: false,
  ]
end

defmodule Mcpd.CaptureResult do
  @moduledoc """
  What a capture added to a dataset.
  """

  @type t :: %__MODULE__{
          captured: non_neg_integer(),
          requested: non_neg_integer()
        }

  @enforce_keys [:captured, :requested]
  defstruct [
    captured: nil,
    requested: nil,
  ]
end

defmodule Mcpd.ItemsAdded do
  @moduledoc """
  How many cases a dataset gained.
  """

  @type t :: %__MODULE__{
          added: non_neg_integer()
        }

  @enforce_keys [:added]
  defstruct [
    added: nil,
  ]
end

defmodule Mcpd.ErasureResult do
  @moduledoc """
  What an erasure request removed, counted per signal. The subject is not echoed back: it has been erased, and repeating it in a response that may be logged on the way out would write it down again.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          traces: non_neg_integer(),
          spans: non_neg_integer(),
          logs: non_neg_integer(),
          metrics: non_neg_integer(),
          scores: non_neg_integer(),
          feedback: non_neg_integer(),
          deleted: non_neg_integer(),
          datasets: [String.t()],
          runs_erased: non_neg_integer() | nil,
          runs_in_flight: non_neg_integer() | nil,
          schedules_erased: non_neg_integer() | nil,
          aspect_notes_erased: non_neg_integer() | nil,
          dataset_items_erased: non_neg_integer() | nil,
          deletes_pending: boolean() | nil,
          unmatchable_identifiers: non_neg_integer() | nil,
          note: String.t() | nil
        }

  @enforce_keys [:project, :traces, :spans, :logs, :metrics, :scores, :feedback, :deleted, :datasets]
  defstruct [
    project: nil,
    traces: nil,
    spans: nil,
    logs: nil,
    metrics: nil,
    scores: nil,
    feedback: nil,
    deleted: nil,
    datasets: [],
    runs_erased: nil,
    runs_in_flight: nil,
    schedules_erased: nil,
    aspect_notes_erased: nil,
    dataset_items_erased: nil,
    deletes_pending: nil,
    unmatchable_identifiers: nil,
    note: nil,
  ]
end

defmodule Mcpd.DefinitionDocument do
  @moduledoc """
  A definition as you post it: the graph, and the id and version to store it under. The body is validated at write time against `spec/definition.schema.json`; a body the walker cannot run is refused with a 400 naming the field, and unknown fields are refused, so a guard that is spelled wrong is an error and not a run that skips its guard.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          body: term(),
          kind: Mcpd.DefinitionKind.t() | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:id, :body]
  defstruct [
    id: nil,
    body: nil,
    kind: nil,
    version: nil,
  ]
end

defmodule Mcpd.DefinitionVersion do
  @moduledoc """
  Where a posted definition landed.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          version: non_neg_integer(),
          assigned: boolean()
        }

  @enforce_keys [:id, :version, :assigned]
  defstruct [
    id: nil,
    version: nil,
    assigned: nil,
  ]
end

defmodule Mcpd.RunCursor do
  @moduledoc """
  The frontier of a run: which position in the definition's `steps` it has reached, and what sits there.
  """

  @type t :: %__MODULE__{
          index: non_neg_integer(),
          construct: Mcpd.ConstructKind.t(),
          step_key: String.t() | nil
        }

  @enforce_keys [:index, :construct]
  defstruct [
    index: nil,
    construct: nil,
    step_key: nil,
  ]
end

defmodule Mcpd.RunTimer do
  @moduledoc """
  A deadline the daemon holds for a run.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          kind: Mcpd.TimerKind.t(),
          due_at: DateTime.t(),
          step_key: String.t() | nil
        }

  @enforce_keys [:run_id, :kind, :due_at]
  defstruct [
    run_id: nil,
    kind: nil,
    due_at: nil,
    step_key: nil,
  ]
end

defmodule Mcpd.RunWait do
  @moduledoc """
  A suspension waiting for an event.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          definition_id: String.t(),
          step_key: String.t(),
          event: String.t(),
          key: String.t(),
          created_at: DateTime.t(),
          expires_at: DateTime.t(),
          message: String.t() | nil,
          payload_schema: term() | nil
        }

  @enforce_keys [:run_id, :definition_id, :step_key, :event, :key, :created_at, :expires_at]
  defstruct [
    run_id: nil,
    definition_id: nil,
    step_key: nil,
    event: nil,
    key: nil,
    created_at: nil,
    expires_at: nil,
    message: nil,
    payload_schema: nil,
  ]
end

defmodule Mcpd.RunDetail do
  @moduledoc """
  One run and everything the daemon holds for it.
  """

  @type t :: %__MODULE__{
          run: Mcpd.Run.t(),
          attempts: [Mcpd.StepAttempt.t()],
          timers: [Mcpd.RunTimer.t()],
          waits: [Mcpd.RunWait.t()]
        }

  @enforce_keys [:run, :attempts, :timers, :waits]
  defstruct [
    run: nil,
    attempts: [],
    timers: [],
    waits: [],
  ]
end

defmodule Mcpd.RunListResponse do
  @moduledoc """
  A page of runs.
  """

  @type t :: %__MODULE__{
          runs: [Mcpd.Run.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:runs, :page]
  defstruct [
    runs: [],
    page: nil,
  ]
end

defmodule Mcpd.WaitListResponse do
  @moduledoc """
  A page of open waits.
  """

  @type t :: %__MODULE__{
          waits: [Mcpd.RunWait.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:waits, :page]
  defstruct [
    waits: [],
    page: nil,
  ]
end

defmodule Mcpd.ScheduleDocument do
  @moduledoc """
  A schedule as you store it: which definition to run, and when. Exactly one of `cron` and `run_at` is given.
  """

  @type t :: %__MODULE__{
          definition_id: String.t(),
          version: non_neg_integer() | nil,
          input: term() | nil,
          correlation: Mcpd.Correlation.t() | nil,
          cron: String.t() | nil,
          timezone: String.t() | nil,
          run_at: DateTime.t() | nil,
          end_at: DateTime.t() | nil,
          overlap: Mcpd.ScheduleOverlap.t() | nil,
          missed: Mcpd.ScheduleMissed.t() | nil,
          on_end: Mcpd.OnEnd.t() | nil
        }

  @enforce_keys [:definition_id]
  defstruct [
    definition_id: nil,
    version: nil,
    input: nil,
    correlation: nil,
    cron: nil,
    timezone: nil,
    run_at: nil,
    end_at: nil,
    overlap: nil,
    missed: nil,
    on_end: nil,
  ]
end

defmodule Mcpd.ScheduleFire do
  @moduledoc """
  One row of a schedule's history. Kept for 90 days, or for the project's retention window when that is shorter.
  """

  @type t :: %__MODULE__{
          fire_id: String.t(),
          schedule_id: String.t(),
          fire_time: DateTime.t(),
          trigger: Mcpd.FireTrigger.t(),
          outcome: Mcpd.FireOutcome.t(),
          at: DateTime.t(),
          until: DateTime.t() | nil,
          run_id: String.t() | nil,
          message: String.t() | nil
        }

  @enforce_keys [:fire_id, :schedule_id, :fire_time, :trigger, :outcome, :at]
  defstruct [
    fire_id: nil,
    schedule_id: nil,
    fire_time: nil,
    trigger: nil,
    outcome: nil,
    at: nil,
    until: nil,
    run_id: nil,
    message: nil,
  ]
end

defmodule Mcpd.Schedule do
  @moduledoc """
  A stored schedule and where it is. Each fire is claimed in the transaction that starts its run, so one fire is one run however many daemons share the store.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          schedule_id: String.t(),
          definition_id: String.t(),
          overlap: Mcpd.ScheduleOverlap.t(),
          missed: Mcpd.ScheduleMissed.t(),
          state: Mcpd.ScheduleState.t(),
          upcoming: [DateTime.t()],
          created_at: DateTime.t(),
          updated_at: DateTime.t(),
          version: non_neg_integer() | nil,
          input: term() | nil,
          correlation: Mcpd.Correlation.t() | nil,
          cron: String.t() | nil,
          timezone: String.t() | nil,
          run_at: DateTime.t() | nil,
          end_at: DateTime.t() | nil,
          on_end: Mcpd.OnEndTarget.t() | nil,
          next_fire_at: DateTime.t() | nil,
          last_fire: Mcpd.ScheduleFire.t() | nil
        }

  @enforce_keys [:project, :schedule_id, :definition_id, :overlap, :missed, :state, :upcoming, :created_at, :updated_at]
  defstruct [
    project: nil,
    schedule_id: nil,
    definition_id: nil,
    overlap: nil,
    missed: nil,
    state: nil,
    upcoming: [],
    created_at: nil,
    updated_at: nil,
    version: nil,
    input: nil,
    correlation: nil,
    cron: nil,
    timezone: nil,
    run_at: nil,
    end_at: nil,
    on_end: nil,
    next_fire_at: nil,
    last_fire: nil,
  ]
end

defmodule Mcpd.ScheduleListResponse do
  @moduledoc """
  A page of schedules.
  """

  @type t :: %__MODULE__{
          schedules: [Mcpd.Schedule.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:schedules, :page]
  defstruct [
    schedules: [],
    page: nil,
  ]
end

defmodule Mcpd.ScheduleFireListResponse do
  @moduledoc """
  A page of a schedule's history.
  """

  @type t :: %__MODULE__{
          fires: [Mcpd.ScheduleFire.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:fires, :page]
  defstruct [
    fires: [],
    page: nil,
  ]
end

defmodule Mcpd.RunScheduleRequest do
  @moduledoc """
  A request to run a schedule now.
  """

  @type t :: %__MODULE__{
          idempotency_key: String.t() | nil
        }

  defstruct [
    idempotency_key: nil,
  ]
end

defmodule Mcpd.RunEventPage do
  @moduledoc """
  A page of a run's event log.
  """

  @type t :: %__MODULE__{
          events: [Mcpd.RunEvent.t()],
          has_more: boolean()
        }

  @enforce_keys [:events, :has_more]
  defstruct [
    events: [],
    has_more: nil,
  ]
end

defmodule Mcpd.CauseLink do
  @moduledoc """
  One edge of a cause chain: an ancestor step, and the template path through which the step below it read that ancestor's output. An ancestor read through two paths appears twice, once per path.
  """

  @type t :: %__MODULE__{
          step_key: String.t(),
          status: Mcpd.AttemptStatus.t(),
          attempts: non_neg_integer(),
          template_path: String.t(),
          consumed_by: String.t(),
          depth: non_neg_integer(),
          silent_producer: boolean(),
          value_kind: Mcpd.ValueKind.t() | nil,
          value_empty: boolean() | nil
        }

  @enforce_keys [:step_key, :status, :attempts, :template_path, :consumed_by, :depth, :silent_producer]
  defstruct [
    step_key: nil,
    status: nil,
    attempts: nil,
    template_path: nil,
    consumed_by: nil,
    depth: nil,
    silent_producer: nil,
    value_kind: nil,
    value_empty: nil,
  ]
end

defmodule Mcpd.StepCause do
  @moduledoc """
  Why one step of a run failed, answered by walking backwards along the data dependencies its definition declares. The daemon reads the run journal and the pinned definition version, both of which it has to hold to render `${...}` templates at all, so this answer is available with span payload capture off and with no model, prompt or completion involved.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          step_key: String.t(),
          status: Mcpd.AttemptStatus.t(),
          attempts: non_neg_integer(),
          chain: [Mcpd.CauseLink.t()],
          truncated: boolean(),
          error: Mcpd.StepError.t() | nil
        }

  @enforce_keys [:run_id, :step_key, :status, :attempts, :chain, :truncated]
  defstruct [
    run_id: nil,
    step_key: nil,
    status: nil,
    attempts: nil,
    chain: [],
    truncated: nil,
    error: nil,
  ]
end

defmodule Mcpd.StartRunRequest do
  @moduledoc """
  A request to start a run.
  """

  @type t :: %__MODULE__{
          definition_id: String.t(),
          project: String.t() | nil,
          version: non_neg_integer() | nil,
          input: term() | nil,
          correlation: Mcpd.Correlation.t() | nil,
          priority: integer() | nil,
          idempotency_key: String.t() | nil,
          on_end: Mcpd.OnEnd.t() | nil
        }

  @enforce_keys [:definition_id]
  defstruct [
    definition_id: nil,
    project: nil,
    version: nil,
    input: nil,
    correlation: nil,
    priority: nil,
    idempotency_key: nil,
    on_end: nil,
  ]
end

defmodule Mcpd.OnEnd do
  @moduledoc """
  Whom to tell when a run ends. Exactly one of `destination_id` and `url` is given. What is sent says which run ended and how, and carries no input, output or state.
  """

  @type t :: %__MODULE__{
          destination_id: String.t() | nil,
          url: String.t() | nil,
          secret: String.t() | nil,
          statuses: [Mcpd.RunStatus.t()] | nil
        }

  defstruct [
    destination_id: nil,
    url: nil,
    secret: nil,
    statuses: nil,
  ]
end

defmodule Mcpd.OnEndTarget do
  @moduledoc """
  Whom a run tells when it ends, as it is shown. The parts that let their holder post are never returned.
  """

  @type t :: %__MODULE__{
          signed: boolean(),
          statuses: [Mcpd.RunStatus.t()],
          destination_id: String.t() | nil,
          host: String.t() | nil
        }

  @enforce_keys [:signed, :statuses]
  defstruct [
    signed: nil,
    statuses: [],
    destination_id: nil,
    host: nil,
  ]
end

defmodule Mcpd.RerunRequest do
  @moduledoc """
  A request to start a new run from one that has ended. An empty body starts the same run again.
  """

  @type t :: %__MODULE__{
          from_step: String.t() | nil,
          input: term() | nil,
          version: non_neg_integer() | nil,
          repeat_at_most_once: boolean() | nil,
          idempotency_key: String.t() | nil
        }

  defstruct [
    from_step: nil,
    input: nil,
    version: nil,
    repeat_at_most_once: nil,
    idempotency_key: nil,
  ]
end

defmodule Mcpd.WouldRepeat do
  @moduledoc """
  The body of a 409 from a rerun. An `at_most_once` step that already started would run again.
  """

  @type t :: %__MODULE__{
          error: String.t(),
          message: String.t(),
          steps: [String.t()]
        }

  @enforce_keys [:error, :message, :steps]
  defstruct [
    error: nil,
    message: nil,
    steps: [],
  ]
end

defmodule Mcpd.ClaimRequest do
  @moduledoc """
  A worker asking for work.
  """

  @type t :: %__MODULE__{
          worker_id: String.t(),
          max: non_neg_integer(),
          wait_ms: non_neg_integer(),
          project: String.t() | nil,
          run_id: String.t() | nil
        }

  @enforce_keys [:worker_id, :max, :wait_ms]
  defstruct [
    worker_id: nil,
    max: nil,
    wait_ms: nil,
    project: nil,
    run_id: nil,
  ]
end

defmodule Mcpd.StepLease do
  @moduledoc """
  A step handed to a worker. Every later call about the attempt is addressed by `lease_id`.
  """

  @type t :: %__MODULE__{
          lease_id: String.t(),
          run_id: String.t(),
          project: String.t(),
          definition_id: String.t(),
          definition_version: non_neg_integer(),
          step_key: String.t(),
          kind: Mcpd.StepKind.t(),
          attempt: non_neg_integer(),
          effect: Mcpd.Effect.t(),
          expires_at: DateTime.t(),
          idempotency_key: String.t(),
          prior: term(),
          correlation: Mcpd.Correlation.t(),
          trace_id: String.t(),
          span_id: String.t(),
          parent_span_id: String.t(),
          deadline_ms: non_neg_integer() | nil,
          input: term() | nil,
          state: term() | nil,
          resume: Mcpd.StepResume.t() | nil
        }

  @enforce_keys [:lease_id, :run_id, :project, :definition_id, :definition_version, :step_key, :kind, :attempt, :effect, :expires_at, :idempotency_key, :prior, :correlation, :trace_id, :span_id, :parent_span_id]
  defstruct [
    lease_id: nil,
    run_id: nil,
    project: nil,
    definition_id: nil,
    definition_version: nil,
    step_key: nil,
    kind: nil,
    attempt: nil,
    effect: nil,
    expires_at: nil,
    idempotency_key: nil,
    prior: nil,
    correlation: nil,
    trace_id: nil,
    span_id: nil,
    parent_span_id: nil,
    deadline_ms: nil,
    input: nil,
    state: nil,
    resume: nil,
  ]
end

defmodule Mcpd.ClaimResponse do
  @moduledoc """
  What a claim answered.
  """

  @type t :: %__MODULE__{
          leases: [Mcpd.StepLease.t()]
        }

  @enforce_keys [:leases]
  defstruct [
    leases: [],
  ]
end

defmodule Mcpd.LeaseState do
  @moduledoc """
  What `started` and `heartbeat` answer.
  """

  @type t :: %__MODULE__{
          expires_at: DateTime.t(),
          reclaimed: boolean()
        }

  @enforce_keys [:expires_at, :reclaimed]
  defstruct [
    expires_at: nil,
    reclaimed: nil,
  ]
end

defmodule Mcpd.StepUsage do
  @moduledoc """
  Token usage a worker reports on `complete`. The daemon prices it from its price book and charges the attempt, the run and the root of the run tree.
  """

  @type t :: %__MODULE__{
          input_tokens: non_neg_integer() | nil,
          output_tokens: non_neg_integer() | nil,
          total_tokens: non_neg_integer() | nil,
          input_details: Mcpd.InputTokenDetails.t() | nil,
          output_details: Mcpd.OutputTokenDetails.t() | nil,
          model: String.t() | nil,
          provider: String.t() | nil
        }

  defstruct [
    input_tokens: nil,
    output_tokens: nil,
    total_tokens: nil,
    input_details: nil,
    output_details: nil,
    model: nil,
    provider: nil,
  ]
end

defmodule Mcpd.StepResult do
  @moduledoc """
  What a worker posts to complete a step.
  """

  @type t :: %__MODULE__{
          output: term() | nil,
          state: term() | nil,
          usage: Mcpd.StepUsage.t() | nil,
          end_run: boolean() | nil,
          wait: Mcpd.StepWait.t() | nil
        }

  defstruct [
    output: nil,
    state: nil,
    usage: nil,
    end_run: nil,
    wait: nil,
  ]
end

defmodule Mcpd.StepWait do
  @moduledoc """
  What a suspended step waits for. It is an open wait like that of a `wait_event`: listed, answered, checked and expired in the same way.
  """

  @type t :: %__MODULE__{
          timeout_ms: non_neg_integer(),
          message: String.t() | nil,
          payload_schema: term() | nil,
          event: String.t() | nil,
          key: String.t() | nil,
          accept_parked: boolean() | nil,
          on_timeout: Mcpd.WaitTimeout.t() | nil
        }

  @enforce_keys [:timeout_ms]
  defstruct [
    timeout_ms: nil,
    message: nil,
    payload_schema: nil,
    event: nil,
    key: nil,
    accept_parked: nil,
    on_timeout: nil,
  ]
end

defmodule Mcpd.StepResume do
  @moduledoc """
  The answer to what an earlier attempt of the step asked.
  """

  @type t :: %__MODULE__{
          timed_out: boolean(),
          payload: term() | nil,
          event_id: String.t() | nil,
          output: term() | nil
        }

  @enforce_keys [:timed_out]
  defstruct [
    timed_out: nil,
    payload: nil,
    event_id: nil,
    output: nil,
  ]
end

defmodule Mcpd.AppendDeltas do
  @moduledoc """
  Some of what a body says while it runs.
  """

  @type t :: %__MODULE__{
          index: non_neg_integer(),
          items: [term()]
        }

  @enforce_keys [:index, :items]
  defstruct [
    index: nil,
    items: [],
  ]
end

defmodule Mcpd.DeltaAck do
  @moduledoc """
  What became of the output that was sent.
  """

  @type t :: %__MODULE__{
          next: non_neg_integer(),
          full: boolean()
        }

  @enforce_keys [:next, :full]
  defstruct [
    next: nil,
    full: nil,
  ]
end

defmodule Mcpd.StepDelta do
  @moduledoc """
  Live output of one attempt, as one call sent it.
  """

  @type t :: %__MODULE__{
          n: non_neg_integer(),
          step_key: String.t(),
          attempt: non_neg_integer(),
          index: non_neg_integer(),
          items: [term()],
          at: DateTime.t()
        }

  @enforce_keys [:n, :step_key, :attempt, :index, :items, :at]
  defstruct [
    n: nil,
    step_key: nil,
    attempt: nil,
    index: nil,
    items: [],
    at: nil,
  ]
end

defmodule Mcpd.RunDeltaPage do
  @moduledoc """
  The live output of a run after a number.
  """

  @type t :: %__MODULE__{
          deltas: [Mcpd.StepDelta.t()],
          next: non_neg_integer(),
          ended: boolean()
        }

  @enforce_keys [:deltas, :next, :ended]
  defstruct [
    deltas: [],
    next: nil,
    ended: nil,
  ]
end

defmodule Mcpd.StepError do
  @moduledoc """
  Why a step failed, as the worker reports it.
  """

  @type t :: %__MODULE__{
          class: Mcpd.StepErrorClass.t(),
          message: String.t(),
          details: term() | nil,
          retry_after_ms: non_neg_integer() | nil
        }

  @enforce_keys [:class, :message]
  defstruct [
    class: nil,
    message: nil,
    details: nil,
    retry_after_ms: nil,
  ]
end

defmodule Mcpd.StepFailure do
  @moduledoc """
  What a worker posts to fail a step.
  """

  @type t :: %__MODULE__{
          error: Mcpd.StepError.t()
        }

  @enforce_keys [:error]
  defstruct [
    error: nil,
  ]
end

defmodule Mcpd.StepAck do
  @moduledoc """
  What `complete` and `fail` answer.
  """

  @type t :: %__MODULE__{
          run_status: Mcpd.RunStatus.t(),
          next: String.t(),
          attempts_left: non_neg_integer() | nil
        }

  @enforce_keys [:run_status, :next]
  defstruct [
    run_status: nil,
    next: nil,
    attempts_left: nil,
  ]
end

defmodule Mcpd.StepConflict do
  @moduledoc """
  The body of a 409 from a worker call. `reason` says what is true and what the worker should do next.
  """

  @type t :: %__MODULE__{
          error: String.t(),
          reason: Mcpd.ConflictReason.t(),
          message: String.t(),
          attempt: non_neg_integer(),
          run_status: Mcpd.RunStatus.t(),
          attempt_status: Mcpd.AttemptStatus.t() | nil
        }

  @enforce_keys [:error, :reason, :message, :attempt, :run_status]
  defstruct [
    error: nil,
    reason: nil,
    message: nil,
    attempt: nil,
    run_status: nil,
    attempt_status: nil,
  ]
end

defmodule Mcpd.PublishEventRequest do
  @moduledoc """
  An event for whichever run is waiting for it.
  """

  @type t :: %__MODULE__{
          event: String.t(),
          key: String.t(),
          project: String.t() | nil,
          payload: term() | nil,
          event_id: String.t() | nil
        }

  @enforce_keys [:event, :key]
  defstruct [
    event: nil,
    key: nil,
    project: nil,
    payload: nil,
    event_id: nil,
  ]
end

defmodule Mcpd.EventReceipt do
  @moduledoc """
  What publishing an event did.
  """

  @type t :: %__MODULE__{
          outcome: Mcpd.EventOutcome.t(),
          event_id: String.t()
        }

  @enforce_keys [:outcome, :event_id]
  defstruct [
    outcome: nil,
    event_id: nil,
  ]
end

defmodule Mcpd.SignalRequest do
  @moduledoc """
  An event for one run, addressed by run id rather than by key. The daemon reads the run's open wait on `event`, takes its key, and routes the event as a published one.
  """

  @type t :: %__MODULE__{
          event: String.t(),
          step_key: String.t() | nil,
          payload: term() | nil,
          event_id: String.t() | nil
        }

  @enforce_keys [:event]
  defstruct [
    event: nil,
    step_key: nil,
    payload: nil,
    event_id: nil,
  ]
end

defmodule Mcpd.WorkerRegistration do
  @moduledoc """
  A worker announcing the definitions it serves.
  """

  @type t :: %__MODULE__{
          worker_id: String.t(),
          definitions: [Mcpd.DefinitionDocument.t()],
          project: String.t() | nil
        }

  @enforce_keys [:worker_id, :definitions]
  defstruct [
    worker_id: nil,
    definitions: [],
    project: nil,
  ]
end

defmodule Mcpd.WorkerRegistered do
  @moduledoc """
  What registering answered.
  """

  @type t :: %__MODULE__{
          worker_id: String.t(),
          registered: [Mcpd.DefinitionVersion.t()],
          lease_ttl_ms: non_neg_integer(),
          heartbeat_ms: non_neg_integer()
        }

  @enforce_keys [:worker_id, :registered, :lease_ttl_ms, :heartbeat_ms]
  defstruct [
    worker_id: nil,
    registered: [],
    lease_ttl_ms: nil,
    heartbeat_ms: nil,
  ]
end

defmodule Mcpd.Monitor do
  @moduledoc """
  A saved condition the daemon evaluates on a schedule, and tells its destinations about when it trips and when it recovers. Create one through the API or the interface, or define it in the daemon's configuration file, where it is read only.
  """

  @type t :: %__MODULE__{
          source: Mcpd.AlertSource.t(),
          id: String.t(),
          name: String.t(),
          project: String.t(),
          watch: Mcpd.MonitorWatch.t(),
          compare: Mcpd.MonitorCompare.t(),
          threshold: float(),
          destinations: [String.t()],
          window_seconds: non_neg_integer(),
          min_samples: non_neg_integer(),
          z_bound: float(),
          enabled: boolean(),
          version: non_neg_integer() | nil,
          scorer_id: String.t() | nil,
          metric: String.t() | nil,
          aggregation: String.t() | nil,
          query_source: Mcpd.QuerySource.t() | nil,
          measure: Mcpd.Measure.t() | nil,
          recovery_threshold: float() | nil,
          filter: term() | nil,
          group_by: Mcpd.MonitorGroupBy.t() | nil,
          webhook: String.t() | nil
        }

  @enforce_keys [:source, :id, :name, :project, :watch, :compare, :threshold, :destinations]
  defstruct [
    source: nil,
    id: nil,
    name: nil,
    project: nil,
    watch: nil,
    compare: nil,
    threshold: nil,
    destinations: [],
    window_seconds: 300,
    min_samples: 20,
    z_bound: 3.5,
    enabled: true,
    version: nil,
    scorer_id: nil,
    metric: nil,
    aggregation: nil,
    query_source: nil,
    measure: nil,
    recovery_threshold: nil,
    filter: nil,
    group_by: nil,
    webhook: nil,
  ]
end

defmodule Mcpd.MonitorReading do
  @moduledoc """
  One evaluation of a monitor.
  """

  @type t :: %__MODULE__{
          monitor_id: String.t(),
          at: DateTime.t(),
          samples: non_neg_integer(),
          condition: Mcpd.MonitorCondition.t(),
          detail: String.t(),
          value: float() | nil
        }

  @enforce_keys [:monitor_id, :at, :samples, :condition, :detail]
  defstruct [
    monitor_id: nil,
    at: nil,
    samples: nil,
    condition: nil,
    detail: nil,
    value: nil,
  ]
end

defmodule Mcpd.MonitorState do
  @moduledoc """
  A monitor and the condition it is latched in.
  """

  @type t :: %__MODULE__{
          monitor: Mcpd.Monitor.t(),
          condition: Mcpd.MonitorCondition.t(),
          groups: [Mcpd.MonitorGroup.t()],
          last: Mcpd.MonitorReading.t() | nil,
          tripped_at: DateTime.t() | nil
        }

  @enforce_keys [:monitor, :condition, :groups]
  defstruct [
    monitor: nil,
    condition: nil,
    groups: [],
    last: nil,
    tripped_at: nil,
  ]
end

defmodule Mcpd.MonitorGroup do
  @moduledoc """
  One value of a grouped monitor, judged by itself.
  """

  @type t :: %__MODULE__{
          key: String.t(),
          condition: Mcpd.MonitorCondition.t(),
          last: Mcpd.MonitorReading.t() | nil,
          tripped_at: DateTime.t() | nil
        }

  @enforce_keys [:key, :condition]
  defstruct [
    key: nil,
    condition: nil,
    last: nil,
    tripped_at: nil,
  ]
end

defmodule Mcpd.PutMonitorRequest do
  @moduledoc """
  A monitor to create, or the whole of one that replaces what is stored.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          watch: Mcpd.MonitorWatch.t(),
          compare: Mcpd.MonitorCompare.t(),
          threshold: float(),
          scorer_id: String.t() | nil,
          metric: String.t() | nil,
          aggregation: String.t() | nil,
          query_source: Mcpd.QuerySource.t() | nil,
          measure: Mcpd.Measure.t() | nil,
          recovery_threshold: float() | nil,
          window_seconds: non_neg_integer() | nil,
          min_samples: non_neg_integer() | nil,
          z_bound: float() | nil,
          filter: term() | nil,
          group_by: Mcpd.MonitorGroupBy.t() | nil,
          destinations: [String.t()] | nil,
          enabled: boolean() | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:name, :watch, :compare, :threshold]
  defstruct [
    name: nil,
    watch: nil,
    compare: nil,
    threshold: nil,
    scorer_id: nil,
    metric: nil,
    aggregation: nil,
    query_source: nil,
    measure: nil,
    recovery_threshold: nil,
    window_seconds: nil,
    min_samples: nil,
    z_bound: nil,
    filter: nil,
    group_by: nil,
    destinations: nil,
    enabled: nil,
    version: nil,
  ]
end

defmodule Mcpd.BacktestRequest do
  @moduledoc """
  A monitor to try on stored data. Nothing is saved and nothing is sent.
  """

  @type t :: %__MODULE__{
          monitor: Mcpd.PutMonitorRequest.t(),
          from: DateTime.t() | nil,
          to: DateTime.t() | nil
        }

  @enforce_keys [:monitor]
  defstruct [
    monitor: nil,
    from: nil,
    to: nil,
  ]
end

defmodule Mcpd.BacktestSeries do
  @moduledoc """
  What one value of a backtested monitor would have done.
  """

  @type t :: %__MODULE__{
          alerts: non_neg_integer(),
          readings: [Mcpd.MonitorReading.t()],
          key: String.t() | nil
        }

  @enforce_keys [:alerts, :readings]
  defstruct [
    alerts: nil,
    readings: [],
    key: nil,
  ]
end

defmodule Mcpd.Backtest do
  @moduledoc """
  What a monitor would have done over stored data.
  """

  @type t :: %__MODULE__{
          from: DateTime.t(),
          to: DateTime.t(),
          step_seconds: non_neg_integer(),
          alerts: non_neg_integer(),
          series: [Mcpd.BacktestSeries.t()]
        }

  @enforce_keys [:from, :to, :step_seconds, :alerts, :series]
  defstruct [
    from: nil,
    to: nil,
    step_seconds: nil,
    alerts: nil,
    series: [],
  ]
end

defmodule Mcpd.Slo do
  @moduledoc """
  A service level objective: the fraction of runs that must succeed over a window. A monitor asks whether a number is over a line right now. An objective asks whether the promise is going to be missed and how fast the error budget is burning, over two windows at once, so a two minute blip and a slow leak get the different answers they need. Create one through the API or the interface, or define it in the daemon's configuration file, where it is read only.
  """

  @type t :: %__MODULE__{
          source: Mcpd.AlertSource.t(),
          id: String.t(),
          name: String.t(),
          project: String.t(),
          objective: float(),
          destinations: [String.t()],
          window_days: non_neg_integer(),
          min_samples: non_neg_integer(),
          enabled: boolean(),
          version: non_neg_integer() | nil,
          webhook: String.t() | nil
        }

  @enforce_keys [:source, :id, :name, :project, :objective, :destinations]
  defstruct [
    source: nil,
    id: nil,
    name: nil,
    project: nil,
    objective: nil,
    destinations: [],
    window_days: 30,
    min_samples: 20,
    enabled: true,
    version: nil,
    webhook: nil,
  ]
end

defmodule Mcpd.SloReading do
  @moduledoc """
  One evaluation of an objective.
  """

  @type t :: %__MODULE__{
          slo_id: String.t(),
          at: DateTime.t(),
          samples: non_neg_integer(),
          condition: Mcpd.MonitorCondition.t(),
          detail: String.t(),
          success_rate: float() | nil,
          budget_remaining: float() | nil,
          burn_fast: float() | nil,
          burn_slow: float() | nil
        }

  @enforce_keys [:slo_id, :at, :samples, :condition, :detail]
  defstruct [
    slo_id: nil,
    at: nil,
    samples: nil,
    condition: nil,
    detail: nil,
    success_rate: nil,
    budget_remaining: nil,
    burn_fast: nil,
    burn_slow: nil,
  ]
end

defmodule Mcpd.SloState do
  @moduledoc """
  An objective and the condition it is latched in.
  """

  @type t :: %__MODULE__{
          slo: Mcpd.Slo.t(),
          condition: Mcpd.MonitorCondition.t(),
          last: Mcpd.SloReading.t() | nil,
          tripped_at: DateTime.t() | nil
        }

  @enforce_keys [:slo, :condition]
  defstruct [
    slo: nil,
    condition: nil,
    last: nil,
    tripped_at: nil,
  ]
end

defmodule Mcpd.PutSloRequest do
  @moduledoc """
  An objective to create, or the whole of one that replaces what is stored.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          objective: float(),
          window_days: non_neg_integer() | nil,
          min_samples: non_neg_integer() | nil,
          destinations: [String.t()] | nil,
          enabled: boolean() | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:name, :objective]
  defstruct [
    name: nil,
    objective: nil,
    window_days: nil,
    min_samples: nil,
    destinations: nil,
    enabled: nil,
    version: nil,
  ]
end

defmodule Mcpd.Destination do
  @moduledoc """
  Somewhere a project sends alerts. The parts that let their holder post are written and never returned.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          project: String.t(),
          name: String.t(),
          channel: Mcpd.DestinationChannel.t(),
          signed: boolean(),
          to: [String.t()],
          version: non_neg_integer(),
          created_at: DateTime.t(),
          updated_at: DateTime.t(),
          host: String.t() | nil
        }

  @enforce_keys [:id, :project, :name, :channel, :signed, :to, :version, :created_at, :updated_at]
  defstruct [
    id: nil,
    project: nil,
    name: nil,
    channel: nil,
    signed: nil,
    to: [],
    version: nil,
    created_at: nil,
    updated_at: nil,
    host: nil,
  ]
end

defmodule Mcpd.PutDestinationRequest do
  @moduledoc """
  A destination to create, or a change to one. A secret left out of a change keeps the stored one.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          channel: Mcpd.DestinationChannel.t(),
          url: String.t() | nil,
          secret: String.t() | nil,
          routing_key: String.t() | nil,
          to: [String.t()] | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:name, :channel]
  defstruct [
    name: nil,
    channel: nil,
    url: nil,
    secret: nil,
    routing_key: nil,
    to: nil,
    version: nil,
  ]
end

defmodule Mcpd.Delivery do
  @moduledoc """
  One notification to one receiver, and what became of it. Kept for 14 days after it ended.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          project: String.t(),
          event: String.t(),
          summary: String.t(),
          state: Mcpd.DeliveryState.t(),
          attempts: non_neg_integer(),
          created_at: DateTime.t(),
          updated_at: DateTime.t(),
          destination_id: String.t() | nil,
          next_attempt_at: DateTime.t() | nil,
          last_error: String.t() | nil
        }

  @enforce_keys [:id, :project, :event, :summary, :state, :attempts, :created_at, :updated_at]
  defstruct [
    id: nil,
    project: nil,
    event: nil,
    summary: nil,
    state: nil,
    attempts: nil,
    created_at: nil,
    updated_at: nil,
    destination_id: nil,
    next_attempt_at: nil,
    last_error: nil,
  ]
end

defmodule Mcpd.StoreCapabilities do
  @moduledoc """
  What the storage backend behind this daemon can and cannot do. Three backends implement one storage trait and they are not equal: a reader on ClickHouse who searches for `CAFE` with an acute and finds nothing has no way to learn that this backend folds ASCII case and no more. Read this once at connect time and offer only what the deployment answers. Every field is named after the capability an endpoint names when it refuses with 501, so the two can be compared without translation.
  """

  @type t :: %__MODULE__{
          backend: String.t(),
          text_search: Mcpd.TextSearch.t(),
          unicode_case_folding: boolean(),
          immediate_deletes: boolean(),
          discovery: boolean(),
          discovery_label_values: boolean(),
          delta_polling: boolean(),
          per_signal_retention: boolean(),
          declarative_retention: boolean(),
          partitioning: Mcpd.Partitioning.t(),
          partition_drop_retention: boolean(),
          idempotent_schema_init: boolean(),
          theme_analysis: boolean()
        }

  @enforce_keys [:backend, :text_search, :unicode_case_folding, :immediate_deletes, :discovery, :discovery_label_values, :delta_polling, :per_signal_retention, :declarative_retention, :partitioning, :partition_drop_retention, :idempotent_schema_init, :theme_analysis]
  defstruct [
    backend: nil,
    text_search: nil,
    unicode_case_folding: nil,
    immediate_deletes: nil,
    discovery: nil,
    discovery_label_values: nil,
    delta_polling: nil,
    per_signal_retention: nil,
    declarative_retention: nil,
    partitioning: nil,
    partition_drop_retention: nil,
    idempotent_schema_init: nil,
    theme_analysis: nil,
  ]
end

defmodule Mcpd.DiscoveredValue do
  @moduledoc """
  One value a filter dimension takes in a project.
  """

  @type t :: %__MODULE__{
          value: String.t(),
          last_seen: DateTime.t()
        }

  @enforce_keys [:value, :last_seen]
  defstruct [
    value: nil,
    last_seen: nil,
  ]
end

defmodule Mcpd.DiscoveryResponse do
  @moduledoc """
  The values one filter dimension takes, for a filter box. Answered from a distinct-value list the daemon maintains as signals arrive, not by scanning the signal tables, because the question is asked on every keystroke and the tables it would otherwise scan are the largest thing the deployment holds.
  """

  @type t :: %__MODULE__{
          facet: Mcpd.Facet.t(),
          values: [Mcpd.DiscoveredValue.t()],
          key: String.t() | nil
        }

  @enforce_keys [:facet, :values]
  defstruct [
    facet: nil,
    values: [],
    key: nil,
  ]
end

defmodule Mcpd.DeltaResponse do
  @moduledoc """
  What has arrived since a cursor. A poll is not a page: paging walks a fixed result set backwards in the sort you chose, and polling walks forwards in arrival order and never ends, so the two cursors are different things and are deliberately not interchangeable. Rows come back oldest arrival first, so applying them in order to a list you already hold gives the same result as having listed afresh.
  """

  @type t :: %__MODULE__{
          signal: Mcpd.DeltaSignal.t(),
          cursor: String.t(),
          has_more: boolean(),
          traces: [Mcpd.Trace.t()] | nil,
          spans: [Mcpd.Span.t()] | nil,
          logs: [Mcpd.LogRecord.t()] | nil
        }

  @enforce_keys [:signal, :cursor, :has_more]
  defstruct [
    signal: nil,
    cursor: nil,
    has_more: nil,
    traces: nil,
    spans: nil,
    logs: nil,
  ]
end

defmodule Mcpd.AspectLimits do
  @moduledoc """
  The bounds a clustering pass runs under. They are published because each one changes what a reader is looking at: a floor that has not been reached means no themes at all rather than an empty result, and a ceiling that has been reached means every share is a share of what was read. They are copied from the divergence watch, which is the one windowed statistic mcpd already ships. `pass_armed` is the first of them to read: the other three describe what a pass would do, and it says whether one runs.
  """

  @type t :: %__MODULE__{
          min_notes_to_cluster: non_neg_integer(),
          max_notes_per_pass: non_neg_integer(),
          page_size: non_neg_integer(),
          max_aspects: non_neg_integer(),
          pass_armed: boolean()
        }

  @enforce_keys [:min_notes_to_cluster, :max_notes_per_pass, :page_size, :max_aspects, :pass_armed]
  defstruct [
    min_notes_to_cluster: nil,
    max_notes_per_pass: nil,
    page_size: nil,
    max_aspects: nil,
    pass_armed: nil,
  ]
end

defmodule Mcpd.AspectCatalogue do
  @moduledoc """
  Every aspect a project describes traces along, with the bounds the clustering pass runs under. The four built-ins are rows in the same table as anything you define, so there is no fallback list inside a client that can quietly disagree with this one.
  """

  @type t :: %__MODULE__{
          aspects: [Mcpd.Aspect.t()],
          limits: Mcpd.AspectLimits.t()
        }

  @enforce_keys [:aspects, :limits]
  defstruct [
    aspects: [],
    limits: nil,
  ]
end

defmodule Mcpd.EntityIndexRow do
  @moduledoc """
  One entity that has aspect notes, with the roll-up a list needs to be worth reading. A row appears as soon as the first note is recorded, before any theme exists, because an empty screen with a count moving on it is a different thing from an empty screen and a reader has to be able to tell them apart.
  """

  @type t :: %__MODULE__{
          entity_kind: Mcpd.EntityKind.t(),
          entity_name: String.t(),
          trace_count: non_neg_integer(),
          note_count: non_neg_integer(),
          enabled_aspects: non_neg_integer(),
          ready_aspects: non_neg_integer(),
          readiness: Mcpd.AspectReadiness.t(),
          last_note_at: DateTime.t(),
          latest_snapshot_at: DateTime.t() | nil
        }

  @enforce_keys [:entity_kind, :entity_name, :trace_count, :note_count, :enabled_aspects, :ready_aspects, :readiness, :last_note_at]
  defstruct [
    entity_kind: nil,
    entity_name: nil,
    trace_count: nil,
    note_count: nil,
    enabled_aspects: nil,
    ready_aspects: nil,
    readiness: nil,
    last_note_at: nil,
    latest_snapshot_at: nil,
  ]
end

defmodule Mcpd.EntityIndexResponse do
  @moduledoc """
  A page of the entities that have aspect notes.
  """

  @type t :: %__MODULE__{
          entities: [Mcpd.EntityIndexRow.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:entities, :page]
  defstruct [
    entities: [],
    page: nil,
  ]
end

defmodule Mcpd.AspectProgressRow do
  @moduledoc """
  How far one aspect has got for one entity. Counted from stored notes, so it is what has happened and not a projection of what will.
  """

  @type t :: %__MODULE__{
          aspect: String.t(),
          readiness: Mcpd.AspectReadiness.t(),
          note_count: non_neg_integer(),
          trace_count: non_neg_integer(),
          notes_needed: non_neg_integer(),
          last_note_at: DateTime.t() | nil
        }

  @enforce_keys [:aspect, :readiness, :note_count, :trace_count, :notes_needed]
  defstruct [
    aspect: nil,
    readiness: nil,
    note_count: nil,
    trace_count: nil,
    notes_needed: nil,
    last_note_at: nil,
  ]
end

defmodule Mcpd.AspectProgress do
  @moduledoc """
  What the daemon has recorded for one entity, aspect by aspect. This is the answer to why a themes screen is empty, and it separates the three cases that look identical on screen: nothing has been recorded, enough has been recorded and no pass has run yet, or there are themes to read and the reader is looking at the wrong aspect.
  """

  @type t :: %__MODULE__{
          entity_kind: Mcpd.EntityKind.t(),
          entity_name: String.t(),
          readiness: Mcpd.AspectReadiness.t(),
          trace_count: non_neg_integer(),
          aspects: [Mcpd.AspectProgressRow.t()],
          latest_snapshot: Mcpd.ThemeSnapshot.t() | nil
        }

  @enforce_keys [:entity_kind, :entity_name, :readiness, :trace_count, :aspects]
  defstruct [
    entity_kind: nil,
    entity_name: nil,
    readiness: nil,
    trace_count: nil,
    aspects: [],
    latest_snapshot: nil,
  ]
end

defmodule Mcpd.SnapshotLandmark do
  @moduledoc """
  One snapshot in a timeline, with the reason it was chosen.
  """

  @type t :: %__MODULE__{
          snapshot: Mcpd.ThemeSnapshot.t(),
          reason: Mcpd.SnapshotLandmarkReason.t() | nil
        }

  @enforce_keys [:snapshot]
  defstruct [
    snapshot: nil,
    reason: nil,
  ]
end

defmodule Mcpd.SnapshotListResponse do
  @moduledoc """
  A selection of one entity's snapshots, oldest first, so a timeline can be drawn without reordering anything.
  """

  @type t :: %__MODULE__{
          snapshots: [Mcpd.SnapshotLandmark.t()],
          total: non_neg_integer(),
          page: Mcpd.Page.t()
        }

  @enforce_keys [:snapshots, :total, :page]
  defstruct [
    snapshots: [],
    total: nil,
    page: nil,
  ]
end

defmodule Mcpd.ThemeNode do
  @moduledoc """
  One node of one stage of a flow: a theme, the stage's noise, or the overflow the stage folded away.
  """

  @type t :: %__MODULE__{
          node_id: String.t(),
          kind: Mcpd.ThemeNodeKind.t(),
          label: String.t(),
          trace_count: non_neg_integer(),
          coverage: float(),
          theme_id: String.t() | nil
        }

  @enforce_keys [:node_id, :kind, :label, :trace_count, :coverage]
  defstruct [
    node_id: nil,
    kind: nil,
    label: nil,
    trace_count: nil,
    coverage: nil,
    theme_id: nil,
  ]
end

defmodule Mcpd.ThemeStage do
  @moduledoc """
  One aspect's column in a flow. Stages come back in the order the aspects were asked for, and links only ever join neighbouring stages, so the order decides which co-occurrences are visible and is not a display preference.
  """

  @type t :: %__MODULE__{
          aspect: String.t(),
          trace_count: non_neg_integer(),
          nodes: [Mcpd.ThemeNode.t()]
        }

  @enforce_keys [:aspect, :trace_count, :nodes]
  defstruct [
    aspect: nil,
    trace_count: nil,
    nodes: [],
  ]
end

defmodule Mcpd.ThemeLink do
  @moduledoc """
  A ribbon between one node of a stage and one node of the next. It says the two describe the same traces and nothing more: a link between a goal theme and an outcome theme means they were written about the same runs, not that one caused the other.
  """

  @type t :: %__MODULE__{
          source_node_id: String.t(),
          target_node_id: String.t(),
          trace_count: non_neg_integer(),
          source_share: float(),
          target_share: float()
        }

  @enforce_keys [:source_node_id, :target_node_id, :trace_count, :source_share, :target_share]
  defstruct [
    source_node_id: nil,
    target_node_id: nil,
    trace_count: nil,
    source_share: nil,
    target_share: nil,
  ]
end

defmodule Mcpd.ThemeFlow do
  @moduledoc """
  One snapshot read across two to four aspects at once: a stage per aspect, and the links between neighbouring stages. Association, never causation.
  """

  @type t :: %__MODULE__{
          snapshot: Mcpd.ThemeSnapshot.t(),
          stages: [Mcpd.ThemeStage.t()],
          links: [Mcpd.ThemeLink.t()]
        }

  @enforce_keys [:snapshot, :stages, :links]
  defstruct [
    snapshot: nil,
    stages: [],
    links: [],
  ]
end

defmodule Mcpd.ThemeDetail do
  @moduledoc """
  One theme in one snapshot, or the answer that this snapshot did not hold it.
  """

  @type t :: %__MODULE__{
          snapshot: Mcpd.ThemeSnapshot.t(),
          theme: Mcpd.Theme.t() | nil
        }

  @enforce_keys [:snapshot]
  defstruct [
    snapshot: nil,
    theme: nil,
  ]
end

defmodule Mcpd.ThemeExample do
  @moduledoc """
  One note from a theme, with the run it was written about. The two ids are different things: `note_id` identifies the sentence and `trace_id` identifies the run it describes.
  """

  @type t :: %__MODULE__{
          note_id: String.t(),
          trace_id: String.t(),
          text: String.t(),
          similarity: non_neg_integer(),
          trace_started_at: DateTime.t()
        }

  @enforce_keys [:note_id, :trace_id, :text, :similarity, :trace_started_at]
  defstruct [
    note_id: nil,
    trace_id: nil,
    text: nil,
    similarity: nil,
    trace_started_at: nil,
  ]
end

defmodule Mcpd.ThemeExampleListResponse do
  @moduledoc """
  A page of the notes behind one theme.
  """

  @type t :: %__MODULE__{
          examples: [Mcpd.ThemeExample.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:examples, :page]
  defstruct [
    examples: [],
    page: nil,
  ]
end

defmodule Mcpd.ThemeHistoryPoint do
  @moduledoc """
  One theme in one snapshot of its life. Every count belongs to that snapshot alone, and windows overlap, so a run of these is read as a series and never added up.
  """

  @type t :: %__MODULE__{
          snapshot_id: String.t(),
          cutoff_at: DateTime.t(),
          window_from: DateTime.t(),
          window_to: DateTime.t(),
          state: Mcpd.ThemeState.t(),
          note_count: non_neg_integer(),
          trace_count: non_neg_integer(),
          coverage: float(),
          split_from: [String.t()],
          split_into: [String.t()],
          merged_from: [String.t()],
          merged_into: [String.t()]
        }

  @enforce_keys [:snapshot_id, :cutoff_at, :window_from, :window_to, :state, :note_count, :trace_count, :coverage, :split_from, :split_into, :merged_from, :merged_into]
  defstruct [
    snapshot_id: nil,
    cutoff_at: nil,
    window_from: nil,
    window_to: nil,
    state: nil,
    note_count: nil,
    trace_count: nil,
    coverage: nil,
    split_from: [],
    split_into: [],
    merged_from: [],
    merged_into: [],
  ]
end

defmodule Mcpd.ThemeHistory do
  @moduledoc """
  One theme across every stored snapshot that holds it, oldest first. This is the only theme response that names no single snapshot, because the series is the answer.
  """

  @type t :: %__MODULE__{
          theme_id: String.t(),
          aspect: String.t(),
          label: String.t(),
          points: [Mcpd.ThemeHistoryPoint.t()],
          page: Mcpd.Page.t()
        }

  @enforce_keys [:theme_id, :aspect, :label, :points, :page]
  defstruct [
    theme_id: nil,
    aspect: nil,
    label: nil,
    points: [],
    page: nil,
  ]
end

defmodule Mcpd.TraceAspectNotes do
  @moduledoc """
  Every aspect note recorded about one trace, which is at most one per aspect. Read it beside the trace itself: a note is the sentence that put this run in each of its themes, so it is the shortest route from a theme back to what actually happened.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          notes: [Mcpd.AspectNote.t()]
        }

  @enforce_keys [:trace_id, :notes]
  defstruct [
    trace_id: nil,
    notes: [],
  ]
end

defmodule Mcpd.AccountCredentials do
  @moduledoc """
  An email address and a password, for sign-up and for log-in.
  """

  @type t :: %__MODULE__{
          email: String.t(),
          password: String.t(),
          totp_code: String.t() | nil
        }

  @enforce_keys [:email, :password]
  defstruct [
    email: nil,
    password: nil,
    totp_code: nil,
  ]
end

defmodule Mcpd.AccountSession do
  @moduledoc """
  A logged-in session. Send `token` as `Authorization: Bearer <token>`.
  """

  @type t :: %__MODULE__{
          token: String.t(),
          expires_at: DateTime.t(),
          email: String.t(),
          project: String.t() | nil,
          org_id: String.t() | nil
        }

  @enforce_keys [:token, :expires_at, :email]
  defstruct [
    token: nil,
    expires_at: nil,
    email: nil,
    project: nil,
    org_id: nil,
  ]
end

defmodule Mcpd.Account do
  @moduledoc """
  The account a session belongs to.
  """

  @type t :: %__MODULE__{
          email: String.t(),
          created_at: DateTime.t(),
          email_verified: boolean(),
          totp_enabled: boolean(),
          has_password: boolean(),
          project: String.t() | nil,
          managed_by: String.t() | nil
        }

  @enforce_keys [:email, :created_at, :email_verified, :totp_enabled, :has_password]
  defstruct [
    email: nil,
    created_at: nil,
    email_verified: nil,
    totp_enabled: nil,
    has_password: nil,
    project: nil,
    managed_by: nil,
  ]
end

defmodule Mcpd.AccountKey do
  @moduledoc """
  One API key an account holds. The secret is not part of it: the daemon keeps only a digest.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          scope: Mcpd.KeyScope.t(),
          project: String.t(),
          prefix: String.t(),
          created_at: DateTime.t(),
          name: String.t() | nil,
          created_by: String.t() | nil,
          expires_at: DateTime.t() | nil,
          last_used_at: DateTime.t() | nil
        }

  @enforce_keys [:id, :scope, :project, :prefix, :created_at]
  defstruct [
    id: nil,
    scope: nil,
    project: nil,
    prefix: nil,
    created_at: nil,
    name: nil,
    created_by: nil,
    expires_at: nil,
    last_used_at: nil,
  ]
end

defmodule Mcpd.CreateAccountKeyRequest do
  @moduledoc """
  A request for a new API key.
  """

  @type t :: %__MODULE__{
          scope: Mcpd.KeyScope.t(),
          name: String.t() | nil,
          project: String.t() | nil,
          expires_in_days: non_neg_integer() | nil
        }

  @enforce_keys [:scope]
  defstruct [
    scope: nil,
    name: nil,
    project: nil,
    expires_in_days: nil,
  ]
end

defmodule Mcpd.CreatedAccountKey do
  @moduledoc """
  A new API key, with its secret. This is the only time the secret is shown.
  """

  @type t :: %__MODULE__{
          key: Mcpd.AccountKey.t(),
          secret: String.t()
        }

  @enforce_keys [:key, :secret]
  defstruct [
    key: nil,
    secret: nil,
  ]
end

defmodule Mcpd.AccountNotice do
  @moduledoc """
  A plain answer that changes nothing you can read back, such as "check your email".
  """

  @type t :: %__MODULE__{
          message: String.t()
        }

  @enforce_keys [:message]
  defstruct [
    message: nil,
  ]
end

defmodule Mcpd.AgentSignup do
  @moduledoc """
  What a program asks for when it makes an account. An empty object is enough.
  """

  @type t :: %__MODULE__{
          scopes: [Mcpd.KeyScope.t()] | nil
        }

  defstruct [
    scopes: nil,
  ]
end

defmodule Mcpd.AgentAccount do
  @moduledoc """
  An account that a program made, ready to use.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          keys: [Mcpd.CreatedAccountKey.t()],
          claim_url: String.t(),
          expires_at: DateTime.t()
        }

  @enforce_keys [:project, :keys, :claim_url, :expires_at]
  defstruct [
    project: nil,
    keys: [],
    claim_url: nil,
    expires_at: nil,
  ]
end

defmodule Mcpd.AccountClaim do
  @moduledoc """
  The address and the password of the person who takes over an account that a program made.
  """

  @type t :: %__MODULE__{
          token: String.t(),
          email: String.t(),
          password: String.t()
        }

  @enforce_keys [:token, :email, :password]
  defstruct [
    token: nil,
    email: nil,
    password: nil,
  ]
end

defmodule Mcpd.TokenRequest do
  @moduledoc """
  A one-time token from a link the daemon sent by email.
  """

  @type t :: %__MODULE__{
          token: String.t()
        }

  @enforce_keys [:token]
  defstruct [
    token: nil,
  ]
end

defmodule Mcpd.PasswordForgotRequest do
  @moduledoc """
  A request for a password reset link.
  """

  @type t :: %__MODULE__{
          email: String.t()
        }

  @enforce_keys [:email]
  defstruct [
    email: nil,
  ]
end

defmodule Mcpd.PasswordResetRequest do
  @moduledoc """
  A new password, with the token from a reset link.
  """

  @type t :: %__MODULE__{
          token: String.t(),
          password: String.t(),
          totp_code: String.t() | nil
        }

  @enforce_keys [:token, :password]
  defstruct [
    token: nil,
    password: nil,
    totp_code: nil,
  ]
end

defmodule Mcpd.PasswordChangeRequest do
  @moduledoc """
  A new password for the logged-in account.
  """

  @type t :: %__MODULE__{
          new_password: String.t(),
          current_password: String.t() | nil
        }

  @enforce_keys [:new_password]
  defstruct [
    new_password: nil,
    current_password: nil,
  ]
end

defmodule Mcpd.EmailChangeRequest do
  @moduledoc """
  A new email address for the logged-in account.
  """

  @type t :: %__MODULE__{
          email: String.t(),
          password: String.t() | nil
        }

  @enforce_keys [:email]
  defstruct [
    email: nil,
    password: nil,
  ]
end

defmodule Mcpd.AccountDeleteRequest do
  @moduledoc """
  Confirmation for deleting the logged-in account.
  """

  @type t :: %__MODULE__{
          password: String.t() | nil,
          totp_code: String.t() | nil
        }

  defstruct [
    password: nil,
    totp_code: nil,
  ]
end

defmodule Mcpd.AccountDeletion do
  @moduledoc """
  What deleting an account removed.
  """

  @type t :: %__MODULE__{
          orgs_deleted: non_neg_integer(),
          projects_erased: [String.t()]
        }

  @enforce_keys [:orgs_deleted, :projects_erased]
  defstruct [
    orgs_deleted: nil,
    projects_erased: [],
  ]
end

defmodule Mcpd.SessionInfo do
  @moduledoc """
  One live session of the logged-in account. The token is not part of it.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          created_at: DateTime.t(),
          expires_at: DateTime.t(),
          current: boolean(),
          via: String.t(),
          org_id: String.t() | nil,
          user_agent: String.t() | nil,
          address: String.t() | nil
        }

  @enforce_keys [:id, :created_at, :expires_at, :current, :via]
  defstruct [
    id: nil,
    created_at: nil,
    expires_at: nil,
    current: nil,
    via: nil,
    org_id: nil,
    user_agent: nil,
    address: nil,
  ]
end

defmodule Mcpd.TotpSetup do
  @moduledoc """
  A new authenticator secret, not yet in use. Confirm it with a code to turn two-step log-in on.
  """

  @type t :: %__MODULE__{
          secret: String.t(),
          otpauth_uri: String.t(),
          qr_svg: String.t()
        }

  @enforce_keys [:secret, :otpauth_uri, :qr_svg]
  defstruct [
    secret: nil,
    otpauth_uri: nil,
    qr_svg: nil,
  ]
end

defmodule Mcpd.TotpCodeRequest do
  @moduledoc """
  A code from an authenticator app.
  """

  @type t :: %__MODULE__{
          code: String.t()
        }

  @enforce_keys [:code]
  defstruct [
    code: nil,
  ]
end

defmodule Mcpd.TotpEnabled do
  @moduledoc """
  Two-step log-in is on.
  """

  @type t :: %__MODULE__{
          recovery_codes: [String.t()]
        }

  @enforce_keys [:recovery_codes]
  defstruct [
    recovery_codes: [],
  ]
end

defmodule Mcpd.TotpDisableRequest do
  @moduledoc """
  Confirmation for turning two-step log-in off.
  """

  @type t :: %__MODULE__{
          code: String.t(),
          password: String.t() | nil
        }

  @enforce_keys [:code]
  defstruct [
    code: nil,
    password: nil,
  ]
end

defmodule Mcpd.Org do
  @moduledoc """
  An organisation: the owner of projects, members and single sign-on settings.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          name: String.t(),
          role: Mcpd.OrgRole.t(),
          created_at: DateTime.t(),
          members: non_neg_integer(),
          projects: non_neg_integer(),
          managed_by_config: boolean(),
          quota_per_minute: non_neg_integer() | nil,
          retention_days: non_neg_integer() | nil
        }

  @enforce_keys [:id, :name, :role, :created_at, :members, :projects, :managed_by_config]
  defstruct [
    id: nil,
    name: nil,
    role: nil,
    created_at: nil,
    members: nil,
    projects: nil,
    managed_by_config: nil,
    quota_per_minute: nil,
    retention_days: nil,
  ]
end

defmodule Mcpd.CreateOrgRequest do
  @moduledoc """
  A new organisation.
  """

  @type t :: %__MODULE__{
          name: String.t()
        }

  @enforce_keys [:name]
  defstruct [
    name: nil,
  ]
end

defmodule Mcpd.UpdateOrgRequest do
  @moduledoc """
  Changes to an organisation. A field left out keeps its value.
  """

  @type t :: %__MODULE__{
          name: String.t() | nil,
          quota_per_minute: non_neg_integer() | nil,
          retention_days: non_neg_integer() | nil
        }

  defstruct [
    name: nil,
    quota_per_minute: nil,
    retention_days: nil,
  ]
end

defmodule Mcpd.OrgDeletion do
  @moduledoc """
  What deleting an organisation removed.
  """

  @type t :: %__MODULE__{
          projects_erased: [String.t()]
        }

  @enforce_keys [:projects_erased]
  defstruct [
    projects_erased: [],
  ]
end

defmodule Mcpd.ProjectRoleGrant do
  @moduledoc """
  A role on one project.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          role: Mcpd.ProjectRole.t()
        }

  @enforce_keys [:project, :role]
  defstruct [
    project: nil,
    role: nil,
  ]
end

defmodule Mcpd.OrgMember do
  @moduledoc """
  One member of an organisation.
  """

  @type t :: %__MODULE__{
          account_id: String.t(),
          email: String.t(),
          role: Mcpd.OrgRole.t(),
          via: String.t(),
          joined_at: DateTime.t(),
          project_roles: [Mcpd.ProjectRoleGrant.t()],
          managed: boolean(),
          totp_enabled: boolean()
        }

  @enforce_keys [:account_id, :email, :role, :via, :joined_at, :project_roles, :managed, :totp_enabled]
  defstruct [
    account_id: nil,
    email: nil,
    role: nil,
    via: nil,
    joined_at: nil,
    project_roles: [],
    managed: nil,
    totp_enabled: nil,
  ]
end

defmodule Mcpd.UpdateMemberRequest do
  @moduledoc """
  A new role for a member.
  """

  @type t :: %__MODULE__{
          role: Mcpd.OrgRole.t()
        }

  @enforce_keys [:role]
  defstruct [
    role: nil,
  ]
end

defmodule Mcpd.SetProjectRoleRequest do
  @moduledoc """
  A role for a member on one project.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          role: Mcpd.ProjectRole.t() | nil
        }

  @enforce_keys [:project]
  defstruct [
    project: nil,
    role: nil,
  ]
end

defmodule Mcpd.OrgInvite do
  @moduledoc """
  An invitation not yet accepted. The token is not part of it.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          email: String.t(),
          role: Mcpd.OrgRole.t(),
          project_roles: [Mcpd.ProjectRoleGrant.t()],
          created_at: DateTime.t(),
          expires_at: DateTime.t(),
          invited_by: String.t() | nil
        }

  @enforce_keys [:id, :email, :role, :project_roles, :created_at, :expires_at]
  defstruct [
    id: nil,
    email: nil,
    role: nil,
    project_roles: [],
    created_at: nil,
    expires_at: nil,
    invited_by: nil,
  ]
end

defmodule Mcpd.CreateInviteRequest do
  @moduledoc """
  An invitation to an organisation.
  """

  @type t :: %__MODULE__{
          email: String.t(),
          role: Mcpd.OrgRole.t(),
          project_roles: [Mcpd.ProjectRoleGrant.t()] | nil
        }

  @enforce_keys [:email, :role]
  defstruct [
    email: nil,
    role: nil,
    project_roles: nil,
  ]
end

defmodule Mcpd.InviteLookup do
  @moduledoc """
  What an invitation offers, read with its token before accepting it.
  """

  @type t :: %__MODULE__{
          org_name: String.t(),
          email: String.t(),
          role: Mcpd.OrgRole.t(),
          account_exists: boolean(),
          expires_at: DateTime.t()
        }

  @enforce_keys [:org_name, :email, :role, :account_exists, :expires_at]
  defstruct [
    org_name: nil,
    email: nil,
    role: nil,
    account_exists: nil,
    expires_at: nil,
  ]
end

defmodule Mcpd.InviteAcceptRequest do
  @moduledoc """
  Acceptance of an invitation.
  """

  @type t :: %__MODULE__{
          token: String.t(),
          password: String.t() | nil
        }

  @enforce_keys [:token]
  defstruct [
    token: nil,
    password: nil,
  ]
end

defmodule Mcpd.InviteAccepted do
  @moduledoc """
  An accepted invitation.
  """

  @type t :: %__MODULE__{
          org: Mcpd.Org.t(),
          session: Mcpd.AccountSession.t() | nil
        }

  @enforce_keys [:org]
  defstruct [
    org: nil,
    session: nil,
  ]
end

defmodule Mcpd.OrgProject do
  @moduledoc """
  A project an organisation owns.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          created_at: DateTime.t(),
          label: String.t() | nil
        }

  @enforce_keys [:project, :created_at]
  defstruct [
    project: nil,
    created_at: nil,
    label: nil,
  ]
end

defmodule Mcpd.CreateProjectRequest do
  @moduledoc """
  A new project in an organisation.
  """

  @type t :: %__MODULE__{
          label: String.t() | nil
        }

  defstruct [
    label: nil,
  ]
end

defmodule Mcpd.OrgUsage do
  @moduledoc """
  How much an organisation is using, against its ceilings. Counted since the daemon started.
  """

  @type t :: %__MODULE__{
          org_id: String.t(),
          admitted_this_minute: non_neg_integer(),
          admitted_total: non_neg_integer(),
          refused_total: non_neg_integer(),
          members: non_neg_integer(),
          projects: non_neg_integer(),
          keys: non_neg_integer(),
          since: DateTime.t(),
          quota_per_minute: non_neg_integer() | nil,
          retention_days: non_neg_integer() | nil
        }

  @enforce_keys [:org_id, :admitted_this_minute, :admitted_total, :refused_total, :members, :projects, :keys, :since]
  defstruct [
    org_id: nil,
    admitted_this_minute: nil,
    admitted_total: nil,
    refused_total: nil,
    members: nil,
    projects: nil,
    keys: nil,
    since: nil,
    quota_per_minute: nil,
    retention_days: nil,
  ]
end

defmodule Mcpd.SsoConfig do
  @moduledoc """
  An organisation's single sign-on settings. The client secret is not part of it.
  """

  @type t :: %__MODULE__{
          provider: Mcpd.SsoProvider.t(),
          client_id: String.t(),
          has_client_secret: boolean(),
          domains: [String.t()],
          enforced: boolean(),
          default_role: Mcpd.OrgRole.t(),
          redirect_url: String.t(),
          managed_by_config: boolean(),
          updated_at: DateTime.t(),
          issuer: String.t() | nil,
          groups_claim: String.t() | nil
        }

  @enforce_keys [:provider, :client_id, :has_client_secret, :domains, :enforced, :default_role, :redirect_url, :managed_by_config, :updated_at]
  defstruct [
    provider: nil,
    client_id: nil,
    has_client_secret: nil,
    domains: [],
    enforced: nil,
    default_role: nil,
    redirect_url: nil,
    managed_by_config: nil,
    updated_at: nil,
    issuer: nil,
    groups_claim: nil,
  ]
end

defmodule Mcpd.PutSsoConfigRequest do
  @moduledoc """
  New single sign-on settings for an organisation.
  """

  @type t :: %__MODULE__{
          provider: Mcpd.SsoProvider.t(),
          client_id: String.t(),
          domains: [String.t()],
          enforced: boolean(),
          default_role: Mcpd.OrgRole.t(),
          issuer: String.t() | nil,
          client_secret: String.t() | nil,
          groups_claim: String.t() | nil
        }

  @enforce_keys [:provider, :client_id, :domains, :enforced, :default_role]
  defstruct [
    provider: nil,
    client_id: nil,
    domains: [],
    enforced: nil,
    default_role: nil,
    issuer: nil,
    client_secret: nil,
    groups_claim: nil,
  ]
end

defmodule Mcpd.GroupRole do
  @moduledoc """
  A group from the identity provider, and the role its members get.
  """

  @type t :: %__MODULE__{
          group: String.t(),
          role: Mcpd.OrgRole.t()
        }

  @enforce_keys [:group, :role]
  defstruct [
    group: nil,
    role: nil,
  ]
end

defmodule Mcpd.ScimTokenInfo do
  @moduledoc """
  Whether an organisation has a SCIM token. The token is not part of it.
  """

  @type t :: %__MODULE__{
          configured: boolean(),
          base_url: String.t(),
          prefix: String.t() | nil,
          created_at: DateTime.t() | nil
        }

  @enforce_keys [:configured, :base_url]
  defstruct [
    configured: nil,
    base_url: nil,
    prefix: nil,
    created_at: nil,
  ]
end

defmodule Mcpd.CreatedScimToken do
  @moduledoc """
  A new SCIM token. This is the only time it is shown, and it replaces any earlier token.
  """

  @type t :: %__MODULE__{
          token: String.t(),
          prefix: String.t(),
          created_at: DateTime.t(),
          base_url: String.t()
        }

  @enforce_keys [:token, :prefix, :created_at, :base_url]
  defstruct [
    token: nil,
    prefix: nil,
    created_at: nil,
    base_url: nil,
  ]
end

defmodule Mcpd.SsoStartRequest do
  @moduledoc """
  Where to start single sign-on. Give one of the two.
  """

  @type t :: %__MODULE__{
          email: String.t() | nil,
          org_id: String.t() | nil
        }

  defstruct [
    email: nil,
    org_id: nil,
  ]
end

defmodule Mcpd.SsoStart do
  @moduledoc """
  Where to send the browser for single sign-on.
  """

  @type t :: %__MODULE__{
          authorize_url: String.t(),
          binding: String.t(),
          org_name: String.t()
        }

  @enforce_keys [:authorize_url, :binding, :org_name]
  defstruct [
    authorize_url: nil,
    binding: nil,
    org_name: nil,
  ]
end

defmodule Mcpd.SsoCallbackRequest do
  @moduledoc """
  What the provider sent back to the redirect URL.
  """

  @type t :: %__MODULE__{
          state: String.t(),
          code: String.t(),
          binding: String.t()
        }

  @enforce_keys [:state, :code, :binding]
  defstruct [
    state: nil,
    code: nil,
    binding: nil,
  ]
end

defmodule Mcpd.PromptPart do
  @moduledoc """
  A prompt whose text is part of another one, and the version that was used.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          label: String.t(),
          version: non_neg_integer()
        }

  @enforce_keys [:name, :label, :version]
  defstruct [
    name: nil,
    label: nil,
    version: nil,
  ]
end

defmodule Mcpd.CreatePromptRequest do
  @moduledoc """
  A new version of a prompt. Posting a body identical to the latest version stores nothing new and returns that version, so a deploy that posts its prompts on every start is a no-op when nothing changed.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          kind: Mcpd.PromptKind.t() | nil,
          template: String.t() | nil,
          messages: term() | nil,
          config: term() | nil,
          note: String.t() | nil,
          labels: [String.t()] | nil
        }

  @enforce_keys [:name]
  defstruct [
    name: nil,
    kind: nil,
    template: nil,
    messages: nil,
    config: nil,
    note: nil,
    labels: nil,
  ]
end

defmodule Mcpd.PromptLabelRequest do
  @moduledoc """
  Which version a label should point at.
  """

  @type t :: %__MODULE__{
          version: non_neg_integer()
        }

  @enforce_keys [:version]
  defstruct [
    version: nil,
  ]
end

defmodule Mcpd.PromptVersionsResponse do
  @moduledoc """
  Every version of one prompt, newest first.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          versions: [Mcpd.Prompt.t()]
        }

  @enforce_keys [:name, :versions]
  defstruct [
    name: nil,
    versions: [],
  ]
end

defmodule Mcpd.RunPromptRequest do
  @moduledoc """
  Which version of a prompt to try, and on what.
  """

  @type t :: %__MODULE__{
          label: String.t() | nil,
          version: non_neg_integer() | nil,
          variables: term() | nil,
          dataset_id: String.t() | nil,
          item_id: String.t() | nil,
          config: term() | nil
        }

  defstruct [
    label: nil,
    version: nil,
    variables: nil,
    dataset_id: nil,
    item_id: nil,
    config: nil,
  ]
end

defmodule Mcpd.PromptRun do
  @moduledoc """
  One call of the playground: what was sent, what came back and what it cost.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          version: non_neg_integer(),
          model: String.t(),
          messages: term(),
          latency_ms: non_neg_integer(),
          output: String.t() | nil,
          message: term() | nil,
          finish_reason: String.t() | nil,
          usage: Mcpd.TokenUsage.t() | nil,
          cost: Mcpd.Cost.t() | nil,
          error: String.t() | nil,
          trace_id: String.t() | nil
        }

  @enforce_keys [:name, :version, :model, :messages, :latency_ms]
  defstruct [
    name: nil,
    version: nil,
    model: nil,
    messages: nil,
    latency_ms: nil,
    output: nil,
    message: nil,
    finish_reason: nil,
    usage: nil,
    cost: nil,
    error: nil,
    trace_id: nil,
  ]
end

defmodule Mcpd.CreateScorerDefinitionRequest do
  @moduledoc """
  A new version of a scorer definition. A body identical to the latest version is not stored again.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          kind: Mcpd.ScorerDefinitionKind.t(),
          description: String.t(),
          direction: Mcpd.ScoreDirection.t() | nil,
          prompt: String.t() | nil,
          rubric: [Mcpd.RubricCriterion.t()] | nil,
          scope: Mcpd.ScorerScope.t() | nil,
          builtin: String.t() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          note: String.t() | nil
        }

  @enforce_keys [:id, :kind, :description]
  defstruct [
    id: nil,
    kind: nil,
    description: nil,
    direction: nil,
    prompt: nil,
    rubric: nil,
    scope: nil,
    builtin: nil,
    config: nil,
    note: nil,
  ]
end

defmodule Mcpd.ScorerDefinitionVersions do
  @moduledoc """
  Every version of one scorer definition, newest first.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          versions: [Mcpd.ScorerDefinition.t()]
        }

  @enforce_keys [:id, :versions]
  defstruct [
    id: nil,
    versions: [],
  ]
end

defmodule Mcpd.CreateEvaluationRuleRequest do
  @moduledoc """
  A new version of a live scoring rule. Posting the same body as the latest version stores nothing new.
  """

  @type t :: %__MODULE__{
          id: String.t(),
          scorers: [String.t()],
          enabled: boolean() | nil,
          sample_rate: float() | nil,
          name: String.t() | nil,
          kind: Mcpd.SpanKind.t() | nil,
          environment: String.t() | nil,
          tags: [String.t()] | nil,
          status: Mcpd.SpanStatus.t() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          span: Mcpd.StepFilter.t() | nil,
          max_judged_per_minute: non_neg_integer() | nil,
          note: String.t() | nil
        }

  @enforce_keys [:id, :scorers]
  defstruct [
    id: nil,
    scorers: [],
    enabled: nil,
    sample_rate: nil,
    name: nil,
    kind: nil,
    environment: nil,
    tags: nil,
    status: nil,
    config: nil,
    span: nil,
    max_judged_per_minute: nil,
    note: nil,
  ]
end

defmodule Mcpd.TrajectoryStep do
  @moduledoc """
  One action an agent took: a tool call, a model generation or a handoff, in the order they started.
  """

  @type t :: %__MODULE__{
          index: non_neg_integer(),
          span_id: String.t(),
          kind: Mcpd.SpanKind.t(),
          name: String.t(),
          status: Mcpd.SpanStatus.t(),
          start_offset_ms: float(),
          duration_ms: float() | nil,
          model: String.t() | nil,
          input_preview: String.t() | nil,
          output_preview: String.t() | nil,
          tokens: non_neg_integer() | nil
        }

  @enforce_keys [:index, :span_id, :kind, :name, :status, :start_offset_ms]
  defstruct [
    index: nil,
    span_id: nil,
    kind: nil,
    name: nil,
    status: nil,
    start_offset_ms: nil,
    duration_ms: nil,
    model: nil,
    input_preview: nil,
    output_preview: nil,
    tokens: nil,
  ]
end

defmodule Mcpd.Trajectory do
  @moduledoc """
  A run read as the sequence of actions its agent took. This is what a trajectory is scored on: which tools were called, in what order, how many steps it took, and whether it ended with an answer.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          steps: [Mcpd.TrajectoryStep.t()],
          tool_sequence: [String.t()],
          step_count: non_neg_integer(),
          tool_count: non_neg_integer(),
          error_count: non_neg_integer(),
          goal_reached: boolean(),
          final_output_preview: String.t() | nil
        }

  @enforce_keys [:trace_id, :steps, :tool_sequence, :step_count, :tool_count, :error_count, :goal_reached]
  defstruct [
    trace_id: nil,
    steps: [],
    tool_sequence: [],
    step_count: nil,
    tool_count: nil,
    error_count: nil,
    goal_reached: nil,
    final_output_preview: nil,
  ]
end

defmodule Mcpd.ExperimentScoreRequest do
  @moduledoc """
  Which scorers to run over every run recorded under an experiment.
  """

  @type t :: %__MODULE__{
          scorers: [String.t()],
          dry_run: boolean(),
          config: Mcpd.ScorerConfig.t() | nil,
          cursor: String.t() | nil
        }

  @enforce_keys [:scorers]
  defstruct [
    scorers: [],
    dry_run: false,
    config: nil,
    cursor: nil,
  ]
end

defmodule Mcpd.ExperimentItemResult do
  @moduledoc """
  One case of an experiment: the run that answered it and how each scorer marked it.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          status: Mcpd.SpanStatus.t(),
          scores: term(),
          item_id: String.t() | nil,
          turn: non_neg_integer() | nil,
          thread_id: String.t() | nil,
          duration_ns: non_neg_integer() | nil,
          cost: float() | nil,
          input_preview: String.t() | nil,
          output_preview: String.t() | nil,
          expected: term() | nil
        }

  @enforce_keys [:trace_id, :status, :scores]
  defstruct [
    trace_id: nil,
    status: nil,
    scores: nil,
    item_id: nil,
    turn: nil,
    thread_id: nil,
    duration_ns: nil,
    cost: nil,
    input_preview: nil,
    output_preview: nil,
    expected: nil,
  ]
end

defmodule Mcpd.ScorerSummary do
  @moduledoc """
  One scorer's marks across an experiment.
  """

  @type t :: %__MODULE__{
          scorer_id: String.t(),
          n: non_neg_integer(),
          mean: float(),
          min: float(),
          max: float(),
          direction: Mcpd.ScoreDirection.t(),
          missing: non_neg_integer()
        }

  @enforce_keys [:scorer_id, :n, :mean, :min, :max, :direction]
  defstruct [
    scorer_id: nil,
    n: nil,
    mean: nil,
    min: nil,
    max: nil,
    direction: nil,
    missing: 0,
  ]
end

defmodule Mcpd.ExperimentResults do
  @moduledoc """
  An experiment case by case, with a summary per scorer. Two of these joined on `item_id` are the per-case comparison of two versions.
  """

  @type t :: %__MODULE__{
          experiment_id: String.t(),
          items: [Mcpd.ExperimentItemResult.t()],
          scorers: [Mcpd.ScorerSummary.t()],
          runs: non_neg_integer(),
          failed: non_neg_integer(),
          dataset_version: non_neg_integer() | nil,
          pass_marks: Mcpd.PassMarks.t() | nil,
          verdict: Mcpd.ExperimentVerdict.t() | nil
        }

  @enforce_keys [:experiment_id, :items, :scorers, :runs, :failed]
  defstruct [
    experiment_id: nil,
    items: [],
    scorers: [],
    runs: nil,
    failed: nil,
    dataset_version: nil,
    pass_marks: nil,
    verdict: nil,
  ]
end

defmodule Mcpd.CreateReviewItemRequest do
  @moduledoc """
  A run to queue for review.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          span_id: String.t() | nil,
          feedback_id: String.t() | nil,
          assignee: String.t() | nil,
          note: String.t() | nil
        }

  @enforce_keys [:trace_id]
  defstruct [
    trace_id: nil,
    span_id: nil,
    feedback_id: nil,
    assignee: nil,
    note: nil,
  ]
end

defmodule Mcpd.UpdateReviewItemRequest do
  @moduledoc """
  A change to a review item. Absent fields keep their value.
  """

  @type t :: %__MODULE__{
          status: Mcpd.ReviewStatus.t() | nil,
          assignee: String.t() | nil,
          note: String.t() | nil,
          annotations: term() | nil
        }

  defstruct [
    status: nil,
    assignee: nil,
    note: nil,
    annotations: nil,
  ]
end

defmodule Mcpd.ReviewQueueResponse do
  @moduledoc """
  The review queue, newest first.
  """

  @type t :: %__MODULE__{
          items: [Mcpd.ReviewItem.t()],
          pending: non_neg_integer()
        }

  @enforce_keys [:items, :pending]
  defstruct [
    items: [],
    pending: nil,
  ]
end

defmodule Mcpd.DatasetVersion do
  @moduledoc """
  A frozen copy of a dataset's cases. An experiment that names a version runs against exactly those cases, whatever has been added to the dataset since.
  """

  @type t :: %__MODULE__{
          dataset_id: String.t(),
          version: non_neg_integer(),
          item_count: non_neg_integer(),
          created_at: DateTime.t(),
          note: String.t() | nil,
          created_by: String.t() | nil
        }

  @enforce_keys [:dataset_id, :version, :item_count, :created_at]
  defstruct [
    dataset_id: nil,
    version: nil,
    item_count: nil,
    created_at: nil,
    note: nil,
    created_by: nil,
  ]
end

defmodule Mcpd.CreateDatasetVersionRequest do
  @moduledoc """
  Freeze the dataset's current cases as a new version.
  """

  @type t :: %__MODULE__{
          note: String.t() | nil
        }

  defstruct [
    note: nil,
  ]
end

defmodule Mcpd.BillingPlan do
  @moduledoc """
  What a plan costs and allows. A limit that is absent is no limit.
  """

  @type t :: %__MODULE__{
          id: Mcpd.PlanId.t(),
          name: String.t(),
          project_roles: boolean(),
          sso: boolean(),
          scim: boolean(),
          audit_log: boolean(),
          support: String.t(),
          monthly_cents: non_neg_integer() | nil,
          events_included: non_neg_integer() | nil,
          overage_cents_per_million: non_neg_integer() | nil,
          retention_days: non_neg_integer() | nil,
          seats: non_neg_integer() | nil,
          projects: non_neg_integer() | nil
        }

  @enforce_keys [:id, :name, :project_roles, :sso, :scim, :audit_log, :support]
  defstruct [
    id: nil,
    name: nil,
    project_roles: nil,
    sso: nil,
    scim: nil,
    audit_log: nil,
    support: nil,
    monthly_cents: nil,
    events_included: nil,
    overage_cents_per_million: nil,
    retention_days: nil,
    seats: nil,
    projects: nil,
  ]
end

defmodule Mcpd.OrgBilling do
  @moduledoc """
  An organisation's plan and what it has used in the current period.
  """

  @type t :: %__MODULE__{
          org_id: String.t(),
          plan: Mcpd.BillingPlan.t(),
          plans: [Mcpd.BillingPlan.t()],
          granted: boolean(),
          cancel_at_period_end: boolean(),
          period_start: DateTime.t(),
          period_end: DateTime.t(),
          events_used: non_neg_integer(),
          overage_cents: non_neg_integer(),
          members: non_neg_integer(),
          projects: non_neg_integer(),
          usage_mail: boolean(),
          crypto: boolean(),
          status: String.t() | nil,
          event_limit: non_neg_integer() | nil,
          paid_until: DateTime.t() | nil
        }

  @enforce_keys [:org_id, :plan, :plans, :granted, :cancel_at_period_end, :period_start, :period_end, :events_used, :overage_cents, :members, :projects, :usage_mail, :crypto]
  defstruct [
    org_id: nil,
    plan: nil,
    plans: [],
    granted: nil,
    cancel_at_period_end: nil,
    period_start: nil,
    period_end: nil,
    events_used: nil,
    overage_cents: nil,
    members: nil,
    projects: nil,
    usage_mail: nil,
    crypto: nil,
    status: nil,
    event_limit: nil,
    paid_until: nil,
  ]
end

defmodule Mcpd.CheckoutRequest do
  @moduledoc """
  Which plan to buy.
  """

  @type t :: %__MODULE__{
          plan: Mcpd.PlanId.t()
        }

  @enforce_keys [:plan]
  defstruct [
    plan: nil,
  ]
end

defmodule Mcpd.CryptoCheckoutRequest do
  @moduledoc """
  Which plan to buy with one crypto payment, and for how long.
  """

  @type t :: %__MODULE__{
          plan: Mcpd.PlanId.t(),
          months: non_neg_integer()
        }

  @enforce_keys [:plan, :months]
  defstruct [
    plan: nil,
    months: nil,
  ]
end

defmodule Mcpd.BillingLink do
  @moduledoc """
  A payment page to open.
  """

  @type t :: %__MODULE__{
          url: String.t()
        }

  @enforce_keys [:url]
  defstruct [
    url: nil,
  ]
end

defmodule Mcpd.UpdateBillingRequest do
  @moduledoc """
  Billing settings an owner can change. An absent field is left as it is.
  """

  @type t :: %__MODULE__{
          event_limit: non_neg_integer() | nil,
          usage_mail: boolean() | nil
        }

  defstruct [
    event_limit: nil,
    usage_mail: nil,
  ]
end

defmodule Mcpd.DatasetTurn do
  @moduledoc """
  One turn of a multi-turn case: what the user says, and what the answer to it should be.
  """

  @type t :: %__MODULE__{
          input: term(),
          expected: term() | nil,
          scorers: [String.t()] | nil
        }

  @enforce_keys [:input]
  defstruct [
    input: nil,
    expected: nil,
    scorers: nil,
  ]
end

defmodule Mcpd.ToolMock do
  @moduledoc """
  A recorded answer for one tool, so a case runs with no real side effect. An SDK's experiment runner answers from these and refuses a tool the case does not declare.
  """

  @type t :: %__MODULE__{
          tool: String.t(),
          input: term() | nil,
          output: term() | nil,
          error: String.t() | nil
        }

  @enforce_keys [:tool]
  defstruct [
    tool: nil,
    input: nil,
    output: nil,
    error: nil,
  ]
end

defmodule Mcpd.ScoreThreshold do
  @moduledoc """
  The limits a scorer's mean has to stay inside. Name at least one of them.
  """

  @type t :: %__MODULE__{
          scorer_id: String.t(),
          min: float() | nil,
          max: float() | nil
        }

  @enforce_keys [:scorer_id]
  defstruct [
    scorer_id: nil,
    min: nil,
    max: nil,
  ]
end

defmodule Mcpd.PassMarks do
  @moduledoc """
  What an experiment has to reach to be good enough, decided from its own scores with no baseline.
  """

  @type t :: %__MODULE__{
          gates: [String.t()],
          thresholds: [Mcpd.ScoreThreshold.t()]
        }

  @enforce_keys [:gates, :thresholds]
  defstruct [
    gates: [],
    thresholds: [],
  ]
end

defmodule Mcpd.PassMarkResult do
  @moduledoc """
  How one pass mark came out.
  """

  @type t :: %__MODULE__{
          scorer_id: String.t(),
          kind: Mcpd.PassMarkKind.t(),
          passed: boolean(),
          n: non_neg_integer(),
          missing: non_neg_integer(),
          reason: String.t(),
          min: float() | nil,
          max: float() | nil,
          mean: float() | nil
        }

  @enforce_keys [:scorer_id, :kind, :passed, :n, :missing, :reason]
  defstruct [
    scorer_id: nil,
    kind: nil,
    passed: nil,
    n: nil,
    missing: nil,
    reason: nil,
    min: nil,
    max: nil,
    mean: nil,
  ]
end

defmodule Mcpd.ExperimentVerdict do
  @moduledoc """
  Whether an experiment reached its pass marks.
  """

  @type t :: %__MODULE__{
          status: Mcpd.VerdictStatus.t(),
          marks: [Mcpd.PassMarkResult.t()],
          decided_at: DateTime.t()
        }

  @enforce_keys [:status, :marks, :decided_at]
  defstruct [
    status: nil,
    marks: [],
    decided_at: nil,
  ]
end

defmodule Mcpd.ExperimentWorkflow do
  @moduledoc """
  The workflow definition an experiment runs its cases through.
  """

  @type t :: %__MODULE__{
          definition_id: String.t(),
          version: non_neg_integer(),
          concurrency: non_neg_integer()
        }

  @enforce_keys [:definition_id, :version, :concurrency]
  defstruct [
    definition_id: nil,
    version: nil,
    concurrency: nil,
  ]
end

defmodule Mcpd.UpdateDatasetRequest do
  @moduledoc """
  A change to a dataset. Absent fields keep their value.
  """

  @type t :: %__MODULE__{
          name: String.t() | nil,
          description: String.t() | nil,
          input_schema: term() | nil,
          expected_schema: term() | nil
        }

  defstruct [
    name: nil,
    description: nil,
    input_schema: nil,
    expected_schema: nil,
  ]
end

defmodule Mcpd.UpdateDatasetItemRequest do
  @moduledoc """
  A change to one case. Absent fields keep their value, and `null` removes one.
  """

  @type t :: %__MODULE__{
          input: term() | nil,
          expected: term() | nil,
          metadata: term() | nil,
          turns: [Mcpd.DatasetTurn.t()] | nil,
          tool_mocks: [Mcpd.ToolMock.t()] | nil,
          scorers: [String.t()] | nil
        }

  defstruct [
    input: nil,
    expected: nil,
    metadata: nil,
    turns: nil,
    tool_mocks: nil,
    scorers: nil,
  ]
end

defmodule Mcpd.DatasetItemChange do
  @moduledoc """
  One change to a dataset case, with the case as it stood after it.
  """

  @type t :: %__MODULE__{
          change_id: String.t(),
          dataset_id: String.t(),
          item_id: String.t(),
          change: Mcpd.DatasetItemChangeKind.t(),
          item: Mcpd.DatasetItem.t(),
          changed_at: DateTime.t(),
          changed_by: String.t() | nil
        }

  @enforce_keys [:change_id, :dataset_id, :item_id, :change, :item, :changed_at]
  defstruct [
    change_id: nil,
    dataset_id: nil,
    item_id: nil,
    change: nil,
    item: nil,
    changed_at: nil,
    changed_by: nil,
  ]
end

defmodule Mcpd.ImportMapping do
  @moduledoc """
  Which columns of an imported file fill which part of a case. A name is a CSV column, or a top-level key of a JSON line.
  """

  @type t :: %__MODULE__{
          input: [String.t()],
          expected: [String.t()],
          metadata: [String.t()],
          item_id: String.t() | nil
        }

  @enforce_keys [:input, :expected, :metadata]
  defstruct [
    input: [],
    expected: [],
    metadata: [],
    item_id: nil,
  ]
end

defmodule Mcpd.ImportDatasetRequest do
  @moduledoc """
  A file to import into a dataset.
  """

  @type t :: %__MODULE__{
          format: Mcpd.ImportFormat.t(),
          content: String.t(),
          dry_run: boolean(),
          mapping: Mcpd.ImportMapping.t() | nil
        }

  @enforce_keys [:format, :content]
  defstruct [
    format: nil,
    content: nil,
    dry_run: false,
    mapping: nil,
  ]
end

defmodule Mcpd.ImportError do
  @moduledoc """
  One row of an imported file that cannot be stored.
  """

  @type t :: %__MODULE__{
          line: non_neg_integer(),
          message: String.t()
        }

  @enforce_keys [:line, :message]
  defstruct [
    line: nil,
    message: nil,
  ]
end

defmodule Mcpd.ImportDatasetResult do
  @moduledoc """
  What an import did, or would do for a dry run.
  """

  @type t :: %__MODULE__{
          rows: non_neg_integer(),
          imported: non_neg_integer(),
          columns: [String.t()],
          sample: [Mcpd.DatasetItem.t()],
          errors: [Mcpd.ImportError.t()]
        }

  @enforce_keys [:rows, :imported, :columns, :sample, :errors]
  defstruct [
    rows: nil,
    imported: nil,
    columns: [],
    sample: [],
    errors: [],
  ]
end

defmodule Mcpd.DatasetItemDiff do
  @moduledoc """
  One case that differs between two versions of a dataset.
  """

  @type t :: %__MODULE__{
          item_id: String.t(),
          before: Mcpd.DatasetItem.t(),
          after: Mcpd.DatasetItem.t()
        }

  @enforce_keys [:item_id, :before, :after]
  defstruct [
    item_id: nil,
    before: nil,
    after: nil,
  ]
end

defmodule Mcpd.DatasetDiff do
  @moduledoc """
  What changed between two versions of a dataset.
  """

  @type t :: %__MODULE__{
          dataset_id: String.t(),
          from: non_neg_integer(),
          added: [Mcpd.DatasetItem.t()],
          removed: [Mcpd.DatasetItem.t()],
          changed: [Mcpd.DatasetItemDiff.t()],
          unchanged: non_neg_integer(),
          to: non_neg_integer() | nil
        }

  @enforce_keys [:dataset_id, :from, :added, :removed, :changed, :unchanged]
  defstruct [
    dataset_id: nil,
    from: nil,
    added: [],
    removed: [],
    changed: [],
    unchanged: nil,
    to: nil,
  ]
end

defmodule Mcpd.ExperimentVerdictRequest do
  @moduledoc """
  What to hold an experiment to.
  """

  @type t :: %__MODULE__{
          pass_marks: Mcpd.PassMarks.t() | nil
        }

  defstruct [
    pass_marks: nil,
  ]
end

defmodule Mcpd.UpdateExperimentRequest do
  @moduledoc """
  A change to an experiment. Absent fields keep their value.
  """

  @type t :: %__MODULE__{
          name: String.t() | nil,
          baseline_id: String.t() | nil,
          metadata: term() | nil,
          pass_marks: Mcpd.PassMarks.t() | nil,
          status: Mcpd.ExperimentStatus.t() | nil
        }

  defstruct [
    name: nil,
    baseline_id: nil,
    metadata: nil,
    pass_marks: nil,
    status: nil,
  ]
end

defmodule Mcpd.RunExperimentRequest do
  @moduledoc """
  Run every case of a dataset through a workflow definition.
  """

  @type t :: %__MODULE__{
          dataset_id: String.t(),
          definition_id: String.t(),
          scorers: [String.t()],
          project: String.t() | nil,
          name: String.t() | nil,
          dataset_version: non_neg_integer() | nil,
          definition_version: non_neg_integer() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          pass_marks: Mcpd.PassMarks.t() | nil,
          baseline_id: String.t() | nil,
          concurrency: non_neg_integer() | nil,
          metadata: term() | nil
        }

  @enforce_keys [:dataset_id, :definition_id, :scorers]
  defstruct [
    dataset_id: nil,
    definition_id: nil,
    scorers: [],
    project: nil,
    name: nil,
    dataset_version: nil,
    definition_version: nil,
    config: nil,
    pass_marks: nil,
    baseline_id: nil,
    concurrency: nil,
    metadata: nil,
  ]
end

defmodule Mcpd.RubricCriterion do
  @moduledoc """
  One thing a rubric asks of an answer.
  """

  @type t :: %__MODULE__{
          text: String.t(),
          required: boolean(),
          weight: float()
        }

  @enforce_keys [:text]
  defstruct [
    text: nil,
    required: false,
    weight: 1.0,
  ]
end

defmodule Mcpd.StepFilter do
  @moduledoc """
  Which steps of a run to score, instead of the run as a whole. Name a kind, a name or both.
  """

  @type t :: %__MODULE__{
          kind: Mcpd.SpanKind.t() | nil,
          name: String.t() | nil
        }

  defstruct [
    kind: nil,
    name: nil,
  ]
end

defmodule Mcpd.ThreadScoreRequest do
  @moduledoc """
  Which scorers to run over a conversation.
  """

  @type t :: %__MODULE__{
          scorers: [String.t()],
          dry_run: boolean(),
          config: Mcpd.ScorerConfig.t() | nil
        }

  @enforce_keys [:scorers]
  defstruct [
    scorers: [],
    dry_run: false,
    config: nil,
  ]
end

defmodule Mcpd.ModelSettings do
  @moduledoc """
  The model a project's judged scorers and playground call. The API key is written and never returned.
  """

  @type t :: %__MODULE__{
          source: Mcpd.ModelSettingsSource.t(),
          has_api_key: boolean(),
          base_url: String.t() | nil,
          model: String.t() | nil,
          timeout_seconds: non_neg_integer() | nil,
          version: non_neg_integer() | nil,
          updated_at: DateTime.t() | nil
        }

  @enforce_keys [:source, :has_api_key]
  defstruct [
    source: nil,
    has_api_key: nil,
    base_url: nil,
    model: nil,
    timeout_seconds: nil,
    version: nil,
    updated_at: nil,
  ]
end

defmodule Mcpd.PutModelSettingsRequest do
  @moduledoc """
  The project's model settings, whole. They replace the daemon's for this project.
  """

  @type t :: %__MODULE__{
          base_url: String.t(),
          model: String.t(),
          api_key: String.t() | nil,
          timeout_seconds: non_neg_integer() | nil,
          version: non_neg_integer() | nil
        }

  @enforce_keys [:base_url, :model]
  defstruct [
    base_url: nil,
    model: nil,
    api_key: nil,
    timeout_seconds: nil,
    version: nil,
  ]
end

defmodule Mcpd.ModelTest do
  @moduledoc """
  What one short call to the model answered.
  """

  @type t :: %__MODULE__{
          ok: boolean(),
          detail: String.t(),
          latency_ms: non_neg_integer()
        }

  @enforce_keys [:ok, :detail, :latency_ms]
  defstruct [
    ok: nil,
    detail: nil,
    latency_ms: nil,
  ]
end

defmodule Mcpd.AnnotationField do
  @moduledoc """
  One question a project asks its reviewers.
  """

  @type t :: %__MODULE__{
          name: String.t(),
          kind: Mcpd.AnnotationFieldKind.t(),
          options: [String.t()],
          required: boolean(),
          description: String.t() | nil,
          min: float() | nil,
          max: float() | nil
        }

  @enforce_keys [:name, :kind, :options]
  defstruct [
    name: nil,
    kind: nil,
    options: [],
    required: false,
    description: nil,
    min: nil,
    max: nil,
  ]
end

defmodule Mcpd.AnnotationFields do
  @moduledoc """
  A project's annotation fields, in the order a reviewer sees them.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          version: non_neg_integer(),
          fields: [Mcpd.AnnotationField.t()],
          updated_by: String.t() | nil,
          updated_at: DateTime.t() | nil
        }

  @enforce_keys [:project, :version, :fields]
  defstruct [
    project: nil,
    version: nil,
    fields: [],
    updated_by: nil,
    updated_at: nil,
  ]
end

defmodule Mcpd.UpdateAnnotationFieldsRequest do
  @moduledoc """
  A project's annotation fields, whole. A field left out is removed, and the answers already given to it stay.
  """

  @type t :: %__MODULE__{
          fields: [Mcpd.AnnotationField.t()],
          version: non_neg_integer() | nil
        }

  @enforce_keys [:fields]
  defstruct [
    fields: [],
    version: nil,
  ]
end

defmodule Mcpd.Span do
  @moduledoc """
  One unit of work. Spans are the backbone of mcpd: logs, metrics, scores and feedback all hang off a span or a trace.

  Stored in the `spans` table.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          span_id: String.t(),
          name: String.t(),
          kind: Mcpd.SpanKind.t(),
          status: Mcpd.SpanStatus.t(),
          start_time: DateTime.t(),
          is_root: boolean(),
          is_event: boolean(),
          correlation: Mcpd.Correlation.t(),
          received_at: DateTime.t(),
          parent_span_id: String.t() | nil,
          external_parent_span_id: String.t() | nil,
          end_time: DateTime.t() | nil,
          duration_ns: non_neg_integer() | nil,
          entity_kind: Mcpd.EntityKind.t() | nil,
          entity_id: String.t() | nil,
          entity_name: String.t() | nil,
          input: term() | nil,
          output: term() | nil,
          attributes: term() | nil,
          metadata: term() | nil,
          usage: Mcpd.TokenUsage.t() | nil,
          cost: Mcpd.Cost.t() | nil,
          model_parameters: Mcpd.ModelParameters.t() | nil,
          time_to_first_token_ms: float() | nil,
          finish_reason: String.t() | nil,
          outcome: Mcpd.SpanOutcome.t() | nil,
          tool_version: String.t() | nil,
          mcp_server: String.t() | nil,
          error: Mcpd.SpanError.t() | nil,
          links: [Mcpd.SpanLink.t()] | nil,
          tags: [String.t()] | nil,
          model: String.t() | nil,
          provider: String.t() | nil,
          ingest_key: String.t() | nil
        }

  @enforce_keys [:trace_id, :span_id, :name, :kind, :status, :start_time, :is_root, :is_event, :correlation, :received_at]
  defstruct [
    trace_id: nil,
    span_id: nil,
    name: nil,
    kind: nil,
    status: nil,
    start_time: nil,
    is_root: nil,
    is_event: nil,
    correlation: nil,
    received_at: nil,
    parent_span_id: nil,
    external_parent_span_id: nil,
    end_time: nil,
    duration_ns: nil,
    entity_kind: nil,
    entity_id: nil,
    entity_name: nil,
    input: nil,
    output: nil,
    attributes: nil,
    metadata: nil,
    usage: nil,
    cost: nil,
    model_parameters: nil,
    time_to_first_token_ms: nil,
    finish_reason: nil,
    outcome: nil,
    tool_version: nil,
    mcp_server: nil,
    error: nil,
    links: nil,
    tags: nil,
    model: nil,
    provider: nil,
    ingest_key: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "spans"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["trace_id", "span_id"]
end

defmodule Mcpd.Trace do
  @moduledoc """
  A whole run, projected from its spans. mcpd materialises this at ingest so the list view is one indexed read rather than an aggregation over every span. One per project and trace id: a trace id crosses service boundaries, so two projects that call each other each hold their own run under it, built from their own spans.

  Stored in the `traces` table.
  """

  @type t :: %__MODULE__{
          trace_id: String.t(),
          name: String.t(),
          kind: Mcpd.SpanKind.t(),
          status: Mcpd.SpanStatus.t(),
          start_time: DateTime.t(),
          span_count: non_neg_integer(),
          error_count: non_neg_integer(),
          model_count: non_neg_integer(),
          tool_count: non_neg_integer(),
          correlation: Mcpd.Correlation.t(),
          is_complete: boolean(),
          received_at: DateTime.t(),
          blocked_count: non_neg_integer(),
          root_span_id: String.t() | nil,
          end_time: DateTime.t() | nil,
          duration_ns: non_neg_integer() | nil,
          outcome: Mcpd.SpanOutcome.t() | nil,
          usage: Mcpd.TokenUsage.t() | nil,
          cost: Mcpd.Cost.t() | nil,
          input_preview: String.t() | nil,
          output_preview: String.t() | nil,
          tags: [String.t()] | nil,
          score_summary: term() | nil,
          feedback_summary: term() | nil
        }

  @enforce_keys [:trace_id, :name, :kind, :status, :start_time, :span_count, :error_count, :model_count, :tool_count, :correlation, :is_complete, :received_at]
  defstruct [
    trace_id: nil,
    name: nil,
    kind: nil,
    status: nil,
    start_time: nil,
    span_count: nil,
    error_count: nil,
    model_count: nil,
    tool_count: nil,
    correlation: nil,
    is_complete: nil,
    received_at: nil,
    blocked_count: 0,
    root_span_id: nil,
    end_time: nil,
    duration_ns: nil,
    outcome: nil,
    usage: nil,
    cost: nil,
    input_preview: nil,
    output_preview: nil,
    tags: nil,
    score_summary: nil,
    feedback_summary: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "traces"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "trace_id"]
end

defmodule Mcpd.LogRecord do
  @moduledoc """
  A structured log line, correlated to the span that produced it. Logs are stored beside traces so 'show me the logs for this run' is one query, not a context switch to another tool.

  Stored in the `logs` table.
  """

  @type t :: %__MODULE__{
          log_id: String.t(),
          timestamp: DateTime.t(),
          level: Mcpd.LogLevel.t(),
          message: String.t(),
          correlation: Mcpd.Correlation.t(),
          received_at: DateTime.t(),
          trace_id: String.t() | nil,
          span_id: String.t() | nil,
          fields: term() | nil,
          logger: String.t() | nil
        }

  @enforce_keys [:log_id, :timestamp, :level, :message, :correlation, :received_at]
  defstruct [
    log_id: nil,
    timestamp: nil,
    level: nil,
    message: nil,
    correlation: nil,
    received_at: nil,
    trace_id: nil,
    span_id: nil,
    fields: nil,
    logger: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "logs"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["log_id"]
end

defmodule Mcpd.MetricPoint do
  @moduledoc """
  One numeric observation. mcpd aggregates these into time buckets on read, and keeps raw points only as long as the raw retention class allows.

  Stored in the `metrics` table.
  """

  @type t :: %__MODULE__{
          metric_id: String.t(),
          name: String.t(),
          kind: Mcpd.MetricKind.t(),
          value: float(),
          timestamp: DateTime.t(),
          correlation: Mcpd.Correlation.t(),
          received_at: DateTime.t(),
          unit: String.t() | nil,
          labels: term() | nil,
          buckets: term() | nil,
          trace_id: String.t() | nil,
          span_id: String.t() | nil
        }

  @enforce_keys [:metric_id, :name, :kind, :value, :timestamp, :correlation, :received_at]
  defstruct [
    metric_id: nil,
    name: nil,
    kind: nil,
    value: nil,
    timestamp: nil,
    correlation: nil,
    received_at: nil,
    unit: nil,
    labels: nil,
    buckets: nil,
    trace_id: nil,
    span_id: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "metrics"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["metric_id"]
end

defmodule Mcpd.Score do
  @moduledoc """
  A machine evaluation of a span or a trace.

  Stored in the `scores` table.
  """

  @type t :: %__MODULE__{
          score_id: String.t(),
          scorer_id: String.t(),
          source: Mcpd.ScoreSource.t(),
          value: float(),
          timestamp: DateTime.t(),
          correlation: Mcpd.Correlation.t(),
          trace_id: String.t() | nil,
          span_id: String.t() | nil,
          scorer_version: String.t() | nil,
          min: float() | nil,
          max: float() | nil,
          label: String.t() | nil,
          reason: String.t() | nil,
          score_trace_id: String.t() | nil,
          cost: Mcpd.Cost.t() | nil,
          metadata: term() | nil
        }

  @enforce_keys [:score_id, :scorer_id, :source, :value, :timestamp, :correlation]
  defstruct [
    score_id: nil,
    scorer_id: nil,
    source: nil,
    value: nil,
    timestamp: nil,
    correlation: nil,
    trace_id: nil,
    span_id: nil,
    scorer_version: nil,
    min: 0.0,
    max: 1.0,
    label: nil,
    reason: nil,
    score_trace_id: nil,
    cost: nil,
    metadata: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "scores"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["score_id"]
end

defmodule Mcpd.Feedback do
  @moduledoc """
  A human evaluation. Kept distinct from `Score` because the two answer different questions and must never be averaged together.

  Stored in the `feedback` table.
  """

  @type t :: %__MODULE__{
          feedback_id: String.t(),
          kind: Mcpd.FeedbackKind.t(),
          value: term(),
          timestamp: DateTime.t(),
          correlation: Mcpd.Correlation.t(),
          trace_id: String.t() | nil,
          span_id: String.t() | nil,
          comment: String.t() | nil,
          author_id: String.t() | nil,
          author_kind: String.t() | nil,
          metadata: term() | nil
        }

  @enforce_keys [:feedback_id, :kind, :value, :timestamp, :correlation]
  defstruct [
    feedback_id: nil,
    kind: nil,
    value: nil,
    timestamp: nil,
    correlation: nil,
    trace_id: nil,
    span_id: nil,
    comment: nil,
    author_id: nil,
    author_kind: nil,
    metadata: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "feedback"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["feedback_id"]
end

defmodule Mcpd.Project do
  @moduledoc """
  The tenancy boundary. Every signal belongs to exactly one project; retention, redaction, sampling, budgets and access are all configured per project.

  Stored in the `projects` table.
  """

  @type t :: %__MODULE__{
          project_id: String.t(),
          name: String.t(),
          created_at: DateTime.t(),
          retention_days: non_neg_integer() | nil,
          sampling: term() | nil,
          redaction: term() | nil,
          budget: term() | nil,
          metadata: term() | nil
        }

  @enforce_keys [:project_id, :name, :created_at]
  defstruct [
    project_id: nil,
    name: nil,
    created_at: nil,
    retention_days: nil,
    sampling: nil,
    redaction: nil,
    budget: nil,
    metadata: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "projects"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project_id"]
end

defmodule Mcpd.Dataset do
  @moduledoc """
  A fixed collection of inputs, with optional expected outputs, that an experiment runs against. Datasets are how a change is proved not to regress.

  Stored in the `datasets` table.
  """

  @type t :: %__MODULE__{
          dataset_id: String.t(),
          name: String.t(),
          item_count: non_neg_integer(),
          created_at: DateTime.t(),
          correlation: Mcpd.Correlation.t(),
          description: String.t() | nil,
          input_schema: term() | nil,
          expected_schema: term() | nil
        }

  @enforce_keys [:dataset_id, :name, :item_count, :created_at, :correlation]
  defstruct [
    dataset_id: nil,
    name: nil,
    item_count: nil,
    created_at: nil,
    correlation: nil,
    description: nil,
    input_schema: nil,
    expected_schema: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "datasets"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["dataset_id"]
end

defmodule Mcpd.DatasetItem do
  @moduledoc """
  One case in a dataset.

  Stored in the `dataset_items` table.
  """

  @type t :: %__MODULE__{
          item_id: String.t(),
          dataset_id: String.t(),
          input: term(),
          expected: term() | nil,
          turns: [Mcpd.DatasetTurn.t()] | nil,
          tool_mocks: [Mcpd.ToolMock.t()] | nil,
          scorers: [String.t()] | nil,
          metadata: term() | nil,
          source_trace_id: String.t() | nil
        }

  @enforce_keys [:item_id, :dataset_id, :input]
  defstruct [
    item_id: nil,
    dataset_id: nil,
    input: nil,
    expected: nil,
    turns: nil,
    tool_mocks: nil,
    scorers: nil,
    metadata: nil,
    source_trace_id: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "dataset_items"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["item_id"]
end

defmodule Mcpd.Experiment do
  @moduledoc """
  One evaluation run of a system against a dataset. Comparing two experiments is how a change is accepted or rejected.

  Stored in the `experiments` table.
  """

  @type t :: %__MODULE__{
          experiment_id: String.t(),
          name: String.t(),
          dataset_id: String.t(),
          status: Mcpd.ExperimentStatus.t(),
          item_count: non_neg_integer(),
          correlation: Mcpd.Correlation.t(),
          dataset_version: non_neg_integer() | nil,
          started_at: DateTime.t() | nil,
          finished_at: DateTime.t() | nil,
          scorers: [String.t()] | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          pass_marks: Mcpd.PassMarks.t() | nil,
          verdict: Mcpd.ExperimentVerdict.t() | nil,
          workflow: Mcpd.ExperimentWorkflow.t() | nil,
          summary: term() | nil,
          baseline_id: String.t() | nil,
          cost: Mcpd.Cost.t() | nil,
          error: String.t() | nil,
          metadata: term() | nil
        }

  @enforce_keys [:experiment_id, :name, :dataset_id, :status, :item_count, :correlation]
  defstruct [
    experiment_id: nil,
    name: nil,
    dataset_id: nil,
    status: nil,
    item_count: nil,
    correlation: nil,
    dataset_version: nil,
    started_at: nil,
    finished_at: nil,
    scorers: nil,
    config: nil,
    pass_marks: nil,
    verdict: nil,
    workflow: nil,
    summary: nil,
    baseline_id: nil,
    cost: nil,
    error: nil,
    metadata: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "experiments"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["experiment_id"]
end

defmodule Mcpd.AuditEvent do
  @moduledoc """
  One recorded attempt to read stored payloads, or to delete them. Written by the handlers that hand prompts and completions back out of mcpd, so the question "who read this run" has an answer. The audit log is not trimmed by the retention pass: a log that deleted itself on the same schedule as the data it describes could not say who read the data that has since gone.

  Stored in the `audit_log` table.
  """

  @type t :: %__MODULE__{
          audit_id: String.t(),
          timestamp: DateTime.t(),
          principal: String.t(),
          subject: String.t(),
          action: String.t(),
          project: String.t(),
          result: Mcpd.AuditResult.t(),
          resource: String.t() | nil
        }

  @enforce_keys [:audit_id, :timestamp, :principal, :subject, :action, :project, :result]
  defstruct [
    audit_id: nil,
    timestamp: nil,
    principal: nil,
    subject: nil,
    action: nil,
    project: nil,
    result: nil,
    resource: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "audit_log"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["audit_id"]
end

defmodule Mcpd.Definition do
  @moduledoc """
  A stored definition. Immutable per version: a run pins the version it started against, and that version never changes underneath it.

  Stored in the `definitions` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          id: String.t(),
          version: non_neg_integer(),
          kind: Mcpd.DefinitionKind.t(),
          body: term(),
          created_at: DateTime.t()
        }

  @enforce_keys [:project, :id, :version, :kind, :body, :created_at]
  defstruct [
    project: nil,
    id: nil,
    version: nil,
    kind: nil,
    body: nil,
    created_at: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "definitions"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "id", "version"]
end

defmodule Mcpd.Run do
  @moduledoc """
  One execution of one definition version. The daemon owns the run between steps: its journal, its deadlines, its waits, its cancel and its trace. Your own process owns everything inside a step.

  Stored in the `runs` table.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          project: String.t(),
          definition_id: String.t(),
          definition_version: non_neg_integer(),
          status: Mcpd.RunStatus.t(),
          cursor: Mcpd.RunCursor.t(),
          correlation: Mcpd.Correlation.t(),
          trace_id: String.t(),
          steps_used: non_neg_integer(),
          cost_usd: float(),
          root_run_id: String.t(),
          depth: non_neg_integer(),
          created_at: DateTime.t(),
          updated_at: DateTime.t(),
          input: term() | nil,
          output: term() | nil,
          state: term() | nil,
          error: String.t() | nil,
          max_steps: non_neg_integer() | nil,
          max_cost_usd: float() | nil,
          deadline_at: DateTime.t() | nil,
          idempotency_key: String.t() | nil,
          schedule_id: String.t() | nil,
          rerun_of: String.t() | nil,
          rerun_from: String.t() | nil,
          priority: integer() | nil,
          concurrency_key: String.t() | nil,
          slot_at: DateTime.t() | nil,
          on_end: Mcpd.OnEndTarget.t() | nil,
          parent_run_id: String.t() | nil,
          parent_step_key: String.t() | nil,
          ended_at: DateTime.t() | nil
        }

  @enforce_keys [:run_id, :project, :definition_id, :definition_version, :status, :cursor, :correlation, :trace_id, :steps_used, :cost_usd, :root_run_id, :depth, :created_at, :updated_at]
  defstruct [
    run_id: nil,
    project: nil,
    definition_id: nil,
    definition_version: nil,
    status: nil,
    cursor: nil,
    correlation: nil,
    trace_id: nil,
    steps_used: nil,
    cost_usd: nil,
    root_run_id: nil,
    depth: nil,
    created_at: nil,
    updated_at: nil,
    input: nil,
    output: nil,
    state: nil,
    error: nil,
    max_steps: nil,
    max_cost_usd: nil,
    deadline_at: nil,
    idempotency_key: nil,
    schedule_id: nil,
    rerun_of: nil,
    rerun_from: nil,
    priority: nil,
    concurrency_key: nil,
    slot_at: nil,
    on_end: nil,
    parent_run_id: nil,
    parent_step_key: nil,
    ended_at: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "runs"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["run_id"]
end

defmodule Mcpd.StepAttempt do
  @moduledoc """
  One attempt at one step of a run. A run's journal is these rows, append only: a retry is a new row, never a rewrite of the old one.

  Stored in the `step_attempts` table.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          step_key: String.t(),
          attempt: non_neg_integer(),
          kind: Mcpd.StepKind.t(),
          effect: Mcpd.Effect.t(),
          status: Mcpd.AttemptStatus.t(),
          span_id: String.t(),
          created_at: DateTime.t(),
          input: term() | nil,
          output: term() | nil,
          state: term() | nil,
          error: Mcpd.StepError.t() | nil,
          usage: Mcpd.StepUsage.t() | nil,
          cost_usd: float() | nil,
          lease_owner: String.t() | nil,
          lease_until: DateTime.t() | nil,
          started_at: DateTime.t() | nil,
          orphaned_at: DateTime.t() | nil,
          reclaim_until: DateTime.t() | nil,
          attempts_left: non_neg_integer() | nil,
          ended_at: DateTime.t() | nil,
          copied_from: String.t() | nil,
          resume: Mcpd.StepResume.t() | nil
        }

  @enforce_keys [:run_id, :step_key, :attempt, :kind, :effect, :status, :span_id, :created_at]
  defstruct [
    run_id: nil,
    step_key: nil,
    attempt: nil,
    kind: nil,
    effect: nil,
    status: nil,
    span_id: nil,
    created_at: nil,
    input: nil,
    output: nil,
    state: nil,
    error: nil,
    usage: nil,
    cost_usd: nil,
    lease_owner: nil,
    lease_until: nil,
    started_at: nil,
    orphaned_at: nil,
    reclaim_until: nil,
    attempts_left: nil,
    ended_at: nil,
    copied_from: nil,
    resume: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "step_attempts"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["run_id", "step_key", "attempt"]
end

defmodule Mcpd.RunEvent do
  @moduledoc """
  One row of a run's event log. Written in the transaction that made the change it describes, with `seq` allocated from the run header, so a reader that has seen a row has seen every row below it.

  Stored in the `run_events` table.
  """

  @type t :: %__MODULE__{
          run_id: String.t(),
          seq: non_neg_integer(),
          kind: Mcpd.RunEventKind.t(),
          at: DateTime.t(),
          payload: term() | nil
        }

  @enforce_keys [:run_id, :seq, :kind, :at]
  defstruct [
    run_id: nil,
    seq: nil,
    kind: nil,
    at: nil,
    payload: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "run_events"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["run_id", "seq"]
end

defmodule Mcpd.Aspect do
  @moduledoc """
  An axis that traces are described along. An aspect is a definition and not a measurement: it carries the name a note is filed under, the words an operator reads on screen and, where a model writes the sentence, the instruction handed to whatever produces it. Four ship with the daemon as ordinary rows rather than as a list compiled into a client, so there is one source of truth for what exists: goal, what the user wanted; sentiment, the tone they expressed; behaviour, what the agent did about it; and outcome, how the interaction ended. A stored version never changes, so a note recorded a month ago still names the definition it was written against.

  Stored in the `aspects` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          name: String.t(),
          label: String.t(),
          description: String.t(),
          derived: boolean(),
          built_in: boolean(),
          enabled: boolean(),
          sort_order: non_neg_integer(),
          version: non_neg_integer(),
          created_at: DateTime.t(),
          instruction: String.t() | nil
        }

  @enforce_keys [:project, :name, :label, :description, :derived, :built_in, :enabled, :sort_order, :version, :created_at]
  defstruct [
    project: nil,
    name: nil,
    label: nil,
    description: nil,
    derived: nil,
    built_in: nil,
    enabled: nil,
    sort_order: nil,
    version: nil,
    created_at: nil,
    instruction: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "aspects"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "name", "version"]
end

defmodule Mcpd.AspectNote do
  @moduledoc """
  One sentence recorded against one trace along one aspect. A note proves one thing: that this sentence was recorded against that trace by the definition named in `aspect`, at the version in `definition_version`. It does not prove the sentence is true. Nothing here is checked against the trace it describes, so a note is evidence of what a definition said and not evidence of what happened, and the trace is what settles the difference. The daemon also keeps a small sketch of the wording, which is what clustering compares, and that sketch is deliberately not a field on this entity: it is a detail of how the pass is stored, a caller can do nothing with it, and publishing it would fix the hashing where it stands today. The text is payload. It passes through the same redactor as every other signal on the way in, retention sweeps it, and erasing a subject erases it.

  Stored in the `aspect_notes` table.
  """

  @type t :: %__MODULE__{
          note_id: String.t(),
          trace_id: String.t(),
          aspect: String.t(),
          text: String.t(),
          definition_version: non_neg_integer(),
          created_at: DateTime.t(),
          correlation: Mcpd.Correlation.t(),
          model: String.t() | nil
        }

  @enforce_keys [:note_id, :trace_id, :aspect, :text, :definition_version, :created_at, :correlation]
  defstruct [
    note_id: nil,
    trace_id: nil,
    aspect: nil,
    text: nil,
    definition_version: nil,
    created_at: nil,
    correlation: nil,
    model: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "aspect_notes"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["note_id"]
end

defmodule Mcpd.ThemeSnapshot do
  @moduledoc """
  One clustering pass over one entity, covering a moving window of notes. A snapshot is what turns a clustering into a series: every theme belongs to exactly one, and every theme query names one. Windows overlap, so counts from two snapshots must never be added together. A trace whose note falls inside three windows is counted once in each of them, and summing the three counts it three times. Compare snapshots or read one; do not sum them. Reads never recompute either: a pass writes a snapshot on its own timer and every read is a lookup of what it wrote, so refreshing a screen shows the same numbers rather than a fresh clustering.

  Stored in the `theme_snapshots` table.
  """

  @type t :: %__MODULE__{
          snapshot_id: String.t(),
          project: String.t(),
          entity_kind: Mcpd.EntityKind.t(),
          entity_name: String.t(),
          aspects: [String.t()],
          ordinal: non_neg_integer(),
          cutoff_at: DateTime.t(),
          window_from: DateTime.t(),
          window_to: DateTime.t(),
          trace_count: non_neg_integer(),
          note_count: non_neg_integer(),
          capped: boolean()
        }

  @enforce_keys [:snapshot_id, :project, :entity_kind, :entity_name, :aspects, :ordinal, :cutoff_at, :window_from, :window_to, :trace_count, :note_count, :capped]
  defstruct [
    snapshot_id: nil,
    project: nil,
    entity_kind: nil,
    entity_name: nil,
    aspects: [],
    ordinal: nil,
    cutoff_at: nil,
    window_from: nil,
    window_to: nil,
    trace_count: nil,
    note_count: nil,
    capped: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "theme_snapshots"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["snapshot_id"]
end

defmodule Mcpd.Theme do
  @moduledoc """
  A cluster of aspect notes that share their wording, in one snapshot along one aspect. A theme groups aspect notes that share their wording, which is why mcpd needs no model and no embedding to build one. It does not read the sentences, so two notes that mean the same thing in different words land in separate themes, and a theme's label is the note most like the others rather than a summary written for it. The clustering is a pure function of the notes it reads, with no floating-point arithmetic in the comparison, so two replicas of one deployment reading the same notes write the same themes and cannot disagree about where a boundary falls.

  Stored in the `themes` table.
  """

  @type t :: %__MODULE__{
          theme_id: String.t(),
          snapshot_id: String.t(),
          aspect: String.t(),
          entity_kind: Mcpd.EntityKind.t(),
          entity_name: String.t(),
          label: String.t(),
          label_note_id: String.t(),
          label_trace_id: String.t(),
          state: Mcpd.ThemeState.t(),
          note_count: non_neg_integer(),
          trace_count: non_neg_integer(),
          coverage: float()
        }

  @enforce_keys [:theme_id, :snapshot_id, :aspect, :entity_kind, :entity_name, :label, :label_note_id, :label_trace_id, :state, :note_count, :trace_count, :coverage]
  defstruct [
    theme_id: nil,
    snapshot_id: nil,
    aspect: nil,
    entity_kind: nil,
    entity_name: nil,
    label: nil,
    label_note_id: nil,
    label_trace_id: nil,
    state: nil,
    note_count: nil,
    trace_count: nil,
    coverage: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "themes"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["snapshot_id", "aspect", "theme_id"]
end

defmodule Mcpd.Prompt do
  @moduledoc """
  One version of a named prompt. A version never changes once stored: a new body is a new version, and labels such as `production` and `staging` point at the version a caller should use. SDKs fetch a prompt by name and label, render it with variables, and link the spans that used it, so a trace shows which version produced an answer.

  Stored in the `documents` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          name: String.t(),
          version: non_neg_integer(),
          kind: Mcpd.PromptKind.t(),
          variables: [String.t()],
          labels: [String.t()],
          created_at: DateTime.t(),
          template: String.t() | nil,
          messages: term() | nil,
          config: term() | nil,
          parts: [Mcpd.PromptPart.t()] | nil,
          note: String.t() | nil,
          created_by: String.t() | nil
        }

  @enforce_keys [:project, :name, :version, :kind, :variables, :labels, :created_at]
  defstruct [
    project: nil,
    name: nil,
    version: nil,
    kind: nil,
    variables: [],
    labels: [],
    created_at: nil,
    template: nil,
    messages: nil,
    config: nil,
    parts: nil,
    note: nil,
    created_by: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "documents"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "name", "version"]
end

defmodule Mcpd.ScorerDefinition do
  @moduledoc """
  A scorer the project defined: a judge prompt written for this agent, or a code scorer with its settings fixed. Stored as numbered versions; a version never changes. Name it in `scorers` wherever a scorer id is taken, as `id` for the latest version or `id@3` for version 3.

  Stored in the `documents` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          id: String.t(),
          version: non_neg_integer(),
          kind: Mcpd.ScorerDefinitionKind.t(),
          description: String.t(),
          direction: Mcpd.ScoreDirection.t(),
          scope: Mcpd.ScorerScope.t(),
          created_at: DateTime.t(),
          prompt: String.t() | nil,
          rubric: [Mcpd.RubricCriterion.t()] | nil,
          builtin: String.t() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          note: String.t() | nil,
          created_by: String.t() | nil
        }

  @enforce_keys [:project, :id, :version, :kind, :description, :direction, :scope, :created_at]
  defstruct [
    project: nil,
    id: nil,
    version: nil,
    kind: nil,
    description: nil,
    direction: nil,
    scope: nil,
    created_at: nil,
    prompt: nil,
    rubric: nil,
    builtin: nil,
    config: nil,
    note: nil,
    created_by: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "documents"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "id", "version"]
end

defmodule Mcpd.EvaluationRule do
  @moduledoc """
  A rule for live scoring: which finished runs to score, with which scorers, and how many of them. The daemon reads finished runs as they arrive and scores the sampled ones in the background, so a quality drop shows up in minutes rather than at the next offline pass. Scores it writes have source `live`.

  Stored in the `documents` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          id: String.t(),
          version: non_neg_integer(),
          enabled: boolean(),
          scorers: [String.t()],
          sample_rate: float(),
          tags: [String.t()],
          max_judged_per_minute: non_neg_integer(),
          created_at: DateTime.t(),
          name: String.t() | nil,
          kind: Mcpd.SpanKind.t() | nil,
          environment: String.t() | nil,
          status: Mcpd.SpanStatus.t() | nil,
          config: Mcpd.ScorerConfig.t() | nil,
          span: Mcpd.StepFilter.t() | nil,
          note: String.t() | nil,
          created_by: String.t() | nil
        }

  @enforce_keys [:project, :id, :version, :enabled, :scorers, :sample_rate, :tags, :max_judged_per_minute, :created_at]
  defstruct [
    project: nil,
    id: nil,
    version: nil,
    enabled: nil,
    scorers: [],
    sample_rate: nil,
    tags: [],
    max_judged_per_minute: nil,
    created_at: nil,
    name: nil,
    kind: nil,
    environment: nil,
    status: nil,
    config: nil,
    span: nil,
    note: nil,
    created_by: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "documents"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "id", "version"]
end

defmodule Mcpd.ReviewItem do
  @moduledoc """
  A run, or one step of it, queued for a person to review. Queue the runs a low score or a thumbs-down flagged, assign them, and mark each reviewed or dismissed; every change is kept, so the item's history says who decided what and when. Corrections and labels go on the run as feedback.

  Stored in the `documents` table.
  """

  @type t :: %__MODULE__{
          project: String.t(),
          review_id: String.t(),
          version: non_neg_integer(),
          trace_id: String.t(),
          status: Mcpd.ReviewStatus.t(),
          created_at: DateTime.t(),
          updated_at: DateTime.t(),
          span_id: String.t() | nil,
          feedback_id: String.t() | nil,
          assignee: String.t() | nil,
          note: String.t() | nil,
          annotations: term() | nil,
          updated_by: String.t() | nil
        }

  @enforce_keys [:project, :review_id, :version, :trace_id, :status, :created_at, :updated_at]
  defstruct [
    project: nil,
    review_id: nil,
    version: nil,
    trace_id: nil,
    status: nil,
    created_at: nil,
    updated_at: nil,
    span_id: nil,
    feedback_id: nil,
    assignee: nil,
    note: nil,
    annotations: nil,
    updated_by: nil,
  ]

  @doc "The storage table this entity lives in."
  @spec table() :: String.t()
  def table, do: "documents"

  @doc "The primary key, as declared in the spec."
  @spec primary_key() :: [String.t()]
  def primary_key, do: ["project", "review_id", "version"]
end

