use crate::checks::domain::product::product;
use crate::kit::banned::DOMAIN;
use crate::kit::messages;
use gate::checks::domain::product::swallowing;

const DROPPING: &str = "fn read() {\n    if let Err(_) = load() {}\n}\n";

#[test]
fn shouldSayTheLineAndTheArmWhenItDropsAnError() {
    let expected = vec!["line 2: `Err(_)` swallows the error"];
    let result = messages(swallowing(&product(&[(DOMAIN, DROPPING)])).violations);
    assert_eq!(result, expected);
}
