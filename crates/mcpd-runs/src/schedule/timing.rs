//! When a schedule fires. Section 5.2 of the contract.
//!
//! Nothing here reads a clock or a database: every function takes the instant
//! it is asked about, so a test says what time it is and what an outage was.
//!
//! Local times are worked out against the timezone database compiled into this
//! crate. The host's own is never read: a release image may hold none, and two
//! replicas with different ones would claim different fire times.

use crate::{Error, Result};
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::{AmbiguousOffset, TimeZone, TimeZoneDatabase};
use jiff::{Timestamp, ToSpan};
use std::sync::OnceLock;
use time::OffsetDateTime;

/// How far ahead a match is looked for, in days. The longest gap a cron
/// expression that ever matches can have is eight years: 29 February across a
/// century that is not a leap year.
const HORIZON_DAYS: usize = 366 * 8 + 2;

fn zones() -> &'static TimeZoneDatabase {
    static DB: OnceLock<TimeZoneDatabase> = OnceLock::new();
    DB.get_or_init(TimeZoneDatabase::bundled)
}

fn invalid(message: String) -> Error {
    Error::Invalid(message)
}

fn stamp(at: OffsetDateTime) -> Timestamp {
    Timestamp::from_nanosecond(at.unix_timestamp_nanos()).unwrap_or(Timestamp::MAX)
}

fn instant(at: Timestamp) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(at.as_nanosecond())
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// The values one cron field matches, as bits. Every field fits: minutes need
/// sixty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Field {
    bits: u64,
    low: u32,
    high: u32,
}

impl Field {
    fn has(self, value: i8) -> bool {
        u32::try_from(value).is_ok_and(|v| self.bits & (1 << v) != 0)
    }

    /// Whether the field leaves nothing out.
    fn is_every(self) -> bool {
        (self.low..=self.high).all(|v| self.bits & (1 << v) != 0)
    }

    fn values(self) -> impl DoubleEndedIterator<Item = i8> {
        (self.low..=self.high).filter(move |v| self.bits & (1 << v) != 0).map(|v| v as i8)
    }
}

/// What a field is called, what it may hold, and the names it accepts.
struct FieldRule {
    name: &'static str,
    low: u32,
    high: u32,
    /// Names for the values from `low` up.
    names: &'static [&'static str],
}

const MINUTE: FieldRule = FieldRule { name: "minute", low: 0, high: 59, names: &[] };
const HOUR: FieldRule = FieldRule { name: "hour", low: 0, high: 23, names: &[] };
const DAY: FieldRule = FieldRule { name: "day of month", low: 1, high: 31, names: &[] };
const MONTH: FieldRule = FieldRule {
    name: "month",
    low: 1,
    high: 12,
    names: &["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"],
};
/// Seven is Sunday as well as zero, so the rule reads to seven and the parsed
/// field folds it down.
const WEEKDAY: FieldRule = FieldRule {
    name: "day of week",
    low: 0,
    high: 7,
    names: &["sun", "mon", "tue", "wed", "thu", "fri", "sat"],
};

impl FieldRule {
    fn value(&self, text: &str) -> Result<u32> {
        let lower = text.to_ascii_lowercase();
        if let Some(i) = self.names.iter().position(|n| *n == lower) {
            return Ok(self.low + i as u32);
        }
        text.parse::<u32>()
            .ok()
            .filter(|_| text.bytes().all(|b| b.is_ascii_digit()))
            .filter(|v| (self.low..=self.high).contains(v))
            .ok_or_else(|| {
                invalid(format!(
                    "cron: \"{text}\" is not a {}; it is {} to {}",
                    self.name, self.low, self.high
                ))
            })
    }

    fn parse(&self, text: &str) -> Result<Field> {
        let mut bits = 0u64;
        for part in text.split(',') {
            let (range, step) = match part.split_once('/') {
                Some((range, step)) => {
                    let n: u32 = step.parse().ok().filter(|n| *n > 0).ok_or_else(|| {
                        invalid(format!("cron: \"{part}\" needs a step of at least 1"))
                    })?;
                    (range, Some(n))
                }
                None => (part, None),
            };
            let (from, to) = match (range, range.split_once('-')) {
                ("*", _) => (self.low, self.high),
                (_, Some((a, b))) => (self.value(a)?, self.value(b)?),
                // `5/15` reads as from five to the end in steps, as cron does.
                (_, None) => {
                    let v = self.value(range)?;
                    (v, if step.is_some() { self.high } else { v })
                }
            };
            if from > to {
                return Err(invalid(format!(
                    "cron: \"{part}\" runs backwards; write it as two ranges"
                )));
            }
            for v in (from..=to).step_by(step.unwrap_or(1) as usize) {
                bits |= 1 << v;
            }
        }
        Ok(Field { bits, low: self.low, high: self.high })
    }
}

