fn load() -> Result<u8, u8> {
    Err(1)
}

fn main() -> Result<(), u8> {
    let found = load()?;
    println!("{found}");
    Ok(())
}
