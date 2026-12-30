// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every edit of the set a person makes, whole or not at all: an operation's, a field's and an own editor's alike, one
//! undo step each, or one for all of a gesture's.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::fields::field_edits::{edited, Edited, FieldEdit};
use llamatron_model::objects::pattern::hit_edits::KitPlace;
use llamatron_model::objects::pattern::kit_hits::HitVelocity;

use crate::history::shown_steps;
use crate::navigation::gesture::{GestureOwner, GesturePhase, OpenGesture, TypedDigits};
use crate::set_session::SetSession;

/// A field drawn as a gauge: the rows it is read and changed through, and its setting.
pub struct GaugeField<'a> {
    pub rows: &'a SharedRows,
    pub setting: SettingId,
}

impl SetSession {
    /// Make an edit of the set as one undo step, or as part of the one of the gesture that makes it, whole or not at all:
    /// refused, nothing changed; a change that leaves the set as it was leaves its unsaved changes as they were
    /// (3090 A). Any edit but one of its own ends the gesture going on. A change of the global settings is saved to their
    /// file at once and makes no undo step (3639 A), a save that fails told on the status line, and the sound output they
    /// choose plays from then on. A pending object the change filled in further is stored where it is shown, as one step
    /// of its own history. A note whose pitch the change wrote is heard. What the change answers is given back.
    pub fn edit<T>(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        if self.gesture.as_ref().is_none_or(|gesture| gesture.phase == GesturePhase::Paused) {
            self.end_gesture();
        }
        let pending = self.pending_steps().map(|steps| steps.current().clone());
        let (answered, filled_in, heard) = self.document.change_whole_set(|edited, random| {
            edited.pending = pending;
            let answered = change(edited, random)?;
            Ok::<_, Refused>((answered, edited.pending.take(), edited.heard_note))
        })?;
        self.record_pending(filled_in);
        self.document.record_edit();
        if let Some(start) = heard {
            self.hear_note(start);
        }
        if let Err(error) = self.document.save_global_settings() {
            self.tell(error.into_message());
        }
        self.follow_sound_output();
        Ok(answered)
    }

    /// The object a person is filling in as an edit left it, stored where it is shown: one step of its history where a
    /// field of it changed; or no step any more, where the edit answered it.
    fn record_pending(&mut self, object: Option<SharedPending>) {
        let scope = self.document.scope();
        let Some(steps) = shown_steps(&mut self.dialog) else { return };
        match object {
            Some(object) => {
                steps.record(object, |one, other| one.first_changed_field(other, scope).is_none());
            }
            None => steps.start_over(),
        }
    }

    /// Whose the gesture going on is; none where none goes on, as after a save, which ends it.
    pub fn gesture_owner(&self) -> Option<&GestureOwner> {
        let is_going_on = self
            .pending_steps()
            .map_or_else(|| self.document.is_in_gesture(), |steps| steps.is_in_gesture());
        self.gesture.as_ref().filter(|_| is_going_on).map(|gesture| &gesture.owner)
    }

    /// Begin a gesture on what is shown, the one going on ended: every change its owner makes until it ends is one undo
    /// step.
    pub fn begin_gesture(&mut self, owner: GestureOwner) {
        self.end_gesture();
        match shown_steps(&mut self.dialog) {
            Some(steps) => steps.begin_gesture(),
            None => self.document.begin_gesture(),
        }
        self.gesture = Some(OpenGesture::from_owner(owner));
    }

    /// The edits made from now until `pause_gesture` are part of an owner's gesture, begun now unless it is the one going
    /// on.
    pub fn resume_gesture(&mut self, owner: GestureOwner) {
        if self.gesture_owner() != Some(&owner) {
            self.begin_gesture(owner);
        }
        self.set_gesture_phase(GesturePhase::Changing);
    }

    /// The next edit is part of the gesture going on only once its owner resumes it, and any other ends it.
    pub fn pause_gesture(&mut self) {
        self.set_gesture_phase(GesturePhase::Paused);
    }

    fn set_gesture_phase(&mut self, phase: GesturePhase) {
        if let Some(gesture) = &mut self.gesture {
            gesture.phase = phase;
        }
    }

    /// Put what is shown back as it was before the gesture going on, which continues, for its next change to be made from
    /// there.
    pub fn revert_gesture(&mut self) {
        match shown_steps(&mut self.dialog) {
            Some(steps) => steps.revert_gesture(),
            None => self.document.revert_gesture(),
        }
    }

    /// End the gesture going on, where one is, its changes one undo step of what is shown, or taken back where they only
    /// show what a choice would do.
    pub fn end_gesture(&mut self) {
        if self.scale_flyout().is_some() {
            self.revert_gesture();
        }
        self.gesture = None;
        self.document.end_gesture();
        let scope = self.document.scope();
        if let Some(steps) = shown_steps(&mut self.dialog) {
            steps.end_gesture(|one, other| one.first_changed_field(other, scope).is_none());
        }
    }

