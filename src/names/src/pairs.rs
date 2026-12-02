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
    fn a_value_is_changed_in_its_place() {
        let mut counts = vec![(KICK, 0), (SNARE, 0)];
        if let Some(count) = lookup_mut(&mut counts, &SNARE) {
            *count += 1;
        }
        assert_eq!(counts, vec![(KICK, 0), (SNARE, 1)]);
    }
}
