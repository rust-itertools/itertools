use std::ops::Bound;

use itertools::Itertools;

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

#[test]
fn position_in() {
    let iter = || 0..=5;
    let is_even_map = |(i, elem)| is_even(elem).then_some(i);

    assert_eq!(iter().position_in(.., is_even), Some(0));

    for from in 0..7 {
        assert_eq!(
            iter().position_in(from.., is_even),
            iter().enumerate().get(from..).find_map(is_even_map)
        );
        assert_eq!(
            iter().position_in((Bound::Excluded(from), Bound::Unbounded), is_even),
            iter().enumerate().skip(from + 1).find_map(is_even_map)
        );

        for take in from..7 {
            assert_eq!(
                iter().position_in(from..take, is_even),
                iter().enumerate().get(from..take).find_map(is_even_map)
            );
            assert_eq!(
                iter().position_in(from..=take, is_even),
                iter().enumerate().get(from..=take).find_map(is_even_map)
            );
            assert_eq!(
                iter().position_in((Bound::Excluded(from), Bound::Excluded(take)), is_even),
                iter()
                    .enumerate()
                    .skip(from + 1)
                    .take((take - from).saturating_sub(1))
                    .find_map(is_even_map)
            );
            assert_eq!(
                iter().position_in((Bound::Excluded(from), Bound::Included(take)), is_even),
                iter()
                    .enumerate()
                    .skip(from + 1)
                    .take(take - from)
                    .find_map(is_even_map)
            );
        }
    }
}

#[test]
fn multi_call_position_in() {
    let mut iter = 0..8;
    assert_eq!(iter.position_in(3.., is_even), Some(4));
    itertools::assert_equal(iter, 5..8);

    let mut iter = 0..8;
    assert_eq!(iter.position_in(4..=4, is_even), Some(4));
    itertools::assert_equal(iter, 5..8);

    let mut iter = 0..8;
    assert_eq!(iter.position_in(3..=3, is_even), None);
    itertools::assert_equal(iter, 4..8);

    let mut iter = 0..8;
    assert_eq!(iter.position_in(3..3, is_even), None);
    itertools::assert_equal(iter, 4..8);
}
