use super::product;
use gate::checks::domain::product::parameters;

/// What each finding on these units says of its parameter.
fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = parameters(&product(files)).violations.into_iter();
    let fault = |message: &str| message.rsplit("` ").next().unwrap_or_default().to_string();
    violations.map(|found| fault(&found.message)).collect()
}

fn counted(written: &[&str]) -> Vec<usize> {
    let found = written.iter().map(|text| said(&[("src/main/a.rs", text)]));
    found.map(|faults| faults.len()).collect()
}

#[test]
fn shouldReportParameterWhenItIsBoolean() {
    let written = [
        "fn held(on: bool) {}\n",
        "fn held(on: &bool) {}\n",
        "struct Held;\nimpl Held {\n    fn new(on: bool) {}\n}\n",
        "lazy! {\n    fn held(on: bool) {}\n}\n",
        "fn held() {\n    let kept = |on: bool| on;\n}\n",
        "trait Held {\n    fn set(on: bool);\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsOptional() {
    let written = [
        "fn held(found: Option<u8>) {}\n",
        "fn held(found: &Option<u8>) {}\n",
        "fn held(found: std::option::Option<u8>) {}\n",
        "extern \"C\" {\n    fn held(format: u8, ...);\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsAnInlineTuple() {
    let written = [
        "fn held(found: (u8, u8)) {}\n",
        "fn held(found: &(u8, u8)) {}\n",
        "fn held((left, right): (u8, u8)) {}\n",
        "impl Held {\n    fn set(&self, found: (u8, u8)) {}\n}\n",
        "impl Held {\n    fn set(self: Box<Self>, found: (u8, u8)) {}\n}\n",
        "type Pair = (u8, u8);\ntype Two = Pair;\nfn held(found: Two) {}\n",
        "type Held<'kept> = &'kept (u8, u8);\nfn held(found: Held<'_>) {}\n",
        "struct Point(u8, u8);\nimpl Point {\n    fn join(found: Self) {}\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsAnAliasOfATuple() {
    let expected = vec!["is a tuple behind a name".to_string(); 3];
    let taken =
        "fn one(found: Pair) {}\nfn two(found: &Both) {}\nfn three(found: Held<'static>) {}\n";
    let named =
        "type Pair = (u8, u8);\nstruct Both(u8, u8);\ntype Held<'held> = (&'held str, u8);\n";
    let result = said(&[("src/main/a.rs", taken), ("src/main/b.rs", named)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItsTypeIsAnObject() {
    let written = [
        "struct Found {\n    left: u8,\n}\nfn held(found: Found) {}\n",
        "struct Found(u8);\nfn held(found: &Found) {}\n",
        "fn held(found: &[(u8, u8)]) {}\n",
        "fn held(found: ()) {}\n",
        "fn held(cause: &(dyn std::error::Error + Send)) {}\n",
        "type Kept = (dyn Send + Sync);\nfn held(found: &Kept) {}\n",
        "type One = Two;\ntype Two = One;\nfn held(found: One) {}\n",
        "fn held(visit: impl Fn(&mut u8)) {}\n",
        "fn held(visit: fn(&mut Vec<u8>)) {}\n",
        "fn held(kept: PhantomData<&mut u8>) {}\n",
    ];
    let expected = vec![0; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsMutable() {
    let written = [
        "fn held(found: &mut Vec<u8>) {}\n",
        "fn held(mut found: u8) {}\n",
        "fn held(Found { mut left }: Found) {}\n",
    ];
    let expected = vec![1; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsMutable() {
    let written = [
        "impl Held {\n    fn set(&mut self) {}\n}\n",
        "impl Held {\n    fn poll(self: Pin<&mut Self>) {}\n}\n",
        "impl Held {\n    fn typed(self: &mut Self) {}\n}\n",
        "impl Held {\n    fn boxed(mut self: Box<Self>) {}\n}\n",
        "impl Held {\n    fn with(mut self) -> Self {\n        self\n    }\n}\n",
    ];
    let expected = vec![0; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenAnExternalTraitImposesIt() {
    let expected = vec!["is a boolean parameter".to_string(); 2];
    let external =
        "impl std::fmt::Display for Held {\n    fn fmt(&self, out: &mut Formatter) {}\n}\n";
    let own = "trait Show {\n    fn set(on: bool);\n}\nimpl Show for Held {\n    fn set(on: bool) {}\n}\n";
    let result = said(&[("src/main/a.rs", external), ("src/main/b.rs", own)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItsOwnUnitDeclaresThatNameAsAnObject() {
    let expected: Vec<String> = Vec::new();
    let result = said(&[
        (
            "src/main/a.rs",
            "struct Pair {\n    left: u8,\n}\nfn one(found: Pair) {}\n",
        ),
        ("src/main/b.rs", "type Pair = (u8, u8);\n"),
    ]);
    assert_eq!(result, expected);
}