/// A parsed cron expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cron {
    minute: Field,
    hour: Field,
    day: Field,
    month: Field,
    weekday: Field,
}

impl Cron {
    fn parse(text: &str) -> Result<Self> {
        let text = text.trim();
        let expanded = match text.to_ascii_lowercase().as_str() {
            "@hourly" => "0 * * * *",
            "@daily" | "@midnight" => "0 0 * * *",
            "@weekly" => "0 0 * * 0",
            "@monthly" => "0 0 1 * *",
            "@yearly" | "@annually" => "0 0 1 1 *",
            _ => text,
        };
        let fields: Vec<&str> = expanded.split_whitespace().collect();
        let [minute, hour, day, month, weekday] = fields.as_slice() else {
            return Err(invalid(format!(
                "cron: \"{text}\" has {} fields and a cron expression has five: minute, hour, \
                 day of month, month and day of week",
                fields.len()
            )));
        };
        let mut weekday = WEEKDAY.parse(weekday)?;
        if weekday.bits & (1 << 7) != 0 {
            weekday.bits |= 1;
        }
        weekday = Field { bits: weekday.bits & 0x7f, low: 0, high: 6 };
        Ok(Self {
            minute: MINUTE.parse(minute)?,
            hour: HOUR.parse(hour)?,
            day: DAY.parse(day)?,
            month: MONTH.parse(month)?,
            weekday,
        })
    }

    fn matches_day(&self, date: Date) -> bool {
        if !self.month.has(date.month()) {
            return false;
        }
        let day = self.day.has(date.day());
        let weekday = self.weekday.has(date.weekday().to_sunday_zero_offset());
        // When both are restricted a day that matches either one matches.
        if self.day.is_every() || self.weekday.is_every() {
            day && weekday
        } else {
            day || weekday
        }
    }

