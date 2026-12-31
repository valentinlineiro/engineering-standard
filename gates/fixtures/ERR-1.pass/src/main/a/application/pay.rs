fn run(found: Option<u8>) {
    let Some(held) = found else {
        return;
    };
    serve(held);
}
