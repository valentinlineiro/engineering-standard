use gate::checks::infrastructure::out::clock::window_from;
use time::{Date, Month};

#[test]
fn shouldReachOneHundredEightyDaysAheadWhenGivenADate() {
    let expected = ("2026-12-24".to_string(), "2027-06-22".to_string());
    let day = Date::from_calendar_date(2026, Month::December, 24).expect("a date");
    let window = window_from(day);
    let result = (window.today, window.latest);
    assert_eq!(result, expected);
}
