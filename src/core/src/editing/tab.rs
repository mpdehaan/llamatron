// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of a page: its label and its bands, top to bottom.

use crate::editing::band::ColumnGroup;
use crate::editing::row::SettingRow;

/// A tab: its label and its bands.
pub struct Tab<O, C> {
    pub label: &'static str,
    pub bands: Vec<ColumnGroup<O, C>>,
}

impl<O, C> Tab<O, C> {
    /// Every row of the tab, band by band, each band's columns left to right.
    pub fn rows(&self) -> impl Iterator<Item = &SettingRow<O, C>> {
        self.bands.iter().flat_map(|band| band.columns.iter()).flat_map(|column| column.rows())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::allowed::AllowedValues;
    use crate::editing::column::Column;
    use crate::editing::control::ControlKind;
    use crate::editing::format::Format;
    use crate::editing::refusal::Refusal;
    use crate::editing::shown::Visibility;
    use crate::editing::value::ValueAccess;

    /// A made-up object with a count and a switch, and a column for each.
    struct CountAndSwitchPanel {
        count: Option<i64>,
        on: bool,
    }

    const COUNT_LABEL: &str = "Count";
    const PANEL_LABEL: &str = "Panel";
    const ON_LABEL: &str = "On";

    impl CountAndSwitchPanel {
        fn own_count(&self) -> Option<i64> {
            self.count
        }

        fn count(&self) -> i64 {
            self.count.unwrap_or_default()
        }

        fn set_count(&mut self, count: Option<i64>) -> Result<(), Refusal> {
            self.count = count;
            Ok(())
        }

        fn own_on(&self) -> Option<bool> {
            Some(self.on)
        }

        fn is_on(&self) -> bool {
            self.on
        }

        fn set_on(&mut self, on: Option<bool>) -> Result<(), Refusal> {
            self.on = on.unwrap_or_default();
            Ok(())
        }

        fn count_row() -> SettingRow<CountAndSwitchPanel, ()> {
            SettingRow {
                label: COUNT_LABEL,
                short_label: None,
                setting: None,
                line: None,
                number: None,
                value: ValueAccess::of(
                    CountAndSwitchPanel::own_count,
                    CountAndSwitchPanel::set_count,
                    CountAndSwitchPanel::count,
                ),
                allowed: AllowedValues::Text,
                control: ControlKind::Stepped,
                format: Format::plain(),
                measured: None,
                prompt: None,
                shown: Visibility::When(CountAndSwitchPanel::is_on),
                locked: None,
                left_out_text: None,
                names_taken: None,
                longest: None,
                unavailable: None,
                can_clear: true,
                above: None,
                default_by: None,
                resting: None,
            }
        }

        fn on_row() -> SettingRow<CountAndSwitchPanel, ()> {
            SettingRow {
                label: ON_LABEL,
                short_label: None,
                setting: None,
                line: None,
                number: None,
                value: ValueAccess::of(
                    CountAndSwitchPanel::own_on,
                    CountAndSwitchPanel::set_on,
                    CountAndSwitchPanel::is_on,
                ),
                allowed: AllowedValues::YesOrNo,
                control: ControlKind::Toggle,
                format: Format::plain(),
                measured: None,
                prompt: None,
                shown: Visibility::Always,
                locked: None,
                left_out_text: None,
                names_taken: None,
                longest: None,
                unavailable: None,
                can_clear: true,
                above: None,
                default_by: None,
                resting: None,
            }
        }
    }

    fn panel_tab() -> Tab<CountAndSwitchPanel, ()> {
        Tab {
            label: PANEL_LABEL,
            bands: vec![
                ColumnGroup { columns: vec![Column::of_rows(vec![CountAndSwitchPanel::on_row()])] },
                ColumnGroup {
                    columns: vec![Column::of_rows(vec![CountAndSwitchPanel::count_row()])],
                },
            ],
        }
    }

    #[test]
    fn a_tabs_rows_run_band_by_band() {
        let labels: Vec<&str> = panel_tab().rows().map(|row| row.label).collect();
        assert_eq!(labels, vec![ON_LABEL, COUNT_LABEL]);
    }

    #[test]
    fn a_row_shows_while_its_object_says_so() {
        let tab = panel_tab();
        let mut panel = CountAndSwitchPanel { count: None, on: false };
        let shown = |panel: &CountAndSwitchPanel| {
            tab.rows().filter(|row| row.shown.is_shown(panel, &())).count()
        };
        let the_switch_alone = 1;
        assert_eq!(shown(&panel), the_switch_alone);
        panel.on = true;
        let every_row = tab.rows().count();
        assert_eq!(shown(&panel), every_row);
    }
}
