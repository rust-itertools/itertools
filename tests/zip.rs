use itertools::multizip;
use itertools::EitherOrBoth::{Both, Left, Right};
use itertools::Itertools;

#[test]
fn zip_longest_fused() {
    let a = [Some(1), None, Some(3), Some(4)];
    let b = [1, 2, 3];

    let unfused = a
        .iter()
        .batching(|it| *it.next().unwrap())
        .zip_longest(b.iter().cloned());
    itertools::assert_equal(unfused, vec![Both(1, 1), Right(2), Right(3)]);
}

#[test]
fn test_zip_longest_size_hint() {
    let ones = std::iter::repeat(1);
    let v: &[_] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    let v2 = &[10, 11, 12];

    assert_eq!(ones.zip_longest(v.iter()).size_hint(), (usize::MAX, None));

    assert_eq!(v.iter().zip_longest(v2.iter()).size_hint(), (10, Some(10)));
}

#[test]
fn test_double_ended_zip_longest() {
    let xs = [1, 2, 3, 4, 5, 6];
    let ys = [1, 2, 3, 7];
    let a = xs.iter().copied();
    let b = ys.iter().copied();
    let mut it = a.zip_longest(b);
    assert_eq!(it.next(), Some(Both(1, 1)));
    assert_eq!(it.next(), Some(Both(2, 2)));
    assert_eq!(it.next_back(), Some(Left(6)));
    assert_eq!(it.next_back(), Some(Left(5)));
    assert_eq!(it.next_back(), Some(Both(4, 7)));
    assert_eq!(it.next(), Some(Both(3, 3)));
    assert_eq!(it.next(), None);
}

#[test]
#[should_panic(expected = "itertools: .zip_eq() reached end of one iterator before the other")]
fn zip_eq_fold_panics_when_b_is_longer() {
    (0..2).zip_eq(0..3).fold((), |(), _| ());
}

#[test]
fn multizip_fold_stops_at_first_exhausted_input() {
    let mut first = (0..2).chain(2..5);
    let mut last = 10..15;
    let mut zipped = multizip((&mut first, 0..2, &mut last));

    assert_eq!(zipped.next(), Some((0, 0, 10)));
    let sum = zipped.fold(0, |acc, (a, b, c)| acc + a + b + c);
    assert_eq!(sum, 13);
    assert_eq!(first.next(), Some(3));
    assert_eq!(last.next(), Some(12));
}

#[test]
fn multizip_rfold_aligns_remaining_inputs() {
    let mut first = 0..6;
    let mut last = 10..17;
    let mut zipped = multizip((&mut first, 20..24, &mut last));
    assert_eq!(zipped.next(), Some((0, 20, 10)));

    let rows = zipped.rfold(Vec::new(), |mut rows, row| {
        rows.push(row);
        rows
    });

    assert_eq!(rows, [(3, 23, 13), (2, 22, 12), (1, 21, 11)]);
    assert_eq!(first.next(), None);
    assert_eq!(last.next(), None);
}

#[test]
fn multizip_rfold_polls_remaining_inputs_at_the_end() {
    let mut inner = 0..4;
    let last = multizip((&mut inner, 0..2)).rev();
    let count = multizip((0..2, last)).rfold(0, |n, _| n + 1);

    assert_eq!(count, 2);
    // The final next_back on last consumes 2 before its second input ends.
    assert_eq!(inner.next(), Some(3));
}

#[test]
fn test_double_ended_zip() {
    let xs = [1, 2, 3, 4, 5, 6];
    let ys = [1, 2, 3, 7];
    let a = xs.iter().copied();
    let b = ys.iter().copied();
    let mut it = multizip((a, b));
    assert_eq!(it.next_back(), Some((4, 7)));
    assert_eq!(it.next_back(), Some((3, 3)));
    assert_eq!(it.next_back(), Some((2, 2)));
    assert_eq!(it.next_back(), Some((1, 1)));
    assert_eq!(it.next_back(), None);
}

#[test]
/// The purpose of this test is not really to test the iterator mechanics itself, rather that it
/// compiles and accepts temporary values as inputs, as those would be valid when not used with the
/// izip! macro and zipped manually via .zip calls
fn test_izip_with_temporaries() {
    struct Owned {
        data: Vec<i32>,
    }

    impl Owned {
        fn new(val: i32) -> Self {
            Self {
                data: vec![val; 10],
            }
        }

        fn as_view(&self) -> View<'_> {
            View {
                data: self.data.as_slice(),
            }
        }
    }

    struct View<'a> {
        data: &'a [i32],
    }

    impl View<'_> {
        fn iter(&self) -> impl Iterator<Item = &i32> {
            self.data.iter()
        }
    }

    let a = Owned::new(0);
    let b = Owned::new(1);
    let c = Owned::new(2);

    let mut sum = 0;

    for (x, y, z) in itertools::izip!(a.as_view().iter(), b.as_view().iter(), c.as_view().iter()) {
        sum += x + y + z;
    }

    assert_eq!(sum, 30);
}
