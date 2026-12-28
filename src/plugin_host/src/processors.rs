// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of processor a plugin's bundle is built for, read from the header of its program without loading it, and
//! which of llamatron's plugin programs runs it. The header is macOS's: a mark, then either the number of the one type
//! of processor the program is built for, or a count and an entry for each type, which starts with its number.

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// A type of processor a Mac's programs are built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessorType {
    AppleSilicon,
    Intel,
}

/// The type of processor this program is built for.
#[cfg(target_arch = "x86_64")]
const OWN_PROCESSOR: ProcessorType = ProcessorType::Intel;
#[cfg(not(target_arch = "x86_64"))]
const OWN_PROCESSOR: ProcessorType = ProcessorType::AppleSilicon;

/// The program that runs one plugin, built for the processor of llamatron's own program.
pub const PLUGIN_PROGRAM: &str = "llamatron-plugin-host";

/// The program that runs the plugins built for each type of processor, in the order they are preferred for a plugin
/// built for several.
const PROGRAMS: [(ProcessorType, &str); 2] =
    [(OWN_PROCESSOR, PLUGIN_PROGRAM), (ProcessorType::Intel, "llamatron-plugin-host-intel")];

/// The first bytes of a program built for one type of processor, and of one built for several, whose entries are in
/// the 32-bit or the 64-bit form.
const ONE_PROCESSOR: [u8; 4] = [0xcf, 0xfa, 0xed, 0xfe];
const SEVERAL_PROCESSORS: [u8; 4] = [0xca, 0xfe, 0xba, 0xbe];
const SEVERAL_PROCESSORS_64: [u8; 4] = [0xca, 0xfe, 0xba, 0xbf];
/// How many bytes one processor's entry has in each form.
const ENTRY_BYTES: usize = 20;
const ENTRY_BYTES_64: usize = 32;
/// How many bytes a number of the header has.
const NUMBER_BYTES: usize = 4;
/// How many bytes of a program are read: room for the entries of every type of processor there has been.
const HEADER_BYTES: u64 = 1024;
/// The header's number of each type of processor.
const APPLE_SILICON_NUMBER: u32 = 0x0100_000c;
const INTEL_NUMBER: u32 = 0x0100_0007;

/// The name of the program that runs a plugin's bundle: that of the first type of processor in the table that the
/// bundle is built for, or llamatron's own type's where the bundle does not say.
pub fn program_for(bundle: &Path) -> &'static str {
    program_running(&bundle_processors(bundle))
}

/// The name of the program that runs a plugin built for some types of processor.
fn program_running(processors: &[ProcessorType]) -> &'static str {
    let runs = PROGRAMS.iter().find(|(processor, _)| processors.contains(processor));
    runs.map_or(PLUGIN_PROGRAM, |(_, program)| *program)
}

/// The types of processor a bundle's program is built for; none where it cannot be read.
fn bundle_processors(bundle: &Path) -> Vec<ProcessorType> {
    let mut header = Vec::new();
    let read = bundle_program(bundle)
        .and_then(|program| File::open(program).ok())
        .and_then(|file| file.take(HEADER_BYTES).read_to_end(&mut header).ok());
    read.map_or_else(Vec::new, |_| header_processors(&header))
}

/// The program inside a bundle, as the bundle names it; none where it names none, and none on a system that hosts no
/// plugins.
#[cfg(target_os = "macos")]
fn bundle_program(bundle: &Path) -> Option<PathBuf> {
    use core_foundation::bundle::CFBundle;
    use core_foundation::url::CFURL;

    use crate::constants::BUNDLE_IS_FOLDER;

    let url = CFURL::from_path(bundle, BUNDLE_IS_FOLDER)?;
    CFBundle::new(url)?.executable_url()?.to_path()
}

#[cfg(not(target_os = "macos"))]
fn bundle_program(_bundle: &Path) -> Option<PathBuf> {
    None
}

