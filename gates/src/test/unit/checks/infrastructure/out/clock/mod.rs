use gate::checks::infrastructure::out::clock::window_from;
use time::{Date, Month};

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
