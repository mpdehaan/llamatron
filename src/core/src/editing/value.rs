// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row's value: the object's own getter, which gives the setting's default where nothing is stored, and its own
//! setter, which validates what it is given; held so that rows of every kind of value stand in one list.

use std::rc::Rc;

use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::refusal::Refusal;

/// How a row reads a value from the object, as a plain value.
type ValueReader<O> = Box<dyn Fn(&O) -> PlainValue>;
/// How a row stores a plain value through the object's setter, or why the object refused it.
type ValueWriter<O> = Box<dyn Fn(&mut O, &PlainValue) -> Result<(), Refusal>>;
/// How a row reads a person's typed text as a plain value, or why it refuses the text.
pub(crate) type TypedReading = Rc<dyn Fn(&str) -> Result<PlainValue, Refusal>>;

/// A row's value: what the object itself holds, its setter, and what it plays.
pub struct ValueAccess<O> {
    own: ValueReader<O>,
    played: ValueReader<O>,
    store: ValueWriter<O>,
    reading: TypedReading,
}

impl<O: 'static> ValueAccess<O> {
    /// A setting's value: `own` gives what the object holds (None where the file leaves the setting out), `set` takes
    /// the same (None taking the setting out), and `played` gives the value in effect, the default or what comes from
    /// above where nothing is held.
    pub fn of<V: AsPlain + 'static>(
        own: impl Fn(&O) -> Option<V> + 'static,
        set: impl Fn(&mut O, Option<V>) -> Result<(), Refusal> + 'static,
        played: impl Fn(&O) -> V + 'static,
    ) -> ValueAccess<O> {
        ValueAccess {
            own: Box::new(move |object| own(object).to_plain()),
            played: Box::new(move |object| played(object).to_plain()),
            store: Box::new(move |object, plain| stored(object, plain, &set)),
            reading: reading_as::<V>(),
        }
    }

    /// A setting's value read and stored as plain values, for a setting whose kind turns its typed value into one.
    pub fn plain(
        own: impl Fn(&O) -> PlainValue + 'static,
        set: impl Fn(&mut O, &PlainValue) -> Result<(), Refusal> + 'static,
        played: impl Fn(&O) -> PlainValue + 'static,
    ) -> ValueAccess<O> {
        ValueAccess {
            own: Box::new(own),
            played: Box::new(played),
            store: Box::new(set),
            reading: Rc::new(|_| Err(Refusal::wrong_kind())),
        }
    }

    /// The value, a typed text read as `reading` says, such as by its setting's kind.
    pub fn read_typed_by(
        self,
        reading: impl Fn(&str) -> Result<PlainValue, Refusal> + 'static,
    ) -> ValueAccess<O> {
        ValueAccess { reading: Rc::new(reading), ..self }
    }

    /// A setting's value with no default and nothing from above: what plays is what the object holds.
    pub fn held<V: AsPlain + 'static>(
        own: impl Fn(&O) -> Option<V> + Clone + 'static,
        set: impl Fn(&mut O, Option<V>) -> Result<(), Refusal> + 'static,
    ) -> ValueAccess<O> {
        let played = own.clone();
        ValueAccess {
            own: Box::new(move |object| own(object).to_plain()),
            played: Box::new(move |object| played(object).to_plain()),
            store: Box::new(move |object, plain| stored(object, plain, &set)),
            reading: reading_as::<V>(),
        }
    }

    /// What the object itself holds; nothing where it holds nothing.
    pub fn own(&self, object: &O) -> PlainValue {
        (self.own)(object)
    }

    /// The value in effect.
    pub fn played(&self, object: &O) -> PlainValue {
        (self.played)(object)
    }

    /// Stores a value through the object's setter, nothing taking the setting out; refused where it is of another kind
    /// or the object refuses it.
    pub fn store(&self, object: &mut O, plain: &PlainValue) -> Result<(), Refusal> {
        (self.store)(object, plain)
    }

    /// How the value reads a person's typed text.
    pub(crate) fn reading(&self) -> TypedReading {
        Rc::clone(&self.reading)
    }
}

/// A typed text read as a value of type V.
fn reading_as<V: AsPlain>() -> TypedReading {
    Rc::new(|text| V::typed(text).map(|value| value.to_plain()))
}

/// A plain value stored through a setter.
fn stored<O, V: AsPlain>(
    object: &mut O,
    plain: &PlainValue,
    set: &impl Fn(&mut O, Option<V>) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let value = Option::<V>::from_plain(plain).ok_or_else(Refusal::wrong_kind)?;
    set(object, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up object with one count that may not go past a limit, and plays one where it holds none.
    struct Counter {
        count: Option<i64>,
    }

    const MOST: i64 = 9;
    const PLAYED_WHEN_UNSET: i64 = 1;

    impl Counter {
        fn own_count(&self) -> Option<i64> {
            self.count
        }

        fn count(&self) -> i64 {
            self.count.unwrap_or(PLAYED_WHEN_UNSET)
        }

        fn set_count(&mut self, count: Option<i64>) -> Result<(), Refusal> {
            self.count = checked(count)?;
            Ok(())
        }
    }

    /// A count refused past the most allowed.
    fn checked(count: Option<i64>) -> Result<Option<i64>, Refusal> {
        match count {
            Some(count) if count > MOST => Err(Refusal::new(String::from("too many"))),
            _ => Ok(count),
        }
    }

    fn count_value() -> ValueAccess<Counter> {
        ValueAccess::of(Counter::own_count, Counter::set_count, Counter::count)
    }

    #[test]
    fn a_value_reads_what_is_held_and_what_plays_and_stores_through_the_setter() {
        let value = count_value();
        let mut counter = Counter { count: None };
        assert_eq!(value.own(&counter), PlainValue::Nothing);
        assert_eq!(value.played(&counter), PlainValue::Whole(PLAYED_WHEN_UNSET));
        let three = 3;
        assert_eq!(value.store(&mut counter, &PlainValue::Whole(three)), Ok(()));
        assert_eq!(value.own(&counter), PlainValue::Whole(three));
        assert_eq!(value.store(&mut counter, &PlainValue::Nothing), Ok(()));
        assert_eq!(value.own(&counter), PlainValue::Nothing);
    }

    #[test]
    fn the_object_refuses_a_bad_value_and_keeps_its_own() {
        let value = count_value();
        let mut counter = Counter { count: Some(1) };
        assert!(value.store(&mut counter, &PlainValue::Whole(MOST + 1)).is_err());
        assert!(value.store(&mut counter, &PlainValue::Flag(true)).is_err());
        assert_eq!(counter.count, Some(1));
    }
}
