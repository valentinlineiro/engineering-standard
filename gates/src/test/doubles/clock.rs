use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Window;
use std::cell::RefCell;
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

/// The moments it was made with, one for each reading, in order.
pub struct StatedClock(pub RefCell<Vec<u64>>);

impl Clock for StatedClock {
    fn window(&self) -> Window {
        Window {
            today: "2027-01-01".to_string(),
            latest: "2027-06-30".to_string(),
        }
    }

    fn now(&self) -> Duration {
        Duration::from_secs(self.0.borrow_mut().remove(0))
    }
}
