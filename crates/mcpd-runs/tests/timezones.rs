//! Schedules on a host that has no timezone files, which is what an image
//! built from nothing is.
//!
//! Alone in its file, because it changes the environment of its process.

use mcpd_runs::schedule::When;
use time::macros::datetime;

#[test]
fn a_zone_with_daylight_saving_works_with_no_system_zoneinfo() {
    let empty = std::env::temp_dir().join(format!("mcpd-no-zoneinfo-{}", std::process::id()));
    std::fs::create_dir_all(&empty).expect("an empty directory");
    // What a reader of the host's files looks in, before `/usr/share/zoneinfo`.
    std::env::set_var("TZDIR", &empty);
    std::env::set_var("TZ", "Nowhere/Nothing");

    let daily = When::cron("30 9 * * *", Some("Europe/Rome")).expect("a compiled-in zone");
    assert_eq!(
        daily.upcoming(datetime!(2027-03-27 0:00 UTC), None, 2),
        [datetime!(2027-03-27 8:30 UTC), datetime!(2027-03-28 7:30 UTC)],
        "half past nine in Rome moves with the clock on 28 March"
    );
    let _ = std::fs::remove_dir(&empty);
}
