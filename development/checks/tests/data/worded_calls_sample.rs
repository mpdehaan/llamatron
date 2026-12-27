// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample of Rust for the test of the check's reading of calls: each line the check must report ends with the comment
//! `flagged`, one that it must report in a test file too with `flagged everywhere`. The test copies it outside the
//! tests' folders and to test files.

fn sample(template: &Element, path: &str) -> Result<(), String> {
    let found = template.find("LiveSet"); // flagged
    let refused = refusal("the template has no scenes"); // flagged
    let reference = show(&"the song is empty"); // flagged
    let typed = template.find("live_set"); // flagged everywhere
    let word = template.find("scenes"); // flagged everywhere
    let named = template.find(live_xml::LIVE_SET);
    let shown = refusal(errors::ERR_LIVE_TEMPLATE_LACKS);
    let lowered = template.find_mut(path);
    let value = template.get("").unwrap_or_default();
    let held = template.expect("the template is read");
    Ok(())
}
