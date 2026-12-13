use core::ops::{Bound, ControlFlow};

/// Find the position and value of the first element satisfying a predicate.
///
/// The iterator is not advanced past the first element found.
///
/// See [`.find_position_in()`](crate::Itertools::find_position_in) for more information.
pub fn find_position_in<R, P, I>(iter: I, range: R, mut pred: P) -> Option<(usize, I::Item)>
where
    I: IntoIterator,
    P: FnMut(&I::Item) -> bool,
    R: core::ops::RangeBounds<usize>,
{
    position_with(&mut iter.into_iter(), range, |i, elem| {
        pred(&elem).then_some((i, elem))
    })
}

/// Searches for an element in an iterator, returning its index.
///
/// Ignore elements outside the given range.
///
/// The iterator is not advanced past the first element found.
///
/// See [`.position_in()`](crate::Itertools::position_in) for more information.
pub fn position_in<R, P, I>(iter: I, range: R, mut pred: P) -> Option<usize>
where
    I: IntoIterator,
    P: FnMut(I::Item) -> bool,
    R: core::ops::RangeBounds<usize>,
{
    position_with(&mut iter.into_iter(), range, |i, elem| {
        pred(elem).then_some(i)
    })
}

fn position_with<Brk, R, P, I>(iter: &mut I, range: R, mut pred: P) -> Option<Brk>
where
    I: Iterator,
    P: FnMut(usize, I::Item) -> Option<Brk>,
    R: core::ops::RangeBounds<usize>,
{
    let skips = match range.start_bound() {
        Bound::Included(0) | Bound::Unbounded => None,
        Bound::Included(&n) => Some(n - 1),
        Bound::Excluded(&n) => Some(n),
    };
    let takes = match range.end_bound() {
        Bound::Included(&n) => n.checked_add(1),
        Bound::Excluded(&n) => Some(n),
        Bound::Unbounded => None,
    };
    if let Some(skips) = skips {
        let _ = iter.nth(skips);
    }
    let init = skips.map_or(0, |it| it + 1);
    let result = iter.by_ref().try_fold(init, |acc, ele| {
        if matches!(takes, Some(takes) if acc >= takes) {
            ControlFlow::Break(None)
        } else if let Some(brk) = pred(acc, ele) {
            ControlFlow::Break(Some(brk))
        } else if Some(acc + 1) == takes {
            ControlFlow::Break(None)
        } else {
            ControlFlow::Continue(acc + 1)
        }
    });
    match result {
        ControlFlow::Continue(_) => None,
        ControlFlow::Break(it) => it,
    }
}
