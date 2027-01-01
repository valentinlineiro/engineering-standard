use gate::checks::domain::cost::stopwatch::{Group, Stopwatch};
use std::time::Duration;

fn taken(moments: [u64; 3]) -> Vec<Duration> {
    let [started, first, second] = moments.map(Duration::from_secs);
    let stopped = Stopwatch::start(started)
        .lap(Group {
            ran: Vec::new(),
            at: first,
        })
        .lap(Group {
            ran: Vec::new(),
            at: second,
        })
        .stop();
    stopped.laps.iter().map(|lap| lap.taken).collect()
}

#[test]
fn shouldTimeEachGroupWhenTheClockAdvances() {
    let expected = [1, 2].map(Duration::from_secs).to_vec();
    let result = taken([0, 1, 3]);
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveOutAGroupTimeWhenTheClockWentBackwards() {
    let expected = vec![Duration::from_secs(2)];
    let result = taken([9, 1, 3]);
    assert_eq!(result, expected);
}
