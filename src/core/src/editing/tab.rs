// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of a page: its label and its bands, top to bottom.

use crate::editing::band::Band;
use crate::editing::row::Row;

/// A tab: its label and its bands.
pub struct Tab<O, C> {
    pub label: &'static str,
    pub bands: Vec<Band<O, C>>,
}

impl<O, C> Tab<O, C> {
    /// Every row of the tab, band by band, each band's columns left to right.
    pub fn rows(&self) -> impl Iterator<Item = &Row<O, C>> {
        self.bands.iter().flat_map(|band| band.columns.iter()).flat_map(|column| column.rows())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::allowed::Allowed;
    use crate::editing::column::Column;
    use crate::editing::control::Control;
    use crate::editing::format::Format;
    use crate::editing::refusal::Refusal;
    use crate::editing::shown::Shown;
    use crate::editing::value::Value;

    /// A made-up object with a count and a switch, and a column for each.
    struct Panel {
        count: Option<i64>,
        on: bool,
    }

    const COUNT_LABEL: &str = "Count";
    const PANEL_LABEL: &str = "Panel";
    const ON_LABEL: &str = "On";

    impl Panel {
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

        fn count_row() -> Row<Panel, ()> {
            Row {
                label: COUNT_LABEL,
                short_label: None,
                setting: None,
                line: None,
                number: None,
                value: Value::of(Panel::own_count, Panel::set_count, Panel::count),
                allowed: Allowed::Text,
                control: Control::Stepped,
                format: Format::plain(),
                measured: None,
                prompt: None,
                shown: Shown::when(Panel::is_on),
                locked: None,
                above: None,
            }
        }

        fn on_row() -> Row<Panel, ()> {
            Row {
                label: ON_LABEL,
                short_label: None,
                setting: None,
                line: None,
                number: None,
                value: Value::of(Panel::own_on, Panel::set_on, Panel::is_on),
                allowed: Allowed::YesOrNo,
                control: Control::Toggle,
                format: Format::plain(),
                measured: None,
                prompt: None,
                shown: Shown::Always,
                locked: None,
                above: None,
            }
        }
    }

    fn panel_tab() -> Tab<Panel, ()> {
        Tab {
            label: PANEL_LABEL,
            bands: vec![
                Band { columns: vec![Column::of_rows(vec![Panel::on_row()])] },
                Band { columns: vec![Column::of_rows(vec![Panel::count_row()])] },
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
        let mut panel = Panel { count: None, on: false };
        let shown = |panel: &Panel| tab.rows().filter(|row| row.shown.is_shown(panel)).count();
        let the_switch_alone = 1;
        assert_eq!(shown(&panel), the_switch_alone);
        panel.on = true;
        let every_row = tab.rows().count();
        assert_eq!(shown(&panel), every_row);
    }
}
