pub fn save(order: Order) {
    if let Err(fault) = store(order) {
        report(fault);
    }
}
