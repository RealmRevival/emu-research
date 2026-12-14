//! Offline comparisons independent of game-specific decoding and serialization.
use std::collections::{BTreeMap, BTreeSet};

/// Deterministically compare two inventories without copying their contents.
pub fn compare<'a, T: PartialEq>(
    old: &'a BTreeMap<String, T>,
    new: &'a BTreeMap<String, T>,
) -> impl Iterator<Item = (&'a str, &'static str, Option<&'a T>, Option<&'a T>)> {
    old.keys()
        .chain(new.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(move |k| {
            let a = old.get(k);
            let b = new.get(k);
            let status = match (a, b) {
                (None, Some(_)) => "added",
                (Some(_), None) => "removed",
                _ if a == b => "unchanged",
                _ => "changed",
            };
            (k.as_str(), status, a, b)
        })
}
#[test]
fn sorted_union() {
    let old = BTreeMap::from([("c".into(), 2), ("a".into(), 1), ("b".into(), 2)]);
    let new = BTreeMap::from([("d".into(), 5), ("a".into(), 1), ("b".into(), 3)]);
    assert_eq!(
        compare(&old, &new)
            .map(|(name, state, ..)| (name, state))
            .collect::<Vec<_>>(),
        [
            ("a", "unchanged"),
            ("b", "changed"),
            ("c", "removed"),
            ("d", "added")
        ]
    );
}
