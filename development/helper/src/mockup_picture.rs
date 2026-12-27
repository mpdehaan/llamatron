// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a mockup, an SVG file, as a picture beside it, two pixels to a point, in the fonts of the window's page: the
//! mockup is put on a page of its own, which Playwright's WebKit takes a picture of with no window.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

use resvg::usvg::{Options, Resolvers, Tree};

use crate::constants::mockup_picture::{
    BROWSERS, BROWSERS_VARIABLE, FONTS, FONT_END, FONT_PATH, FONT_START, PAGE, PAGE_RULES,
    PAGE_START, PICTURE, PLAYWRIGHT, STYLES, TAKE_PICTURE, VIEWPORT,
};
use crate::program_output::output_of;
use crate::MISUSED;

/// Draws the mockup named as a picture, and prints the picture's path.
pub(crate) fn draw_mockup_picture(arguments: &[String]) -> ExitCode {
    let [mockup] = arguments else {
        return ExitCode::from(MISUSED);
    };
    match draw_picture(Path::new(mockup)) {
        Ok(picture) => {
            println!("{}", picture.display());
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{mockup}: {problem}");
            ExitCode::FAILURE
        }
    }
}

/// Draws a mockup as a picture beside it; the picture's path.
fn draw_picture(mockup: &Path) -> Result<PathBuf, String> {
    let drawing = fs::read_to_string(mockup).map_err(|problem| problem.to_string())?;
    let size = Tree::from_str(&drawing, &Options::default(), &Resolvers::default())
        .map_err(|problem| problem.to_string())?
        .size()
        .to_int_size();
    let top = env::current_dir().map_err(|problem| problem.to_string())?;
    let page = top.join(PAGE);
    write_page(&drawing, &top, &page).map_err(|problem| problem.to_string())?;
    let picture = mockup.with_extension(PICTURE);
    let mut playwright = Command::new(PLAYWRIGHT);
    playwright
        .env(BROWSERS_VARIABLE, BROWSERS)
        .args(TAKE_PICTURE)
        .arg(VIEWPORT)
        .arg(format!("{},{}", size.width(), size.height()))
        .arg(format!("file://{}", page.display()))
        .arg(&picture);
    output_of(&mut playwright)?;
    Ok(picture)
}

/// Writes the page that shows a mockup in the fonts of the window's page.
fn write_page(drawing: &str, top: &Path, page: &Path) -> std::io::Result<()> {
    let fonts = fonts(&fs::read_to_string(STYLES)?, &top.join(FONTS));
    if let Some(folder) = page.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(page, [PAGE_START, &fonts, PAGE_RULES, drawing].concat())
}

/// The window page's own declarations of its fonts, each with the path of its file in the folder of the fonts.
fn fonts(styles: &str, folder: &Path) -> String {
    let own_path = format!("url('file://{}/", folder.display());
    let declared = styles.split(FONT_START).skip(1);
    let declared = declared.filter_map(|font| font.split_once(FONT_END));
    declared
        .map(|(font, _)| {
            let font = font.replace(FONT_PATH, &own_path);
            format!("{FONT_START}{font}{FONT_END}")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fonts_a_mockup_is_drawn_in_are_the_ones_the_windows_page_declares() {
        let styles = "/* The fonts. */
@font-face { font-family: 'labels'; src: url('/labels/labels-700.woff2'); }
:root { --case: #000000; }
@font-face { font-family: 'numbers'; src: url('/numbers/numbers-700.woff2'); }";
        let declared = "@font-face { font-family: 'labels'; src: url('file:///fonts/labels/labels-700.woff2'); }\
@font-face { font-family: 'numbers'; src: url('file:///fonts/numbers/numbers-700.woff2'); }";
        assert_eq!(fonts(styles, Path::new("/fonts")), declared);
    }
}
