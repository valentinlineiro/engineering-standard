pub enum Paid {
    Cash,
    Card,
}

impl Paid {
    pub fn charged(&self) -> bool {
        match self {
            Paid::Cash => false,
            Paid::Card => true,
        }
    }
}
