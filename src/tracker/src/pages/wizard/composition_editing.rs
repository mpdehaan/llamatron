// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Editing the notes of the song wizard's Composition tab (WIZ-59.9, WIZ-59.34, WIZ-59.38), as the retired wizard did:
//! Edit Notes writes a draft of the set with the song the wizard would make, holds it over the set being edited, and
//! opens the pattern editor on the tune of the node's section in it. When the editor closes, the draft is put away and
//! the notes, where a person changed them, are kept as the node's own, written by hand, which the wizard never
//! rewrites. A choice or Another Take that would rewrite notes written by hand first asks, and YES gives them up.

use std::convert::Infallible;
use std::rc::Rc;

use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::setlist::Setlist;
use llamatron_music_theory::tune::TuneNote;
use llamatron_session::document::Document;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::composition::{Composition, TuneNode};
use llamatron_song_writing::chorus_methods::lines::LINE_TICKS;
use llamatron_song_writing::chorus_tune::CHORUS_TUNE_BARS;
use llamatron_song_writing::make_song;
use llamatron_song_writing::pre_chorus_tune::PRE_CHORUS_BARS;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;
use llamatron_song_writing::writing::tune::tune_of_pattern;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
use llamatron_strings::{errors, legends, messages};

use super::state::ChartPurpose;
use super::SharedState;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, MessageDialog};
use crate::fields::field::Field;
use crate::pages::pattern::open_pattern;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

/// A change of the Composition tab's choices, kept so that a question can make it once answered.
pub(super) type CompositionChange = Rc<dyn Fn(&mut Composition) -> Result<(), ValueError>>;

/// The notes being edited: the node, the kind of section whose tune the pattern editor has open, the pattern's name in
/// the draft, and its notes as they were opened.
pub(super) struct TuneEdit {
    node: TuneNode,
    pattern: String,
    before: Vec<TuneNote>,
}

/// What a node is called where a message names it.
fn node_name(node: TuneNode) -> String {
    let name = match node {
        TuneNode::MainIdea => labels::MSG_WIZARD_MAIN_IDEA_NODE,
        TuneNode::Chorus => labels::MSG_WIZARD_CHORUS_NODE,
        TuneNode::Verse => labels::MSG_WIZARD_VERSE_NODE,
        TuneNode::PreChorus => labels::MSG_WIZARD_PRE_CHORUS_NODE,
    };
    name.to_lowercase()
}

/// Edit Notes on a node whose tune is heard in the sections of a part.
pub(super) fn edit_notes_button(state: &SharedState, node: TuneNode, part: SectionKind) -> Field {
    let pressed = state.clone();
    Field::bracketed_button(labels::MSG_WIZARD_EDIT_NOTES_BUTTON, legends::MSG_EDIT_NOTES_WHAT)
        .on_press(move |app| edit_notes(app, &pressed, node, part))
}

/// Opens the pattern editor on the tune of the first section of a part, in a draft of the set with the song the wizard
/// would make.
fn edit_notes(app: &mut App, state: &SharedState, node: TuneNode, part: SectionKind) {
    if app.session.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    let (name, choices, chart) = {
        let mut state = state.borrow_mut();
        let name = state.song_name(app.session.document.setlist());
        (name, state.choices().clone(), state.chart(ChartPurpose::Chosen))
    };
    let draft = make_song(app.session.document.setlist(), &choices, &name)
        .and_then(|setlist| tune_in_draft(setlist, &name, scene_of(&chart, part)));
    let (document, pattern, before) = match draft {
        Ok(found) => found,
        Err(problem) => {
            let shown = MessageDialog::new(errors::ERR_CANT_EDIT_NOTES_TITLE, vec![problem]);
            app.show_dialog(Box::new(shown));
            return;
        }
    };
    state.borrow_mut().set_editing(Some(TuneEdit { node, pattern: pattern.clone(), before }));
    app.session.open_draft(document);
    app.show_page(open_pattern(app, &pattern));
}

/// The scene of the first section of a part, the made song holding a scene a section.
fn scene_of(chart: &Chart, part: SectionKind) -> usize {
    chart.sections.iter().position(|section| section.part == part).unwrap_or(0)
}

/// The draft, the name of the tune's pattern in a scene of its song, and the tune's notes as written.
fn tune_in_draft(
    setlist: Setlist,
    song: &str,
    scene: usize,
) -> Result<(Document, String, Vec<TuneNote>), String> {
    let mut document = Document::new(setlist, None);
    document.select_song(song);
    let pattern =
        tune_pattern_of(&document, scene).ok_or_else(|| errors::ERR_WIZARD_NO_TUNE.to_string())?;
    let before = document.setlist().pattern(&pattern).map(tune_of_pattern).unwrap_or_default();
    Ok((document, pattern, before))
}

