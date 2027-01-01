use gate::checks::application::clock::Clock;
use gate::checks::infrastructure::out::clock::{SystemClock, window_from};
use std::cmp::Ordering;
use std::time::Duration;
use time::{Date, Month};

const ANCHOR: Duration = Duration::from_secs(100);

fn eve() -> Date {
    Date::from_calendar_date(2026, Month::December, 24).expect("a date")
}

#[test]
fn shouldReadTodayWhenGivenADate() {
    let expected = "2026-12-24";
    let result = window_from(eve()).today;
    assert_eq!(result, expected);
}

#[test]
fn shouldReachOneHundredEightyDaysAheadWhenGivenADate() {
    let expected = "2027-06-22";
    let result = window_from(eve()).latest;
    assert_eq!(result, expected);
}

#[test]
fn shouldCountFromItsAnchorWhenTheSystemClockSaysOtherwise() {
    let expected = 100;
    let result = SystemClock::anchored(Duration::from_secs(100))
        .now()
        .as_secs();
    assert_eq!(result, expected);
}

#[test]
fn shouldCountOnFromItsAnchorWhenTimePasses() {
    let expected = Ordering::Greater;
    let result = SystemClock::anchored(ANCHOR).now().cmp(&ANCHOR);
    assert_eq!(result, expected);
}
