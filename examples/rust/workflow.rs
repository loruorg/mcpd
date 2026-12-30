//! A durable workflow in Rust: the graph goes to the daemon as a definition,
//! the step bodies stay in this process for a `Worker` to serve.
//!
//! The regions are read into the documentation at build time.

// #region setup
use std::time::Duration;

use mcpd_sdk::{
    when, Mcpd, PublishEvent, RetryPolicy, ScheduleSpec, SpanKind, StartRun, StepContext,
    StepFailure, StepOptions, Suspension, Worker, Workflow,
};
use serde_json::{json, Value};
// #endregion setup

/// The failure a body raises when the relay is busy: retried, after two seconds.
fn busy(e: String) -> StepFailure {
    StepFailure::retryable(e).retry_after(Duration::from_secs(2))
}

async fn deliver(text: &str, idempotency_key: &str) -> Result<(), String> {
    if text.is_empty() || idempotency_key.is_empty() {
        return Err("nothing to send".to_owned());
    }
    Ok(())
}

fn write(topic: &str) -> [String; 3] {
    ["A note ".to_owned(), "about ".to_owned(), topic.to_owned()]
}

#[tokio::main]
async fn main() -> Result<(), mcpd_sdk::Error> {
    let mcpd = Mcpd::new();

    let backoff = RetryPolicy::attempts(3).exponential(Duration::from_millis(500));
    let draft_input = json!({ "kind": "${steps.classify.output.kind}" });

    // #region workflow
    let support = Workflow::new("support_ticket")
        .step(
            "classify",
            |ctx: StepContext| async move {
                let input: Value = ctx.input()?;
                let ticket = input["ticket"].as_str().unwrap_or("");
                let kind = if ticket.starts_with('Q') { "question" } else { "bug" };
                Ok::<_, StepFailure>(json!({ "kind": kind }))
            },
            StepOptions::new(),
        )
        .agent(
            "draft",
            |ctx: StepContext| async move {
                // Your own model call, recorded under this step in the run's trace.
                // Its usage is the step's usage: the daemon prices what the span spent.
                let span = ctx.span("model_call", SpanKind::ModelGeneration);
                span.set_model("claude-sonnet-4", "anthropic");
                span.set_tokens(812, 37);
                span.end();
                Ok::<_, StepFailure>("an answer")
            },
            StepOptions::new().input(draft_input),
        )
        .wait_for(
            "approval",
            "approved",
            "${input.ticket}",
            Duration::from_secs(7 * 24 * 3600),
            StepOptions::new().when(when("steps.classify.output.kind", "eq", "bug")),
        )
        .step(
            "send",
            |ctx: StepContext| async move {
                let input: Value = ctx.input()?;
                let text = input["text"].as_str().unwrap_or("");
                deliver(text, ctx.idempotency_key()).await.map_err(busy)?;
                Ok::<_, StepFailure>(json!({ "sent": true }))
            },
            StepOptions::new()
                .input(json!({ "text": "${steps.draft.output}" }))
                .at_most_once()
                .retry(backoff),
        )
        .output(json!({ "sent": "${steps.send.output.sent}" }));
    // #endregion workflow

    // #region suspend
    // A body that finds out only while it runs that a person has to decide. The
    // answer runs it again from the first line, so it reads the answer first.
    let refunds = Workflow::new("refund").step(
        "refund",
        |ctx: StepContext| async move {
            let input: Value = ctx.input()?;
            if input["amount"].as_f64().unwrap_or(0.0) <= 100.0 {
                return Ok(json!({ "refunded": true }));
            }
            let Some(answer) = ctx.resume() else {
                let day = Duration::from_secs(24 * 3600);
                return Err(ctx.suspend(
                    Suspension::new(day)
                        .message(format!("Refund {} for {}?", input["amount"], input["order"]))
                        .payload_schema(json!({
                            "type": "object",
                            "properties": { "approved": { "type": "boolean" } },
                            "required": ["approved"]
                        })),
                ));
            };
            let approved = answer.payload.as_ref().is_some_and(|p| p["approved"] == true);
            if !approved {
                ctx.end_run(); // the run ends here, succeeded, with this output
            }
            Ok(json!({ "refunded": approved }))
        },
        StepOptions::new(),
    );
    // #endregion suspend

    // #region emit
    // Each piece of the answer goes to whoever is watching, as the model writes it.
    let notes = Workflow::new("note").step(
        "write",
        |ctx: StepContext| async move {
            let input: Value = ctx.input()?;
            let mut text = String::new();
            for piece in write(input["topic"].as_str().unwrap_or_default()) {
                ctx.emit(piece.as_str());
                text.push_str(&piece);
            }
            Ok::<_, StepFailure>(json!({ "text": text }))
        },
        StepOptions::new(),
    );
    // #endregion emit

    // #region worker
    // Serve step bodies for as long as this process lives: register, long-poll
    // for leases, heartbeat while a body runs, answer every 409 by its reason.
    let worker = Worker::builder(&mcpd)
        .concurrency(8)
        .register(support)
        .register(refunds)
        .register(notes)
        .build();
    // The definitions first, so a run that starts right away finds its workflow.
    worker.register_definitions().await?;
    let serving = {
        let worker = worker.clone();
        tokio::spawn(async move { worker.serve().await })
    };
    // #endregion worker

    // #region run
    // Start a run from anywhere that holds an execute key, answer the wait from
    // a webhook, then follow the journal to the end and read the run.
    let start = StartRun::new("support_ticket").input(json!({ "ticket": "Q-42" }));
    let run = mcpd.start_run(start).await?;

    // A repeat of this event id is a duplicate, not a second event.
    let payload = json!({ "by": "ops" });
    let approval = PublishEvent::new("approved", "Q-42").payload(payload).event_id("hook-1");
    mcpd.publish_event(approval).await?;

    mcpd.watch_run(&run.run_id, -1, |e| println!("{} {:?}", e.seq, e.kind)).await?;
    let detail = mcpd.get_run(&run.run_id).await?;
    println!("{:?} {:?}", detail.run.status, detail.run.output);
    // #endregion run

    // #region output
    // Print what the bodies of a run say, as they say it, until the run ends.
    let topic = json!({ "topic": "refunds" });
    let note = mcpd.start_run(StartRun::new("note").input(topic)).await?;
    mcpd.watch_output(&note.run_id, 0, |delta| {
        for item in &delta.items {
            print!("{}", item.as_str().unwrap_or_default());
        }
    })
    .await?;
    // #endregion output

    // #region schedule
    // Start a run every weekday at nine in Rome. Storing it again replaces it,
    // so this belongs in the same place as your deploy.
    let weekdays = ScheduleSpec::cron("support_ticket", "0 9 * * mon-fri")
        .timezone("Europe/Rome")
        .input(json!({ "ticket": "Q: what is still open at ${fire_time}?" }));
    let daily = mcpd.put_schedule("daily_check", weekdays).await?;
    println!("next: {:?}", daily.next_fire_at);
    // #endregion schedule

    worker.stop();
    let _ = serving.await;
    mcpd.shutdown().await
}