    /// The instants this expression names on one local day, in order and
    /// without repeats.
    fn on(&self, date: Date, tz: &TimeZone) -> Vec<Timestamp> {
        let mut out = Vec::new();
        if !self.matches_day(date) {
            return out;
        }
        for hour in self.hour.values() {
            for minute in self.minute.values() {
                let Ok(time) = Time::new(hour, minute, 0, 0) else { continue };
                self.instants(DateTime::from_parts(date, time), tz, &mut out);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn instants(&self, local: DateTime, tz: &TimeZone, out: &mut Vec<Timestamp>) {
        match tz.to_ambiguous_timestamp(local).offset() {
            AmbiguousOffset::Unambiguous { offset } => out.extend(offset.to_timestamp(local).ok()),
            // The clock skipped this time. It fires when the clock lands. The
            // offset after the gap, read back, is an instant before it.
            AmbiguousOffset::Gap { after, .. } => {
                let before = after.to_timestamp(local).ok();
                out.extend(before.and_then(|t| tz.following(t).next()).map(|t| t.timestamp()));
            }
            // The clock repeats this time. A schedule that names hours fires in
            // the first pass; an hourly one follows elapsed time.
            AmbiguousOffset::Fold { before, after } => {
                out.extend(before.to_timestamp(local).ok());
                if self.hour.is_every() {
                    out.extend(after.to_timestamp(local).ok());
                }
            }
        }
    }

    /// The first instant after `after`.
    fn next(&self, after: Timestamp, tz: &TimeZone) -> Option<Timestamp> {
        // From the day before, because a clock change near midnight can put an
        // instant of that day after one of the next.
        let mut date = tz.to_datetime(after).date().yesterday().ok()?;
        for _ in 0..HORIZON_DAYS {
            if let Some(t) = self.on(date, tz).into_iter().find(|t| *t > after) {
                return Some(t);
            }
            date = date.tomorrow().ok()?;
        }
        None
    }

    /// The last instant at or before `limit`, looking back no further than
    /// `floor`.
    fn last(&self, floor: Timestamp, limit: Timestamp, tz: &TimeZone) -> Option<Timestamp> {
        let mut date = tz.to_datetime(limit).date().tomorrow().ok()?;
        let stop = tz.to_datetime(floor).date().checked_sub(1.day()).ok()?;
        while date >= stop {
            if let Some(t) = self.on(date, tz).into_iter().rfind(|t| *t <= limit) {
                return (t >= floor).then_some(t);
            }
            date = date.yesterday().ok()?;
        }
        None
    }
}

/// When a schedule fires: on a cron expression in a timezone, or once.
#[derive(Debug, Clone, PartialEq)]
pub struct When(Kind);

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Cron { expression: String, timezone: String, cron: Cron, tz: TimeZone },
    Once(OffsetDateTime),
}

impl When {
    /// On a cron expression, read in `timezone`, which defaults to UTC.
    ///
    /// # Errors
    /// Fails, naming the field, on an expression that does not parse or never
    /// matches, and on a timezone the database does not hold.
    pub fn cron(expression: &str, timezone: Option<&str>) -> Result<Self> {
        let cron = Cron::parse(expression)?;
        let name = timezone.map(str::trim).filter(|t| !t.is_empty()).unwrap_or("UTC");
        let tz = zones().get(name).map_err(|_| {
            invalid(format!(
                "timezone: \"{name}\" is not an IANA timezone name, such as Europe/Rome"
            ))
        })?;
        if cron.next(Timestamp::UNIX_EPOCH, &tz).is_none() {
            return Err(invalid(format!("cron: \"{expression}\" names a day that never comes")));
        }
        Ok(Self(Kind::Cron {
            expression: expression.trim().to_owned(),
            // The database matches without case, and what is stored is its
            // own spelling.
            timezone: tz.iana_name().unwrap_or(name).to_owned(),
            cron,
            tz,
        }))
    }

    /// Once, at an instant.
    #[must_use]
    pub fn once(at: OffsetDateTime) -> Self {
        Self(Kind::Once(at))
    }

    /// The expression, when there is one.
    #[must_use]
    pub fn expression(&self) -> Option<&str> {
        match &self.0 {
            Kind::Cron { expression, .. } => Some(expression),
            Kind::Once(_) => None,
        }
    }

    /// The timezone the expression is read in.
    #[must_use]
    pub fn timezone(&self) -> Option<&str> {
        match &self.0 {
            Kind::Cron { timezone, .. } => Some(timezone),
            Kind::Once(_) => None,
        }
    }

    /// The one instant, for a schedule that fires once.
    #[must_use]
    pub fn run_at(&self) -> Option<OffsetDateTime> {
        match &self.0 {
            Kind::Cron { .. } => None,
            Kind::Once(at) => Some(*at),
        }
    }

    /// The first fire after `after` and no later than `end_at`.
    #[must_use]
    pub fn next(
        &self,
        after: OffsetDateTime,
        end_at: Option<OffsetDateTime>,
    ) -> Option<OffsetDateTime> {
        let next = match &self.0 {
            Kind::Cron { cron, tz, .. } => cron.next(stamp(after), tz).map(instant),
            Kind::Once(at) => (*at > after).then_some(*at),
        };
        next.filter(|t| end_at.is_none_or(|end| *t <= end))
    }

    /// The next `n` fires after `after`.
    #[must_use]
    pub fn upcoming(
        &self,
        after: OffsetDateTime,
        end_at: Option<OffsetDateTime>,
        n: usize,
    ) -> Vec<OffsetDateTime> {
        std::iter::successors(self.next(after, end_at), |t| self.next(*t, end_at)).take(n).collect()
    }

    /// The last fire at or before `now` and no later than `end_at`, given that
    /// one is due at `due`.
    fn last_due(
        &self,
        due: OffsetDateTime,
        now: OffsetDateTime,
        end_at: Option<OffsetDateTime>,
    ) -> OffsetDateTime {
        let limit = end_at.map_or(now, |end| end.min(now));
        match &self.0 {
            Kind::Cron { cron, tz, .. } => {
                cron.last(stamp(due), stamp(limit), tz).map_or(due, instant)
            }
            Kind::Once(at) => *at,
        }
    }
}

/// How long after its time a fire still counts as on time. A tick runs every
/// second, so a fire later than this waited for a daemon that was not there.
pub(crate) const MISSED_AFTER: time::Duration = time::Duration::seconds(60);

/// What one or more due fires come to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Due {
    /// The fire that starts a run, unless `overlap` says otherwise.
    pub(crate) fire: Option<OffsetDateTime>,
    /// The first and the last fire that passed with no daemon running and
    /// start no run of their own.
    pub(crate) missed: Option<(OffsetDateTime, OffsetDateTime)>,
}

/// Decide what the fires from `due` to `now` come to. `due` is the first of
/// them, and `catch_up` says whether an outage is answered by one run.
#[must_use]
pub(crate) fn settle(
    when: &When,
    due: OffsetDateTime,
    now: OffsetDateTime,
    end_at: Option<OffsetDateTime>,
    catch_up: bool,
) -> Due {
    let last = when.last_due(due, now, end_at);
    let fires = now - last <= MISSED_AFTER || catch_up;
    let missed_until = if fires {
        // Every one before the last. A second search, from just before it.
        (due < last).then(|| when.last_due(due, last - time::Duration::NANOSECOND, end_at))
    } else {
        Some(last)
    };
    Due { fire: fires.then_some(last), missed: missed_until.map(|until| (due, until)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn cron(expression: &str, tz: &str) -> When {
        When::cron(expression, Some(tz)).expect("a schedule")
    }

    fn fires(w: &When, after: OffsetDateTime, n: usize) -> Vec<OffsetDateTime> {
        w.upcoming(after, None, n)
    }

    #[test]
    fn an_expression_matches_lists_ranges_steps_and_names() {
        let w = cron("0,30 9-17/4 * jan,feb mon-fri", "UTC");
        assert_eq!(
            fires(&w, datetime!(2027-01-01 13:00 UTC), 4),
            [
                datetime!(2027-01-01 13:30 UTC),
                datetime!(2027-01-01 17:00 UTC),
                datetime!(2027-01-01 17:30 UTC),
                datetime!(2027-01-04 9:00 UTC),
            ]
        );
        let every_quarter = cron("*/15 * * * *", "UTC");
        assert_eq!(
            fires(&every_quarter, datetime!(2027-01-01 23:50 UTC), 1),
            [datetime!(2027-01-02 0:00 UTC)]
        );
    }

    #[test]
    fn two_restricted_day_fields_match_either() {
        // The 13th, or any Friday.
        let w = cron("0 0 13 * fri", "UTC");
        assert_eq!(
            fires(&w, datetime!(2027-01-09 0:00 UTC), 3),
            [
                datetime!(2027-01-13 0:00 UTC),
                datetime!(2027-01-15 0:00 UTC),
                datetime!(2027-01-22 0:00 UTC),
            ]
        );
    }

    #[test]
    fn sunday_is_zero_and_seven() {
        let sunday = datetime!(2027-01-03 0:00 UTC);
        for text in ["0 0 * * 0", "0 0 * * 7", "0 0 * * sun", "@weekly"] {
            assert_eq!(fires(&cron(text, "UTC"), datetime!(2027-01-01 0:00 UTC), 1), [sunday]);
        }
        let weekend = cron("0 0 * * 6-7", "UTC");
        assert_eq!(
            fires(&weekend, datetime!(2027-01-01 0:00 UTC), 2),
            [datetime!(2027-01-02 0:00 UTC), sunday]
        );
    }

    #[test]
    fn a_time_the_clock_skips_fires_when_the_clock_lands() {
        // Rome goes from 02:00 to 03:00 on 28 March 2027.
        let w = cron("30 2 * * *", "Europe/Rome");
        assert_eq!(
            fires(&w, datetime!(2027-03-26 12:00 UTC), 3),
            [
                datetime!(2027-03-27 1:30 UTC),
                datetime!(2027-03-28 1:00 UTC),
                datetime!(2027-03-29 0:30 UTC),
            ]
        );
        // Every quarter of the skipped hour lands on the same instant, which
        // is also three o'clock's own.
        let quarters = cron("*/15 * * * *", "Europe/Rome");
        assert_eq!(
            fires(&quarters, datetime!(2027-03-28 0:40 UTC), 3),
            [
                datetime!(2027-03-28 0:45 UTC),
                datetime!(2027-03-28 1:00 UTC),
                datetime!(2027-03-28 1:15 UTC),
            ]
        );
    }

    #[test]
    fn a_time_the_clock_repeats_fires_once_unless_the_schedule_is_hourly() {
        // New York repeats 01:00 to 02:00 on 1 November 2026.
        let daily = cron("30 1 * * *", "America/New_York");
        assert_eq!(
            fires(&daily, datetime!(2026-10-31 12:00 UTC), 2),
            [datetime!(2026-11-01 5:30 UTC), datetime!(2026-11-02 6:30 UTC)]
        );
        let hourly = cron("0 * * * *", "America/New_York");
        assert_eq!(
            fires(&hourly, datetime!(2026-11-01 4:30 UTC), 3),
            [
                datetime!(2026-11-01 5:00 UTC),
                datetime!(2026-11-01 6:00 UTC),
                datetime!(2026-11-01 7:00 UTC),
            ]
        );
    }

    #[test]
    fn a_leap_day_is_found_across_a_century_that_has_none() {
        let w = cron("0 0 29 2 *", "UTC");
        assert_eq!(fires(&w, datetime!(2096-03-01 0:00 UTC), 1), [datetime!(2104-02-29 0:00 UTC)]);
    }

    #[test]
    fn what_cannot_be_read_is_refused_by_name() {
        for (text, says) in [
            ("* * * *", "4 fields"),
            ("60 * * * *", "minute"),
            ("* 24 * * *", "hour"),
            ("* * 0 * *", "day of month"),
            ("* * * foo *", "month"),
            ("* * * * 8", "day of week"),
            ("*/0 * * * *", "step"),
            ("10-5 * * * *", "backwards"),
            ("+5 * * * *", "minute"),
            ("0 0 30 2 *", "never comes"),
            ("", "0 fields"),
        ] {
            let e = When::cron(text, None).expect_err(text).to_string();
            assert!(e.contains(says), "{text}: {e}");
        }
        let e = When::cron("@daily", Some("Mars/Olympus")).expect_err("no such zone").to_string();
        assert!(e.starts_with("timezone:"), "{e}");
    }

    #[test]
    fn a_timezone_is_stored_as_the_database_spells_it() {
        assert_eq!(cron("@daily", "europe/rome").timezone(), Some("Europe/Rome"));
        assert_eq!(When::cron("@daily", None).expect("utc").timezone(), Some("UTC"));
    }

    #[test]
    fn nothing_fires_past_the_end() {
        let w = cron("@hourly", "UTC");
        let end = Some(datetime!(2027-01-01 2:00 UTC));
        assert_eq!(w.upcoming(datetime!(2027-01-01 0:30 UTC), end, 9).len(), 2, "the end counts");
    }

    #[test]
    fn a_fire_on_time_starts_and_counts_nothing_missed() {
        let w = cron("@hourly", "UTC");
        let due = datetime!(2027-01-01 1:00 UTC);
        let on_time = settle(&w, due, due + time::Duration::SECOND, None, true);
        assert_eq!(on_time, Due { fire: Some(due), missed: None });
    }

    #[test]
    fn an_outage_is_one_run_or_none() {
        let w = cron("@hourly", "UTC");
        let first = datetime!(2027-01-01 1:00 UTC);
        let now = datetime!(2027-01-01 5:30 UTC);
        let last = datetime!(2027-01-01 5:00 UTC);
        assert_eq!(
            settle(&w, first, now, None, true),
            Due { fire: Some(last), missed: Some((first, datetime!(2027-01-01 4:00 UTC))) }
        );
        assert_eq!(
            settle(&w, first, now, None, false),
            Due { fire: None, missed: Some((first, last)) }
        );
        // One missed fire that is caught up is not missed.
        let one = settle(&w, last, now, None, true);
        assert_eq!(one, Due { fire: Some(last), missed: None });
        // The latest is on time, so it runs whatever the rule is.
        let back = last + time::Duration::seconds(5);
        let expected =
            Due { fire: Some(last), missed: Some((first, datetime!(2027-01-01 4:00 UTC))) };
        assert_eq!(settle(&w, first, back, None, false), expected);
        // The end came during the outage.
        let end = Some(datetime!(2027-01-01 3:30 UTC));
        assert_eq!(settle(&w, first, now, end, true).fire, Some(datetime!(2027-01-01 3:00 UTC)));
    }

    #[test]
    fn a_long_outage_is_settled_without_walking_every_fire() {
        let w = cron("* * * * *", "Europe/Rome");
        let now = datetime!(2036-06-01 0:00:30 UTC);
        let due = settle(&w, datetime!(2026-06-01 0:00 UTC), now, None, true);
        assert_eq!(due.fire, Some(datetime!(2036-06-01 0:00 UTC)));
        assert_eq!(due.missed.expect("missed").1, datetime!(2036-05-31 23:59 UTC));
    }

    #[test]
    fn a_schedule_that_fires_once_is_caught_up_or_missed() {
        let at = datetime!(2027-01-01 1:00 UTC);
        let w = When::once(at);
        assert_eq!(w.next(datetime!(2027-01-01 0:00 UTC), None), Some(at));
        assert_eq!(w.next(at, None), None);
        let late = at + time::Duration::DAY;
        assert_eq!(settle(&w, at, late, None, true), Due { fire: Some(at), missed: None });
        assert_eq!(settle(&w, at, late, None, false), Due { fire: None, missed: Some((at, at)) });
    }
}