/// The types of processor the start of a program names; none where it is not the start of a program.
fn header_processors(header: &[u8]) -> Vec<ProcessorType> {
    let Some((mark, rest)) = header.split_first_chunk::<NUMBER_BYTES>() else {
        return Vec::new();
    };
    let entry_bytes = match *mark {
        ONE_PROCESSOR => {
            let number = first_number(rest).map(u32::from_le_bytes);
            return number.and_then(processor_of).into_iter().collect();
        }
        SEVERAL_PROCESSORS => ENTRY_BYTES,
        SEVERAL_PROCESSORS_64 => ENTRY_BYTES_64,
        _ => return Vec::new(),
    };
    let Some((count, entries)) = rest.split_first_chunk::<NUMBER_BYTES>() else {
        return Vec::new();
    };
    let count = u32::from_be_bytes(*count) as usize;
    let entries = entries.chunks_exact(entry_bytes).take(count);
    entries.filter_map(first_number).map(u32::from_be_bytes).filter_map(processor_of).collect()
}

/// The bytes of the number some bytes start with.
fn first_number(bytes: &[u8]) -> Option<[u8; NUMBER_BYTES]> {
    bytes.first_chunk().copied()
}

/// The type of processor a header's number names; none for a type llamatron runs no plugin of.
fn processor_of(number: u32) -> Option<ProcessorType> {
    match number {
        APPLE_SILICON_NUMBER => Some(ProcessorType::AppleSilicon),
        INTEL_NUMBER => Some(ProcessorType::Intel),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number of a type of processor that no Mac llamatron runs on has.
    const POWERPC_NUMBER: u32 = 18;

    /// The start of a program built for one type of processor.
    fn thin(number: u32) -> Vec<u8> {
        [ONE_PROCESSOR, number.to_le_bytes()].concat()
    }

    /// The start of a program built for several types, its entries as long as its form has them.
    fn fat(mark: [u8; NUMBER_BYTES], numbers: &[u32], entry_bytes: usize) -> Vec<u8> {
        let mut header = [mark, (numbers.len() as u32).to_be_bytes()].concat();
        for number in numbers {
            let mut entry = number.to_be_bytes().to_vec();
            entry.resize(entry_bytes, 0);
            header.extend(entry);
        }
        header
    }

    #[test]
    fn a_programs_header_says_which_processors_it_is_built_for() {
        use ProcessorType::{AppleSilicon, Intel};
        let both = [INTEL_NUMBER, APPLE_SILICON_NUMBER];
        let older = [POWERPC_NUMBER, INTEL_NUMBER];
        let cases = [
            ("Apple Silicon alone", thin(APPLE_SILICON_NUMBER), vec![AppleSilicon]),
            ("Intel alone", thin(INTEL_NUMBER), vec![Intel]),
            (
                "Intel and Apple Silicon",
                fat(SEVERAL_PROCESSORS, &both, ENTRY_BYTES),
                vec![Intel, AppleSilicon],
            ),
            (
                "both, in the 64-bit form",
                fat(SEVERAL_PROCESSORS_64, &both, ENTRY_BYTES_64),
                vec![Intel, AppleSilicon],
            ),
            ("Intel and an older", fat(SEVERAL_PROCESSORS, &older, ENTRY_BYTES), vec![Intel]),
            ("an older alone", thin(POWERPC_NUMBER), vec![]),
            ("cut short", ONE_PROCESSOR.to_vec(), vec![]),
            ("no program", b"text of a script".to_vec(), vec![]),
            ("an empty file", vec![], vec![]),
        ];
        for (name, header, expected) in cases {
            assert_eq!(header_processors(&header), expected, "{name}");
        }
    }

    /// On a computer with Apple Silicon a plugin built for it, alone or beside Intel, runs in llamatron's own program,
    /// one built for Intel alone in the program for Intel, and one that does not say in llamatron's own.
    #[cfg(target_arch = "aarch64")]
    #[test]
    fn a_plugin_runs_in_the_program_built_for_its_processor() {
        use ProcessorType::{AppleSilicon, Intel};
        let cases: &[(&[ProcessorType], &str)] = &[
            (&[AppleSilicon], "llamatron-plugin-host"),
            (&[Intel, AppleSilicon], "llamatron-plugin-host"),
            (&[Intel], "llamatron-plugin-host-intel"),
            (&[], "llamatron-plugin-host"),
        ];
        for (processors, program) in cases {
            assert_eq!(program_running(processors), *program, "{processors:?}");
        }
    }
}
