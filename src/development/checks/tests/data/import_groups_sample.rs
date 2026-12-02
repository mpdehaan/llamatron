// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample of Rust for the tests of the check of import groups: each line the check must report ends with the comment
//! `flagged`, and every other line must pass.

use std::collections::HashMap;
use std::fmt;

use llamatron_names::words;
use syn::Item;

use crate::dsp::OCTAVE;

/// A module whose blocks run on with no blank line between them, and whose own crate's line comes too early.
mod run_together {
    use std::fmt;
    use syn::Item; // flagged
}

/// A module whose blocks stand out of order, and whose one block is split by a blank line.
mod out_of_order {
    use crate::dsp::OCTAVE;

    use std::fmt; // flagged

    use std::collections::HashMap; // flagged
}

/// A use line after other items starts a run of its own.
mod after_items {
    use crate::dsp::OCTAVE;

    const PLACE: usize = 0;

    use std::fmt;
}

/// A module naming one module on two lines; its line under an attribute stands alone, as does the line that others
/// may use.
mod one_module_twice {
    use std::collections::HashMap;
    use std::collections::HashSet; // flagged
    #[cfg(test)]
    use std::collections::BTreeMap;
    pub use std::collections::BTreeSet;
}