    /// End the gesture going on where it is an owner's.
    pub fn end_gesture_of(&mut self, owner: &GestureOwner) {
        if self.gesture_owner() == Some(owner) {
            self.end_gesture();
        }
    }

    /// Step a gauge up or down by one, as part of an owner's gesture: a step back after a step gives the value it had, also
    /// a value between two steps. A step out from either end of the gauge changes nothing, and is not one to step back
    /// from.
    pub fn step_gauge(&mut self, owner: GestureOwner, gauge: &GaugeField<'_>, direction: i64) {
        let Some(row) = gauge.rows.row(self.document.scope(), gauge.setting) else { return };
        if edited(&row, FieldEdit::Step(direction)) != Edited::Keeps {
            let steps = self.steps_moved(&owner) + direction;
            self.move_gauge(owner, gauge, steps);
        }
    }

    /// Step a hit of a kit in its lane up or down by one, as part of an owner's gesture, as a gauge is stepped: a step
    /// back after a step gives the number it was. A step that does not move the number is not one to step back from. The
    /// velocity the hit then has is the one the page steps a hit at the Default velocity from next.
    pub fn step_hit(&mut self, owner: GestureOwner, place: &KitPlace, direction: i64) {
        let hit = place.hit(self.document.setlist());
        let first = self.gesture_of(&owner).and_then(|gesture| gesture.first_hit.clone());
        let first = first.unwrap_or_else(|| place.clone());
        let next = place.stepped_hit(hit, direction);
        if next != hit {
            let is_moved = next != place.stepped_hit(hit, 0);
            let steps = self.steps_moved(&owner) + if is_moved { direction } else { 0 };
            self.move_from_first(owner, steps, |session| {
                if let Some(gesture) = &mut session.gesture {
                    gesture.first_hit = Some(first.clone());
                }
                session.edit(|scope, _| first.step_hit(scope, steps))
            });
        }
        let stepped = place.hit(self.document.setlist()).map(|hit| hit.velocity);
        let velocity = stepped.unwrap_or(HitVelocity::Default).or_default(first.velocity);
        self.navigation.trail_mut().top_mut().pattern.store_velocity(velocity);
    }

    /// Move a gauge, as part of an owner's gesture, to where so many steps of `[` or `]` take it from the value it had as
    /// the gesture began; a refusal shown.
    pub fn move_gauge(&mut self, owner: GestureOwner, gauge: &GaugeField<'_>, steps: i64) {
        if steps == self.steps_moved(&owner) {
            return;
        }
        let step = FieldEdit::Step(steps);
        self.move_from_first(owner, steps, |session| {
            session.edit(|scope, _| gauge.rows.edit(scope, gauge.setting, step))
        });
    }

    /// Make a change of so many steps of `[` or `]`, as part of an owner's gesture, to what is shown as it was when the
    /// gesture began, in place of the steps the gesture made before; a refusal shown.
    fn move_from_first(
        &mut self,
        owner: GestureOwner,
        steps: i64,
        change: impl FnOnce(&mut SetSession) -> Result<(), Refused>,
    ) {
        self.resume_gesture(owner);
        self.revert_gesture();
        let done = change(self);
        if let Some(gesture) = &mut self.gesture {
            gesture.steps = steps;
        }
        self.pause_gesture();
        if let Err(refusal) = done {
            self.show_refusal(refusal);
        }
    }

    /// The steps an owner's gesture has moved what it steps; none where the gesture going on is not the owner's.
    fn steps_moved(&self, owner: &GestureOwner) -> i64 {
        self.gesture_of(owner).map_or(0, |gesture| gesture.steps)
    }

    /// The gesture going on, where it is an owner's.
    fn gesture_of(&self, owner: &GestureOwner) -> Option<&OpenGesture> {
        self.gesture.as_ref().filter(|_| self.gesture_owner() == Some(owner))
    }

    /// Note the digits typed on a place of the page; whose gesture the change they make is part of: the one going on
    /// where they continue the number typed there, else a new one.
    pub fn note_digits(&mut self, typed: TypedDigits) -> GestureOwner {
        let visit = self.navigation.trail_mut().top_mut();
        let is_continuing = visit.typed.as_ref().is_some_and(|before| typed.is_continuing(before));
        let owner = GestureOwner::Digits(visit.place_at(typed.place().clone()));
        visit.typed = Some(typed);
        if !is_continuing {
            self.begin_gesture(owner.clone());
        }
        owner
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::objects::setlist::Setlist;

    use crate::history::HistoryDirection;
    use crate::navigation::focus::Focus;
    use crate::navigation::gesture::GestureOwner;
    use crate::set_session::SetSession;

    /// What an edit ends with once it has copied the set's patterns: made, or refused.
    const MADE: Result<(), Refused> = Ok(());

    fn refused() -> Result<(), Refused> {
        Err(Refused::said(String::new()))
    }

    /// An edit that copies every pattern of the set, then ends as given.
    fn copy_every_pattern(
        session: &mut SetSession,
        ending: Result<(), Refused>,
    ) -> Result<(), Refused> {
        session.edit(|scope, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            ending
        })
    }

