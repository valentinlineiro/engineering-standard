#[test]
fn shouldAWhenB() {
    std::thread::yield_now();
    let result = received.recv_timeout(DEADLINE);
}
