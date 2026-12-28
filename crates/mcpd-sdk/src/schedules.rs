//! Schedules: runs the daemon starts by itself, on a cron expression or once.
//!
//! [`Mcpd::put_schedule`] stores a schedule whole, so a deploy can send the
//! same one every time. The daemon works out the fire times and claims each
//! fire in the transaction that starts its run.

use mcpd_core::{
    Correlation, DeleteResult, Run, RunScheduleRequest, Schedule, ScheduleDocument,
    ScheduleFireListResponse, ScheduleListResponse, ScheduleMissed, ScheduleOverlap,
};
use serde_json::Value;
use time::OffsetDateTime;

use crate::client::Mcpd;
use crate::prompts::segment;
use crate::runs::OnEnd;
use crate::Error;

/// What [`Mcpd::put_schedule`] stores: which definition, and when.
#[derive(Debug, Clone)]
pub struct ScheduleSpec {
    document: ScheduleDocument,
    project: Option<String>,
}

impl ScheduleSpec {
    fn new(definition: impl Into<String>) -> Self {
        Self {
            document: ScheduleDocument {
                definition_id: definition.into(),
                version: None,
                input: None,
                correlation: None,
                cron: None,
                timezone: None,
                run_at: None,
                end_at: None,
                overlap: None,
                missed: None,
                on_end: None,
            },
            project: None,
        }
    }

    /// Fire on a cron expression: five fields, such as `30 2 * * mon-fri`, or
    /// `@daily` and the like. Read in UTC unless [`ScheduleSpec::timezone`]
    /// says otherwise.
    #[must_use]
    pub fn cron(definition: impl Into<String>, expression: impl Into<String>) -> Self {
        let mut spec = Self::new(definition);
        spec.document.cron = Some(expression.into());
        spec
    }

    /// Fire once, at an instant.
    #[must_use]
    pub fn once(definition: impl Into<String>, at: OffsetDateTime) -> Self {
        let mut spec = Self::new(definition);
        spec.document.run_at = Some(at);
        spec
    }

    /// The IANA name of the timezone the expression is read in.
    #[must_use]
    pub fn timezone(mut self, name: impl Into<String>) -> Self {
        self.document.timezone = Some(name.into());
        self
    }

    /// Pin a version. Without it each fire runs the highest stored one.
    #[must_use]
    pub fn version(mut self, version: u32) -> Self {
        self.document.version = Some(version);
        self
    }

    /// The input of each run: a template that can read `${fire_time}` and
    /// `${schedule_id}`.
    #[must_use]
    pub fn input(mut self, template: Value) -> Self {
        self.document.input = Some(template);
        self
    }

    /// The correlation each run carries.
    #[must_use]
    pub fn correlation(mut self, correlation: Correlation) -> Self {
        self.document.correlation = Some(correlation);
        self
    }

    /// The last instant a fire may be at.
    #[must_use]
    pub fn end_at(mut self, at: OffsetDateTime) -> Self {
        self.document.end_at = Some(at);
        self
    }

    /// What a fire does while a run is still running. Default `skip`.
    #[must_use]
    pub fn overlap(mut self, overlap: ScheduleOverlap) -> Self {
        self.document.overlap = Some(overlap);
        self
    }

    /// Whom to tell when a run it started ends: an [`OnEnd::destination`].
    #[must_use]
    pub fn on_end(mut self, on_end: OnEnd) -> Self {
        self.document.on_end = Some(on_end.0);
        self
    }

    /// What the fires that passed while no daemon ran come to. Default
    /// `run_once`.
    #[must_use]
    pub fn missed(mut self, missed: ScheduleMissed) -> Self {
        self.document.missed = Some(missed);
        self
    }

    /// Which project. Without it, the client's own.
    #[must_use]
    pub fn project(mut self, project: impl Into<String>) -> Self {
        self.project = Some(project.into());
        self
    }
}

/// What [`Mcpd::list_schedules`] takes.
#[derive(Debug, Clone, Default)]
pub struct ScheduleFilter {
    /// Which project. `None` means the client's own.
    pub project: Option<String>,
    /// Only schedules of this definition.
    pub definition_id: Option<String>,
    /// Page size.
    pub limit: Option<u32>,
    /// The cursor from the previous page.
    pub cursor: Option<String>,
}

