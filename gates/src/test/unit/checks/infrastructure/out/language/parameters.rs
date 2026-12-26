use crate::kit::parameters::counted;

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
