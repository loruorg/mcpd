# A durable workflow in Elixir: the graph goes to the daemon as a definition,
# the step bodies stay in this node for a StepWorker to serve.
#
# The regions are read into the documentation at build time.
# #region setup
alias Mcpd.{StepContext, StepWorker, Workflow}
import Mcpd.Workflow, only: [where: 3]

# Reads MCPD_ENDPOINT. A node that serves steps needs MCPD_WORKER_KEY, and one
# that starts runs needs MCPD_EXECUTE_KEY, or MCPD_API_KEY for both.
{:ok, mcpd} = Mcpd.start_link(project: "support")
# #endregion setup

deliver = fn text, idempotency_key -> text != "" and idempotency_key != "" end

write = fn topic -> ["A note ", "about ", topic] end

# #region workflow
support =
  Workflow.new("support_ticket")
  |> Workflow.step("classify", fn _ctx, input, _prior ->
    kind = if String.starts_with?(input["ticket"], "Q"), do: "question", else: "bug"
    %{"kind" => kind}
  end)
  |> Workflow.agent(
    "draft",
    fn ctx, input, _prior ->
      # Your own model call, recorded under this step in the run's trace. Its
      # usage is the step's: the daemon prices what the trace shows.
      opts = [kind: :model_generation, model: "claude-sonnet-4", provider: "anthropic",
        usage: %{"input_tokens" => 812, "output_tokens" => 37}]
      StepContext.span(ctx, "model_call", opts, fn -> :ok end)

      "an answer to a #{input["kind"]}"
    end,
    input: %{"kind" => "${steps.classify.output.kind}"}
  )
  |> Workflow.wait_for("approval",
    event: "approved",
    key: "${input.ticket}",
    timeout_ms: 7 * 24 * 3_600_000,
    when: where("steps.classify.output.kind", :eq, "bug")
  )
  |> Workflow.step(
    "send",
    fn ctx, input, _prior ->
      unless deliver.(input["text"], ctx.idempotency_key) do
        raise Mcpd.StepException,
          message: "mail relay busy", class: :retryable, retry_after_ms: 2_000
      end

      %{"sent" => true}
    end,
    input: %{"text" => "${steps.draft.output}"},
    effect: :at_most_once,
    retry: [max_attempts: 3, backoff: :exponential, initial_ms: 500]
  )
  |> Workflow.output(%{"sent" => "${steps.send.output.sent}"})
# #endregion workflow

# #region suspend
# A body that finds out only while it runs that a person has to decide. The
# answer runs it again from the first line, so it reads the answer first.
approval = %{
  "type" => "object",
  "properties" => %{"approved" => %{"type" => "boolean"}},
  "required" => ["approved"]
}

refunds =
  Workflow.new("refund")
  |> Workflow.step("refund", fn ctx, input, _prior ->
    if input["amount"] <= 100 do
      %{"refunded" => true}
    else
      answer =
        StepContext.resume(ctx) ||
          StepContext.suspend(ctx,
            message: "Refund #{input["amount"]} for #{input["order"]}?",
            timeout_ms: 24 * 3_600_000,
            payload_schema: approval
          )

      # The run ends here, succeeded, with this output.
      unless answer.payload["approved"], do: StepContext.end_run(ctx)
      %{"refunded" => answer.payload["approved"]}
    end
  end)
# #endregion suspend

# #region emit
# Each piece of the answer goes to whoever is watching, as the model writes it.
notes =
  Workflow.new("note")
  |> Workflow.step("write", fn ctx, input, _prior ->
    text =
      for piece <- write.(input["topic"]), into: "" do
        StepContext.emit(ctx, piece)
        piece
      end

    %{"text" => text}
  end)
# #endregion emit

# #region worker
# Serve step bodies for as long as this node lives: register, long-poll for
# leases, heartbeat while a body runs, answer every 409 by its reason.
{:ok, worker} = StepWorker.start_link(mcpd, workflows: [support, refunds, notes], concurrency: 8)
# The definitions first, so a run that starts right away finds its workflow.
:ok = StepWorker.register_definitions(worker)
:ok = StepWorker.serve(worker)
# #endregion worker

# #region run
# Start a run from anywhere that holds an execute key, answer the wait from a
# webhook, then follow the journal to the end and read the run.
{:ok, run} = Mcpd.start_run(mcpd, support, input: %{"ticket" => "Q-42"})

# A repeat of this event id is a duplicate, not a second event.
{:ok, _} =
  Mcpd.publish_event(mcpd, "approved", "Q-42",
    payload: %{"by" => "ops"},
    event_id: "hook-1"
  )

mcpd |> Mcpd.watch_run(run.run_id) |> Enum.each(&IO.inspect({&1.seq, &1.kind}))
{:ok, detail} = Mcpd.get_run(mcpd, run.run_id)
IO.inspect({detail.run.status, detail.run.output})
# #endregion run

# #region output
# Print what the bodies of a run say, as they say it, until the run ends.
{:ok, note} = Mcpd.start_run(mcpd, notes, input: %{"topic" => "refunds"})
for delta <- Mcpd.watch_output(mcpd, note.run_id), do: IO.write(delta.items)
# #endregion output

# #region schedule
# Start a run every weekday at nine in Rome. Storing it again replaces it, so
# this belongs in the same place as your deploy.
{:ok, daily} =
  Mcpd.put_schedule(mcpd, "daily_check", support,
    cron: "0 9 * * mon-fri",
    timezone: "Europe/Rome",
    input: %{"ticket" => "Q: what is still open at ${fire_time}?"}
  )

IO.inspect(daily.next_fire_at, label: "next")
# #endregion schedule

:ok = StepWorker.stop(worker)
Mcpd.shutdown(mcpd)
