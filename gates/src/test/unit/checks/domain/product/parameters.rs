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
fn shouldReportParameterWhenABooleanIsTakenPlain() {
    let expected = vec![1];
    let result = counted(&["fn held(on: bool) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsBorrowed() {
    let expected = vec![1];
    let result = counted(&["fn held(on: &bool) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAConstructor() {
    let expected = vec![1];
    let result = counted(&["struct Held;\nimpl Held {\n    fn new(on: bool) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAMacro() {
    let expected = vec![1];
    let result = counted(&["lazy! {\n    fn held(on: bool) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAClosure() {
    let expected = vec![1];
    let result = counted(&["fn held() {\n    let kept = |on: bool| on;\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInATrait() {
    let expected = vec![1];
    let result = counted(&["trait Held {\n    fn set(on: bool);\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsTaken() {
    let expected = vec![1];
    let result = counted(&["fn held(found: Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsBorrowed() {
    let expected = vec![1];
    let result = counted(&["fn held(found: &Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsWrittenInFull() {
    let expected = vec![1];
    let result = counted(&["fn held(found: std::option::Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenTheSignatureIsVariadic() {
    let expected = vec![1];
    let result = counted(&["extern \"C\" {\n    fn held(format: u8, ...);\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsWritten() {
    let expected = vec![1];
    let result = counted(&["fn held(found: (u8, u8)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsBorrowedAsIs() {
    let expected = vec![1];
    let result = counted(&["fn held(found: &(u8, u8)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsDestructured() {
    let expected = vec![1];
    let result = counted(&["fn held((left, right): (u8, u8)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsBesideAReceiver() {
    let expected = vec![1];
    let result = counted(&["impl Held {\n    fn set(&self, found: (u8, u8)) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsBesideABoxedReceiver() {
    let expected = vec![1];
    let result = counted(&["impl Held {\n    fn set(self: Box<Self>, found: (u8, u8)) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsBehindTwoAliases() {
    let expected = vec![1];
    let result = counted(&["type Pair = (u8, u8);\ntype Two = Pair;\nfn held(found: Two) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsBehindABorrowingAlias() {
    let expected = vec![1];
    let result = counted(&["type Held<'kept> = &'kept (u8, u8);\nfn held(found: Held<'_>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenATupleIsReachedThroughSelf() {
    let expected = vec![1];
    let result =
        counted(&["struct Point(u8, u8);\nimpl Point {\n    fn join(found: Self) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsAnAliasOfATuple() {
    let expected = vec!["is a tuple behind a name".to_string(); 3];
    let result = said(&[
        (
            "src/main/a.rs",
            "fn one(found: Pair) {}\nfn two(found: &Both) {}\nfn three(found: Held<'static>) {}\n",
        ),
        (
            "src/main/b.rs",
            "type Pair = (u8, u8);\nstruct Both(u8, u8);\ntype Held<'held> = (&'held str, u8);\n",
        ),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsANamedStruct() {
    let expected = vec![0];
    let result = counted(&["struct Found {\n    left: u8,\n}\nfn held(found: Found) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsATupleStruct() {
    let expected = vec![0];
    let result = counted(&["struct Found(u8);\nfn held(found: &Found) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsASliceOfTuples() {
    let expected = vec![0];
    let result = counted(&["fn held(found: &[(u8, u8)]) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsTheUnitValue() {
    let expected = vec![0];
    let result = counted(&["fn held(found: ()) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsABorrowedTraitObject() {
    let expected = vec![0];
    let result = counted(&["fn held(cause: &(dyn std::error::Error + Send)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsAnAliasOfTraits() {
    let expected = vec![0];
    let result = counted(&["type Kept = (dyn Send + Sync);\nfn held(found: &Kept) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsACyclicAlias() {
    let expected = vec![0];
    let result = counted(&["type One = Two;\ntype Two = One;\nfn held(found: One) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsAnImplementedClosure() {
    let expected = vec![0];
    let result = counted(&["fn held(visit: impl Fn(&mut u8)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsAFunctionPointer() {
    let expected = vec![0];
    let result = counted(&["fn held(visit: fn(&mut Vec<u8>)) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItIsAPhantom() {
    let expected = vec![0];
    let result = counted(&["fn held(kept: PhantomData<&mut u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsBorrowedMutably() {
    let expected = vec![1];
    let result = counted(&["fn held(found: &mut Vec<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsBoundMutably() {
    let expected = vec![1];
    let result = counted(&["fn held(mut found: u8) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsDestructuredMutably() {
    let expected = vec![1];
    let result = counted(&["fn held(Found { mut left }: Found) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsBorrowedMutably() {
    let expected = vec![0];
    let result = counted(&["impl Held {\n    fn set(&mut self) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsPinned() {
    let expected = vec![0];
    let result = counted(&["impl Held {\n    fn poll(self: Pin<&mut Self>) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsTypedMutably() {
    let expected = vec![0];
    let result = counted(&["impl Held {\n    fn typed(self: &mut Self) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsBoxedMutably() {
    let expected = vec![0];
    let result = counted(&["impl Held {\n    fn boxed(mut self: Box<Self>) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassReceiverWhenItIsTakenMutably() {
    let expected = vec![0];
    let result =
        counted(&["impl Held {\n    fn with(mut self) -> Self {\n        self\n    }\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenAnExternalTraitImposesIt() {
    let expected = vec!["is a boolean parameter".to_string(); 2];
    let result = said(&[
        (
            "src/main/a.rs",
            "impl std::fmt::Display for Held {\n    fn fmt(&self, out: &mut Formatter) {}\n}\n",
        ),
        (
            "src/main/b.rs",
            "trait Show {\n    fn set(on: bool);\n}\nimpl Show for Held {\n    fn set(on: bool) {}\n}\n",
        ),
    ]);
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
