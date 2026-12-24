use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Window;

pub struct FixedClock;

impl Clock for FixedClock {
    fn window(&self) -> Window {
        Window {
            today: "2027-01-01".to_string(),
            latest: "2027-06-30".to_string(),
        }
    }
}
