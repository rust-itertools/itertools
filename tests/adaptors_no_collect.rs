use itertools::Itertools;

struct PanickingCounter {
    curr: usize,
    max: usize,
}

impl Iterator for PanickingCounter {
    type Item = ();

    fn next(&mut self) -> Option<Self::Item> {
        self.curr += 1;

        assert_ne!(
            self.curr, self.max,
            "Input iterator reached maximum of {} suggesting collection by adaptor",
            self.max
        );

        Some(())
    }
}

fn no_collect_test<A, T>(to_adaptor: T)
where
    A: Iterator,
    T: Fn(PanickingCounter) -> A,
{
    let counter = PanickingCounter {
        curr: 0,
        max: 10_000,
    };
    let adaptor = to_adaptor(counter);

    for _ in adaptor.take(5) {}
}

#[test]
fn permutations_no_collect() {
    no_collect_test(|iter| iter.permutations(5))
}

#[test]
fn combinations_no_collect() {
    no_collect_test(|iter| iter.combinations(5))
}

#[test]
fn combinations_with_replacement_no_collect() {
    no_collect_test(|iter| iter.combinations_with_replacement(5))
}
#[test]
fn array_combinations_with_replacement_no_collect() {
    no_collect_test(|iter| iter.array_combinations_with_replacement::<5>())
}

#[test]
fn zero_length_combinations_with_replacement_leave_the_source_untouched() {
    let mut source = 0..3;
    let mut combinations = source.by_ref().combinations_with_replacement(0);
    assert_eq!(combinations.next(), Some(vec![]));
    assert_eq!(combinations.next(), None);
    assert_eq!(combinations.next(), None);
    assert_eq!(source.next(), Some(0));

    let mut arrays = source.by_ref().array_combinations_with_replacement::<0>();
    assert_eq!(arrays.nth(1), None);
    assert_eq!(source.next(), Some(1));
}

#[test]
fn count_zero_length_combinations_with_replacement() {
    let mut source = 0..3;
    assert_eq!(source.by_ref().combinations_with_replacement(0).count(), 1);
    assert_eq!(source.next(), Some(0));

    let mut arrays = source.by_ref().array_combinations_with_replacement::<0>();
    assert_eq!(arrays.next(), Some([]));
    assert_eq!(arrays.count(), 0);
    assert_eq!(source.next(), Some(1));
}
