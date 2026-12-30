use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Window;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Duration;

pub struct FixedClock;

impl Clock for FixedClock {
    fn window(&self) -> Window {
        Window {
            today: "2027-01-01".to_string(),
            latest: "2027-06-30".to_string(),
        }
    }

    fn now(&self) -> Duration {
        Duration::ZERO
    }
}

/// The moments it was made with, in order; the last one stays.
pub struct StatedClock(pub RefCell<VecDeque<u64>>);

impl StatedClock {
    pub fn of(moments: &[u64]) -> Self {
        Self(RefCell::new(moments.iter().copied().collect()))
    }
}

impl Clock for StatedClock {
    fn window(&self) -> Window {
        FixedClock.window()
    }

    fn now(&self) -> Duration {
        let mut moments = self.0.borrow_mut();
        let next = if moments.len() > 1 {
            moments.pop_front()
        } else {
            moments.front().copied()
        };
        Duration::from_secs(next.unwrap_or_default())
    }
}
