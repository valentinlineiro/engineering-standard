fn main() {
    let mut taken = vec![2, 1];
    taken.sort_by(|left, right| left.cmp(right));
}