    /// An edit that changes the set is made, as one undo step, and leaves unsaved changes.
    #[test]
    fn an_edit_that_changes_the_set_is_one_undo_step() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let steps = session.document.undo_step_count();
        assert!(copy_every_pattern(&mut session, MADE).is_ok(), "the edit is made");
        assert_ne!(session.document.setlist(), &before, "the set changed");
        assert_eq!(session.document.undo_step_count(), steps + 1, "one undo step");
        assert!(session.document.is_dirty(), "the change is unsaved");
    }

    /// An edit refused partway through its change leaves the set as it was, unsaved changes and history alike.
    #[test]
    fn an_edit_refused_partway_through_changes_nothing() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let steps = session.document.undo_step_count();
        assert!(copy_every_pattern(&mut session, refused()).is_err(), "the edit is refused");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert_eq!(session.document.undo_step_count(), steps, "no undo step");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// An edit that leaves the set as it was leaves it with no unsaved changes and makes no undo step (3090 A).
    #[test]
    fn an_edit_that_changes_nothing_leaves_nothing_unsaved() {
        let mut session = SetSession::new(empty_set());
        let steps = session.document.undo_step_count();
        assert!(session.edit(|_, _| Ok(())).is_ok(), "the edit is made");
        assert_eq!(session.document.undo_step_count(), steps, "no undo step");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// How many edits each gesture of the tests makes.
    const EDITS_IN_GESTURE: usize = 2;

    /// What ends a gesture.
    type GestureEnd = fn(&mut SetSession);

    /// The edits that a press of the pointer makes, one after another.
    fn change_in_gesture(session: &mut SetSession) {
        for _ in 0..EDITS_IN_GESTURE {
            session.resume_gesture(GestureOwner::Press);
            assert!(copy_every_pattern(session, MADE).is_ok(), "the gesture's edit is made");
            session.pause_gesture();
        }
    }

    /// The set after each undo there is, as many as there are.
    fn undo_every_step(session: &mut SetSession) -> Vec<Setlist> {
        let steps = 0..session.document.undo_step_count();
        steps
            .map(|_| {
                session.step_history(HistoryDirection::Undo);
                session.document.setlist().clone()
            })
            .collect()
    }

    /// Whatever ends a gesture, its edits are one undo step, and its owner's next edits are another.
    #[test]
    fn the_edits_of_a_gesture_are_one_undo_step_whatever_ends_it() {
        let ends: &[(&str, GestureEnd)] = &[
            ("its own end", SetSession::end_gesture),
            ("another gesture", |session| {
                let place = session.navigation.trail().top().place_at(Focus::GridCell);
                session.begin_gesture(GestureOwner::Steps(place));
            }),
            ("a song turned to", |session| {
                let song = session.document.current_song_name().to_string();
                session.document.select_song(&song);
            }),
        ];
        for (name, end) in ends {
            let mut session = SetSession::new(empty_set());
            let first = session.document.setlist().clone();
            change_in_gesture(&mut session);
            let between = session.document.setlist().clone();
            end(&mut session);
            change_in_gesture(&mut session);
            assert_eq!(undo_every_step(&mut session), [between, first], "{name}");
        }
    }

    /// An edit made while a gesture goes on is an undo step of its own, between the gesture's edits before it and those
    /// after it.
    #[test]
    fn an_edit_that_is_not_the_gestures_is_an_undo_step_of_its_own() {
        let mut session = SetSession::new(empty_set());
        let first = session.document.setlist().clone();
        change_in_gesture(&mut session);
        let before_edit = session.document.setlist().clone();
        assert!(copy_every_pattern(&mut session, MADE).is_ok(), "the edit is made");
        let after_edit = session.document.setlist().clone();
        change_in_gesture(&mut session);
        assert_eq!(undo_every_step(&mut session), [after_edit, before_edit, first]);
    }

    /// A gesture put back to where it began, as a drag back to its first place, leaves the set as it was before it, with
    /// no undo step and nothing unsaved.
    #[test]
    fn a_gesture_put_back_to_where_it_began_leaves_the_set_as_it_was() {
        let mut session = SetSession::new(empty_set());
        let first = session.document.setlist().clone();
        change_in_gesture(&mut session);
        session.revert_gesture();
        session.end_gesture();
        assert_eq!(session.document.setlist(), &first);
        assert_eq!(session.document.undo_step_count(), 0, "no undo step");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// Undo in a gesture takes back its edits, and Redo makes them again.
    #[test]
    fn undo_in_a_gesture_takes_back_its_edits_and_redo_makes_them_again() {
        let mut session = SetSession::new(empty_set());
        let first = session.document.setlist().clone();
        change_in_gesture(&mut session);
        let changed = session.document.setlist().clone();
        session.step_history(HistoryDirection::Undo);
        assert_eq!(session.document.setlist(), &first);
        assert!(!session.document.is_dirty(), "nothing is unsaved");
        session.step_history(HistoryDirection::Redo);
        assert_eq!(session.document.setlist(), &changed);
    }
}
