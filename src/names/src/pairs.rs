// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tables of pairs, a key beside its value, in the order they were written: what the program asks of them. A table of
//! names beside what each stands for is a list of pairs, as is a short list kept in the order its keys first came,
//! and each is asked for the value beside a key here, so that no caller walks the table itself.

/// The value beside a key in a table of pairs, the first where the key stands twice.
pub fn lookup<'table, Key, Value, Wanted>(
    pairs: &'table [(Key, Value)],
    key: &Wanted,
) -> Option<&'table Value>
where
    Key: PartialEq<Wanted>,
    Wanted: ?Sized,
{
    let (_, value) = pairs.iter().find(|(found, _)| found == key)?;
    Some(value)
}

/// The value beside a key in a table of pairs, to change it in its place.
pub fn lookup_mut<'table, Key, Value, Wanted>(
    pairs: &'table mut [(Key, Value)],
    key: &Wanted,
) -> Option<&'table mut Value>
where
    Key: PartialEq<Wanted>,
    Wanted: ?Sized,
{
    let (_, value) = pairs.iter_mut().find(|(found, _)| found == key)?;
    Some(value)
}

/// Store a value beside a key: in place of the value the key has, or after the other pairs where the table has no
/// such key yet.
pub fn put<Key: PartialEq, Value>(pairs: &mut Vec<(Key, Value)>, key: Key, value: Value) {
    match lookup_mut(pairs, &key) {
        Some(stored) => *stored = value,
        None => pairs.push((key, value)),
    }
}

/// Store a value beside a key only where the table has no such key yet, so that a key keeps the first value it was
/// given.
pub fn put_first<Key: PartialEq, Value>(pairs: &mut Vec<(Key, Value)>, key: Key, value: Value) {
    if lookup(pairs, &key).is_none() {
        pairs.push((key, value));
    }
}

/// Add an item to the list beside a key, a list of its own made after the other pairs where the table has no such
/// key yet, so that items gather under their keys in the order the keys first came.
pub fn push_onto<Key: PartialEq, Item>(pairs: &mut Vec<(Key, Vec<Item>)>, key: Key, item: Item) {
    match lookup_mut(pairs, &key) {
        Some(items) => items.push(item),
        None => pairs.push((key, vec![item])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KICK: i64 = 36;
    const SNARE: i64 = 38;
    const RIDE: i64 = 51;
    const KICK_NAME: &str = "Kick";
    const SNARE_NAME: &str = "Snare";
    const DRUMS: [(i64, &str); 2] = [(KICK, KICK_NAME), (SNARE, SNARE_NAME)];

    #[test]
    fn a_key_in_the_table_gives_its_value_and_one_outside_it_gives_none() {
        assert_eq!(lookup(&DRUMS, &SNARE), Some(&SNARE_NAME));
        assert_eq!(lookup(&DRUMS, &RIDE), None);
    }

    #[test]
    fn a_table_keyed_by_owned_text_is_asked_with_borrowed_text() {
        let counts = vec![
            (KICK_NAME.to_string(), KICK),
            (SNARE_NAME.to_string(), SNARE),
        ];
        assert_eq!(lookup(&counts, SNARE_NAME), Some(&SNARE));
    }

    #[test]
    fn a_value_put_takes_its_keys_place_or_the_end() {
        let mut names = vec![(KICK, KICK_NAME), (SNARE, KICK_NAME)];
        put(&mut names, SNARE, SNARE_NAME);
        put(&mut names, RIDE, SNARE_NAME);
        assert_eq!(
            names,
            vec![(KICK, KICK_NAME), (SNARE, SNARE_NAME), (RIDE, SNARE_NAME)]
        );
    }

    #[test]
    fn a_key_keeps_the_first_value_it_was_given() {
        let mut names = Vec::new();
        put_first(&mut names, SNARE, SNARE_NAME);
        put_first(&mut names, SNARE, KICK_NAME);
        put_first(&mut names, KICK, KICK_NAME);
        let first_given = vec![(SNARE, SNARE_NAME), (KICK, KICK_NAME)];
        assert_eq!(names, first_given);
    }

    #[test]
    fn items_gather_under_their_keys_in_the_order_the_keys_first_came() {
        let mut hits = Vec::new();
        push_onto(&mut hits, SNARE, SNARE_NAME);
        push_onto(&mut hits, KICK, KICK_NAME);
        push_onto(&mut hits, SNARE, KICK_NAME);
        let gathered = vec![
            (SNARE, vec![SNARE_NAME, KICK_NAME]),
            (KICK, vec![KICK_NAME]),
        ];
        assert_eq!(hits, gathered);
    }

    #[test]
    fn a_value_is_changed_in_its_place() {
        let mut counts = vec![(KICK, 0), (SNARE, 0)];
        if let Some(count) = lookup_mut(&mut counts, &SNARE) {
            *count += 1;
        }
        assert_eq!(counts, vec![(KICK, 0), (SNARE, 1)]);
    }
}
