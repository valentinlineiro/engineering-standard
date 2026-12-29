pub fn save(order: Order) {
    prepare();
    if let Err(fault) = store(order) {
        report(fault);
    }
}