/// The name of the tune's pattern in a scene of a document's song, where the scene plays one.
fn tune_pattern_of(document: &Document, scene: usize) -> Option<String> {
    let clip = document.song().scenes().get(scene)?.clip_slot(MSG_WIZARD_TUNE_TRACK)?;
    Some(clip.first_pattern_name()).filter(|name| !name.is_empty())
}

/// The wizard is on top again: where its notes were being edited, the draft is put away, and the notes, where a person
/// changed them, are kept as the node's own.
pub(super) fn returned_from_editing(app: &mut App, state: &SharedState) {
    let Some(editing) = state.borrow_mut().take_editing() else {
        return;
    };
    let Some(draft) = app.session.close_draft() else {
        return;
    };
    let read = draft.setlist().pattern(&editing.pattern).map(tune_of_pattern).unwrap_or_default();
    let what = node_name(editing.node);
    if read == editing.before {
        let said =
            named(messages::MSG_WIZARD_NOTES_UNCHANGED, &[(fill::WHAT, what.as_str().into())]);
        app.say(&said);
        return;
    }
    let chart = state.borrow_mut().chart(ChartPurpose::Chosen);
    let kept = kept_notes(&chart, editing.node, &read);
    let node = editing.node;
    let Ok(()) = state.borrow_mut().change_composition(|composition| {
        composition.set_by_hand(node, Some(kept));
        Ok::<_, Infallible>(())
    });
    let said = named(messages::MSG_WIZARD_NOTES_KEPT, &[(fill::WHAT, what.as_str().into())]);
    app.say(&said);
}

/// The notes a node keeps from its section's tune as read back, put back in the steps the tunes are written in: the
/// main idea its hook's line, the chorus and the verse their first eight bars, the pre-chorus its last four bars.
fn kept_notes(chart: &Chart, node: TuneNode, read: &[TuneNote]) -> Vec<TuneNote> {
    let unplaced: Vec<TuneNote> =
        read.iter().map(|note| TuneNote { step: note.step - chart.placed_by, ..*note }).collect();
    let (from, bars) = match node {
        TuneNode::MainIdea => {
            let line = chart.chorus.as_ref().map_or(0, |tune| tune.plan.hook_line());
            (line * LINE_TICKS, LINE_TICKS / TICKS_IN_A_BAR)
        }
        TuneNode::Chorus | TuneNode::Verse => (0, CHORUS_TUNE_BARS),
        TuneNode::PreChorus => {
            let end = unplaced.iter().map(|note| note.end()).max().unwrap_or(0);
            let section_bars = end.div_ceil(TICKS_IN_A_BAR);
            (section_bars.saturating_sub(PRE_CHORUS_BARS) * TICKS_IN_A_BAR, PRE_CHORUS_BARS)
        }
    };
    let until = from + bars * TICKS_IN_A_BAR;
    unplaced
        .iter()
        .filter(|note| note.start >= from && note.start < until)
        .map(|note| TuneNote { start: note.start - from, ..*note })
        .collect()
}

/// Makes a change of the Composition tab's choices that rewrites a node, where it rewrites one: at once where the
/// node's notes are the wizard's; where they were written by hand, after a question, YES giving them up.
pub(super) fn change_rewriting(
    app: &mut App,
    state: &SharedState,
    node: Option<TuneNode>,
    change: CompositionChange,
) {
    let by_hand = |node: &TuneNode| state.borrow().choices().composition().by_hand(*node).is_some();
    let Some(node) = node.filter(by_hand) else {
        let changed = state.borrow_mut().change_composition(|composition| change(composition));
        app.taken(changed);
        return;
    };
    let what = node_name(node);
    let question =
        named(messages::MSG_WIZARD_REWRITE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
    let answered = state.clone();
    let confirm = ConfirmDialog::new(&question, Vec::new(), DefaultAnswer::No, TitleKind::Confirm)
        .then(move |app: &mut App| rewrite(app, &answered, node, &change));
    app.show_dialog(Box::new(confirm));
}

/// A node's notes written by hand given up, and the change made.
fn rewrite(app: &mut App, state: &SharedState, node: TuneNode, change: &CompositionChange) {
    let changed = state
        .borrow_mut()
        .change_composition(|composition| given_up_and_changed(composition, node, change));
    app.taken(changed);
}

fn given_up_and_changed(
    composition: &mut Composition,
    node: TuneNode,
    change: &CompositionChange,
) -> Result<(), ValueError> {
    composition.set_by_hand(node, None);
    change(composition)
}
