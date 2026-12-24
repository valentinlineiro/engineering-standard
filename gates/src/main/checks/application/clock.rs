use crate::checks::domain::coverage::assess::Window;

/// Today and the latest date a new pending entry may carry.
pub trait Clock {
    fn window(&self) -> Window;
}
