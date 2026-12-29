pub enum Paid {
    Cash,
    Card,
}

pub fn charged(paid: Paid) -> bool {
    match paid {
        Paid::Cash => false,
        Paid::Card => true,
    }
}