/// What [`Mcpd::list_schedule_fires`] takes.
#[derive(Debug, Clone, Default)]
pub struct FireFilter {
    /// Which project. `None` means the client's own.
    pub project: Option<String>,
    /// Page size.
    pub limit: Option<u32>,
    /// The cursor from the previous page.
    pub cursor: Option<String>,
}

fn path(id: &str, call: &str) -> String {
    format!("/v1/api/schedules/{}{call}", segment(id))
}

fn page(params: &mut Vec<(&'static str, String)>, limit: Option<u32>, cursor: Option<&String>) {
    if let Some(l) = limit {
        params.push(("limit", l.to_string()));
    }
    if let Some(c) = cursor {
        params.push(("cursor", c.clone()));
    }
}

fn empty() -> Value {
    Value::Object(serde_json::Map::new())
}

impl Mcpd {
    /// Create a schedule, or replace it. One that is paused stays paused.
    ///
    /// # Errors
    /// [`Error::Api`] with status 400 when the timing cannot be read or the
    /// input fails the definition's schema, and 404 when the definition is not
    /// stored.
    pub async fn put_schedule(&self, id: &str, spec: ScheduleSpec) -> Result<Schedule, Error> {
        let ScheduleSpec { mut document, project } = spec;
        let params = self.project_param(project.as_deref());
        if let Some(c) = document.correlation.as_mut().filter(|c| c.project.is_empty()) {
            c.project = project.unwrap_or_else(|| self.project().to_owned());
        }
        self.transport()?.put(&path(id, ""), &params, &document).await
    }

    /// One schedule, with its next five fire times and the last thing it did.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn get_schedule(&self, id: &str, project: Option<&str>) -> Result<Schedule, Error> {
        self.get(&path(id, ""), self.project_param(project)).await
    }

    /// The project's schedules, by id.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn list_schedules(
        &self,
        filter: &ScheduleFilter,
    ) -> Result<ScheduleListResponse, Error> {
        let mut params = self.project_param(filter.project.as_deref());
        if let Some(d) = &filter.definition_id {
            params.push(("definition_id", d.clone()));
        }
        page(&mut params, filter.limit, filter.cursor.as_ref());
        self.get("/v1/api/schedules", params).await
    }

    /// Delete a schedule and its history. The runs it started stay.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn delete_schedule(&self, id: &str, project: Option<&str>) -> Result<(), Error> {
        let params = self.project_param(project);
        self.transport()?.delete::<DeleteResult>(&path(id, ""), &params).await.map(|_| ())
    }

    /// Stop a schedule's fires until it is resumed.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn pause_schedule(&self, id: &str, project: Option<&str>) -> Result<Schedule, Error> {
        self.post(&path(id, "/pause"), self.project_param(project), &empty()).await
    }

    /// Start a schedule's fires again, from the first after now. What passed
    /// while it was paused is not made up.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn resume_schedule(
        &self,
        id: &str,
        project: Option<&str>,
    ) -> Result<Schedule, Error> {
        self.post(&path(id, "/resume"), self.project_param(project), &empty()).await
    }

    /// Start one run now, whatever `overlap` says. The next fire does not
    /// move.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn run_schedule(
        &self,
        id: &str,
        idempotency_key: Option<&str>,
        project: Option<&str>,
    ) -> Result<Run, Error> {
        let body = RunScheduleRequest { idempotency_key: idempotency_key.map(str::to_owned) };
        self.post(&path(id, "/run"), self.project_param(project), &body).await
    }

    /// A schedule's history, newest first: every fire that started, was
    /// skipped, was missed or failed.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn list_schedule_fires(
        &self,
        id: &str,
        filter: &FireFilter,
    ) -> Result<ScheduleFireListResponse, Error> {
        let mut params = self.project_param(filter.project.as_deref());
        page(&mut params, filter.limit, filter.cursor.as_ref());
        self.get(&path(id, "/fires"), params).await
    }
}
