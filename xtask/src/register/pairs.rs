//! Which of two lists belong together: rows of a table before and after a change, and rows of the register.

use conformance_register::{Row, Venue};

use super::steps::sizes;

/// Takes away pairs that are the same.
pub fn cancel<T>(before: &mut Vec<T>, now: &mut Vec<T>, same: impl Fn(&T, &T) -> bool) {
    before.retain(|a| {
        let Some(i) = now.iter().position(|b| same(a, b)) else { return true };
        now.remove(i);
        false
    });
}

/// Takes out those that are most alike, unless one of the two is as much like a third.
pub fn pair<'a, T>(was: &mut Vec<&'a T>, is: &mut Vec<&'a T>, alike: impl Fn(&T, &T) -> usize) -> Vec<(&'a T, &'a T)> {
    let likeness: Vec<Vec<usize>> = was.iter().map(|a| is.iter().map(|b| alike(a, b)).collect()).collect();
    let mut found = Vec::new();
    for (i, row) in likeness.iter().enumerate() {
        let best = |k: &usize| row[*k] > 0 && row.iter().chain(likeness.iter().map(|other| &other[*k])).filter(|n| **n >= row[*k]).count() == 2;
        found.extend((0..row.len()).find(best).map(|k| (was[i], is[k])));
    }
    was.retain(|a| !found.iter().any(|(taken, _)| std::ptr::eq(*taken, *a)));
    is.retain(|b| !found.iter().any(|(_, taken)| std::ptr::eq(*taken, *b)));
    found
}

/// How many words two texts share, if that is at least half of the longer one or all of the shorter.
pub fn shared(a: &str, b: &str) -> usize {
    let split = |text: &str| text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
    let (mut a, mut b) = (split(a), split(b));
    let (first, longer, shorter) = (a.len(), a.len().max(b.len()), a.len().min(b.len()));
    cancel(&mut a, &mut b, |a, b| a == b);
    Some(first - a.len()).filter(|same| same * 2 >= longer || *same == shorter).unwrap_or(0)
}

/// How much two rows of a check look like one whose quantity was put into other words: 0 if anything else about what they
/// measure differs. A test may take the place of a design script at the same time.
pub fn reworded(old: &Row, new: &Row) -> usize {
    let venue = if old.venue == Venue::DesignScript { old.venue } else { new.venue };
    let put = Row { quantity: old.quantity.clone(), venue, state: old.state, error: old.error, decimals: old.decimals, note: old.note.clone(), ..new.clone() };
    if put == *old && sizes(&old.quantity) == sizes(&new.quantity) { 1 + shared(&old.quantity, &new.quantity) } else { 0 }
}
