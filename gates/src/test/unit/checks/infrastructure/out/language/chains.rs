use crate::kit::branching::core;

#[test]
fn shouldReportChainWhenADereferenceStandsInIt() {
    let expected: Vec<&str> = vec!["DEM-1"];
    let result = core("fn read(held: Held) {\n    (*held.a.b).c.d;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportChainWhenACastStandsInIt() {
    let expected: Vec<&str> = vec!["DEM-1"];
    let result = core("fn read(held: Held) {\n    (held.a.b as Held).c.d;\n}\n");
    assert_eq!(result, expected);
}
