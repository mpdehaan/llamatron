// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the declared settings check's test: each line the check must report carries the mark `flagged`.

pub static LEVEL: SettingDeclaration<WholeKind> =
    SettingDeclaration::new(LEVEL_WORD, LEVEL_LABEL, WholeKind::between(0, 10)).defaulting_to(5);
pub static DEPTH: Setting<WholeKind> = Setting::new(DEPTH_WORD, DEPTH_LABEL, WholeKind::between(0, 10));
pub static FORGOTTEN: SettingDeclaration<FlagKind> = // flagged
    SettingDeclaration::new(FORGOTTEN_WORD, FORGOTTEN_LABEL, FlagKind);
pub static FADE_IN: RampSettings<WholeKind> = RampSettings::of(FADE_IN_WORDS, PERCENT);
pub static SWELL: ShapeSettings = ShapeSettings::of(SWELL_WORDS, PERCENT);
pub static TRIGGER_IN_AMP: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(TRIGGER_WORD, TRIGGER_LABEL, FlagKind);
pub static STYLE: SettingDeclaration<WordListKind> = // flagged
    SettingDeclaration::optional(STYLE_WORD, STYLE_LABEL, WordListKind::named(STYLES))
        .defaulting_to(SHORT_CHORDS);
pub static PARTS: [&SettingDeclaration<WholeKind>; 2] = [&LEVEL, &DEPTH];

/// The ramps, by their place.
const RAMPS: [&RampSettings<WholeKind>; 1] = [&FADE_IN];

impl GatePosition for InAmp {
    const TRIGGER: &'static SettingDeclaration<FlagKind> = &TRIGGER_IN_AMP;
}

impl HasLayout for Panel {
    fn layout() -> ObjectLayout<Panel> {
        let mut entries = vec![ObjectSetting::of(&LEVEL), ObjectSetting::of(&DEPTH), ObjectSetting::of(&STYLE)];
        entries.extend(ramp_entries(RAMPS[0]));
        entries.extend(SWELL.ids().into_iter().map(shape_entry));
        entries.push(ObjectSetting::of(P::TRIGGER));
        ObjectLayout::column(PANEL_LABEL, entries)
    }
}

#[cfg(test)]
mod tests {
    static MADE_UP: SettingDeclaration<FlagKind> = SettingDeclaration::new(MADE_UP_WORD, MADE_UP_LABEL, FlagKind);
}
