# The canonical run, served in Elixir. Prints one JSON line at the end.
alias Mcpd.{StepContext, StepWorker, Workflow}

canonical = File.read!(Path.join(__DIR__, "canonical.json")) |> :json.decode()
definition_id = canonical["definition_id"]
{:ok, mcpd} = Mcpd.start_link(project: System.get_env("MCPD_PROJECT"))

wf =
  Workflow.new(definition_id, concurrency: [limit: 50, key: "${input.ticket}"], priority: 5)
  |> Workflow.step("classify", fn _ctx, input, _prior ->
    %{"kind" => if(String.starts_with?(input["ticket"], "Q"), do: "question", else: "bug")}
  end)
  |> Workflow.agent(
    "draft",
    fn ctx, input, _prior ->
      # No set_usage: the span below carries the tokens, and the step reports their sum.
      StepContext.set_state(ctx, %{"drafted" => true})

      StepContext.span(ctx, "model_call", [kind: :model_generation, model: "claude-sonnet-4", provider: "anthropic",
        usage: %{"input_tokens" => 120, "output_tokens" => 40}], fn -> :ok end)

      StepContext.emit(ctx, "an answer")
      StepContext.emit(ctx, " to a #{input["kind"]}")
      StepContext.emit(ctx, %{"draftedFor" => input["kind"]})
      "an answer to a #{input["kind"]}"
    end,
    input: %{"kind" => "${steps.classify.output.kind}"}
  )
  |> Workflow.wait_for("approval", event: "approved", key: "${input.ticket}", timeout_ms: 60_000, accept_parked: true,
    message: "Send the answer to ${input.ticket}?", payload_schema: %{"type" => "object", "required" => ["by"]})
  |> Workflow.step(
    "send",
    fn ctx, input, _prior ->
      if ctx.attempt == 0, do: raise(Mcpd.StepException, message: "relay busy", class: :retryable, retry_after_ms: 100)
      %{"sent" => true, "by" => input["by"]}
    end,
    input: %{"text" => "${steps.draft.output}", "by" => "${steps.approval.output.by}"},
    effect: :at_most_once,
    retry: [max_attempts: 2, backoff: :fixed, initial_ms: 100]
  )
  |> Workflow.parallel("close", fn b ->
    b
    |> Workflow.subworkflow("archive", canonical["child_definition_id"], input: %{"text" => "${steps.draft.output}"})
    |> Workflow.wait_for("filed", event: "filed", key: "${input.ticket}", timeout_ms: 60_000, when: Workflow.exists("input.file"))
  end)
  |> Workflow.step(
    "confirm",
    fn ctx, input, _prior ->
      answer =
        StepContext.resume(ctx) ||
          StepContext.suspend(ctx, message: "Close Q-41?", timeout_ms: 60_000, keep: %{"archived" => input["archived"]},
            event: canonical["confirm"]["name"], key: canonical["event"]["key"])

      StepContext.end_run(ctx)
      %{"answer" => input["answer"], "sent" => input["sent"], "by" => answer.payload["by"]}
    end,
    input: %{"answer" => "${steps.draft.output}", "sent" => "${steps.send.output.sent}", "archived" => "${steps.close.archive.output}"}
  )
  |> Workflow.step("never", fn _ctx, _input, _prior -> "the run ended before this" end)
  |> Workflow.output(%{"answer" => "${steps.draft.output}", "sent" => "${steps.send.output.sent}", "by" => "${steps.send.output.by}"})

child =
  Workflow.new(canonical["child_definition_id"])
  |> Workflow.step("count", fn _ctx, input, _prior -> String.length(input["text"]) end)
  |> Workflow.output("${steps.count.output}")

{:ok, worker} =
  StepWorker.start_link(mcpd,
    workflows: [child, wf],
    worker_id: "probe-elixir",
    wait_ms: 1_000,
    on_error: fn message, reason -> raise "#{message}: #{inspect(reason)}" end
  )

:ok = StepWorker.register_definitions(worker)

{:ok, run} = Mcpd.start_run(mcpd, definition_id, input: canonical["input"], correlation: canonical["correlation"])
event = canonical["event"]
{:ok, first} = Mcpd.publish_event(mcpd, event["name"], event["key"], payload: event["payload"], event_id: event["event_id"])
{:ok, second} = Mcpd.publish_event(mcpd, event["name"], event["key"], payload: event["payload"], event_id: event["event_id"])
confirm = canonical["confirm"]
{:ok, _} = Mcpd.publish_event(mcpd, confirm["name"], event["key"], payload: confirm["payload"], event_id: confirm["event_id"])

{:ok, detail} = Mcpd.get_run(mcpd, run.run_id)

detail =
  Enum.reduce_while(1..60, detail, fn _, detail ->
    if detail.run.status == :running do
      {:ok, _} = StepWorker.claim(worker, max: 4)
      :ok = StepWorker.drain(worker, 30_000)
      {:ok, detail} = Mcpd.get_run(mcpd, run.run_id)
      if detail.run.status == :running, do: Process.sleep(100)
      {:cont, detail}
    else
      {:halt, detail}
    end
  end)

said = mcpd |> Mcpd.watch_output(run.run_id) |> Enum.flat_map(& &1.items)
:ok = Mcpd.shutdown(mcpd)

IO.puts(:json.encode(%{"run_id" => run.run_id, "trace_id" => run.trace_id, "status" => to_string(detail.run.status),
  "publish" => [to_string(first.outcome), to_string(second.outcome)], "said" => said}))
