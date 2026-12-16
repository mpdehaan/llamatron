// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program's command line asks for: the set the window opens, a new set where it names none; for the speed
//! harness, the stress table over a new set; or, with `--to`, the set exported without opening the window, as the text
//! UI's command line took it: `--to KIND` (the first kind where none is named), `--out FOLDER` and `--replace`.

use std::path::PathBuf;

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::set_export::SetExport;
use llamatron_strings::messages::MSG_LIST_JOIN;
use llamatron_strings::named;
use llamatron_strings::text::cli::{
    ERR_CLI_NEEDS_A_SET, ERR_CLI_ONLY_WITH_TO, ERR_CLI_UNKNOWN_KIND, ERR_CLI_UNKNOWN_OPTION,
};
use llamatron_strings::text::fill;

use crate::window::constants::{
    OPTION_START, OUT_OPTION, REPLACE_OPTION, STRESS_TABLE_OPTION, TO_OPTION,
};

/// What the command line asks for: the window on the set named, else on a new set; the stress table; or an export of
/// the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStartRequest {
    Set(Option<PathBuf>),
    StressTable,
    Export(SetExport),
}

/// The command line's words as read: the set named, the stress table asked for, the export's kind, folder and whether
/// it writes over an earlier one, and the export's options given, in their order.
#[derive(Default)]
struct UiCommandLine {
    set: Option<PathBuf>,
    is_stress_table: bool,
    kind: Option<ExportKind>,
    folder: Option<PathBuf>,
    replace: bool,
    export_options: Vec<&'static str>,
}

impl UiStartRequest {
    /// What the command line's words, past the program's name, ask for: a word that is no option names the set;
    /// refused for an option the program does not know, a kind of export it does not know, an export's option without
    /// `--to`, and `--to` with no set.
    pub fn read(arguments: &[String]) -> Result<UiStartRequest, String> {
        let mut line = UiCommandLine::default();
        let mut words = arguments.iter().peekable();
        while let Some(word) = words.next() {
            let mut value = || words.next_if(|next| !next.starts_with(OPTION_START));
            match word.as_str() {
                set if !set.starts_with(OPTION_START) => line.set = Some(set.into()),
                STRESS_TABLE_OPTION => line.is_stress_table = true,
                TO_OPTION => line.kind = Some(kind_named(value().map(String::as_str))?),
                OUT_OPTION => {
                    line.folder = value().map(PathBuf::from);
                    line.export_options.push(OUT_OPTION);
                }
                REPLACE_OPTION => {
                    line.replace = true;
                    line.export_options.push(REPLACE_OPTION);
                }
                option => {
                    return Err(named(ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.into())]))
                }
            }
        }
        line.request()
    }
}

impl UiCommandLine {
    /// What the words read ask for, refused where an export's options stand without `--to` or `--to` has no set.
    fn request(self) -> Result<UiStartRequest, String> {
        let Some(kind) = self.kind else {
            if !self.export_options.is_empty() {
                let options = self.export_options.join(MSG_LIST_JOIN);
                return Err(named(
                    ERR_CLI_ONLY_WITH_TO,
                    &[(fill::OPTIONS, options.as_str().into())],
                ));
            }
            if self.is_stress_table {
                return Ok(UiStartRequest::StressTable);
            }
            return Ok(UiStartRequest::Set(self.set));
        };
        let set = self.set.ok_or_else(|| ERR_CLI_NEEDS_A_SET.to_string())?;
        let export = SetExport { set, kind, folder: self.folder, replace: self.replace };
        Ok(UiStartRequest::Export(export))
    }
}

/// The kind of export a word names, the first kind where none is named; refused for a word naming none, listing the
/// kinds.
fn kind_named(word: Option<&str>) -> Result<ExportKind, String> {
    let Some(word) = word else { return Ok(ExportKind::ALL[0]) };
    ExportKind::of_key(word).ok_or_else(|| {
        let kinds = ExportKind::ALL.map(ExportKind::key).join(MSG_LIST_JOIN);
        named(
            ERR_CLI_UNKNOWN_KIND,
            &[(fill::KIND, word.into()), (fill::KINDS, kinds.as_str().into())],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::constants::COMMAND_LINE_FOLDER as FOLDER;

    /// The set file the tests name.
    const SET: &str = "song.yml";

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// The command line names a set, or nothing for a new one, or asks for the stress table; any other option is
    /// refused by its name.
    #[test]
    fn the_command_line_opens_a_set_a_new_set_or_the_stress_table_and_refuses_any_other_option() {
        assert_eq!(UiStartRequest::read(&[]), Ok(UiStartRequest::Set(None)));
        let set = UiStartRequest::read(&words(&[SET]));
        assert_eq!(set, Ok(UiStartRequest::Set(Some(SET.into()))));
        let stress = UiStartRequest::read(&words(&[STRESS_TABLE_OPTION]));
        assert_eq!(stress, Ok(UiStartRequest::StressTable));
        let refused = UiStartRequest::read(&words(&["--capture"])).unwrap_err();
        assert!(refused.contains("--capture"), "{refused}");
    }

    /// `--to` names the kind of export, by the key the command line's words and the Export dialog share, the set
    /// before or after it; `--out` names the folder and `--replace` writes over an earlier export.
    #[test]
    fn to_out_and_replace_ask_for_an_export_of_the_set() {
        let kind = ExportKind::GeneralMidi;
        let asked = UiStartRequest::read(&words(&[
            SET,
            TO_OPTION,
            kind.key(),
            OUT_OPTION,
            FOLDER,
            REPLACE_OPTION,
        ]));
        let export =
            SetExport { set: SET.into(), kind, folder: Some(FOLDER.into()), replace: true };
        assert_eq!(asked, Ok(UiStartRequest::Export(export)));
        let after = UiStartRequest::read(&words(&[TO_OPTION, kind.key(), SET]));
        let export = SetExport { set: SET.into(), kind, folder: None, replace: false };
        assert_eq!(after, Ok(UiStartRequest::Export(export)));
    }

    /// `--to` naming no kind exports the first; naming one the program does not know is refused, listing the kinds.
    #[test]
    fn to_with_no_kind_exports_the_first_and_an_unknown_kind_is_refused() {
        let first = UiStartRequest::read(&words(&[SET, TO_OPTION]));
        let export =
            SetExport { set: SET.into(), kind: ExportKind::ALL[0], folder: None, replace: false };
        assert_eq!(first, Ok(UiStartRequest::Export(export)));
        let unknown = "mp3";
        let refused = UiStartRequest::read(&words(&[SET, TO_OPTION, unknown])).unwrap_err();
        assert!(refused.contains(unknown) && refused.contains(ExportKind::Wav.key()), "{refused}");
    }

    /// `--out` or `--replace` without `--to` is refused, and `--to` with no set.
    #[test]
    fn an_exports_options_need_to_and_to_needs_a_set() {
        for option in [OUT_OPTION, REPLACE_OPTION] {
            let refused = UiStartRequest::read(&words(&[SET, option])).unwrap_err();
            assert!(refused.contains(TO_OPTION), "{refused}");
        }
        let refused = UiStartRequest::read(&words(&[TO_OPTION, ExportKind::Wav.key()]));
        assert_eq!(refused, Err(ERR_CLI_NEEDS_A_SET.to_string()));
    }
}
