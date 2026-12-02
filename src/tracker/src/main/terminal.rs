// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker in a real terminal: the screen drawn in the alternate screen with raw keys, each key pressed into the
//! tracker by the name the pages bind, until the tracker quits; the start screen drawn until ENTER. A panic puts the
//! terminal back before its message prints, so that a crash never leaves the shell garbled.

use std::io::{self, Write};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{
    Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor,
};
use crossterm::terminal::{
    self, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate, EnterAlternateScreen,
    LeaveAlternateScreen,
};
use crossterm::{cursor, queue};
use llamatron_names::{characters, file_format, fill, keys, name_templates, style_names};
use llamatron_strings::{errors, named};

use crate::dialogs::MessageDialog;
use crate::keybindings::StartScreen;
use crate::keys::shown::keys_of;
use crate::main::launch::{Launch, Running, Tick};
use crate::main::startup::{start, ARRANGE_PAGE};
use crate::main::tracker::Tracker;
use crate::screen::style::{hex_channel, Style, HEX_PLACES};
use crate::screen::text::Text;
use crate::widgets::panels::title_card::{start_lines, title_lines};

/// How long the loop waits for a key before planning real-time playback ahead and drawing again.
const TICK: std::time::Duration = std::time::Duration::from_millis(30);
/// How often the title is drawn while it shows, so that its letters move smoothly.
const TITLE_FRAME: std::time::Duration = std::time::Duration::from_millis(33);
/// How often the screen is drawn again while something plays, for its lights.
const LIGHTS: std::time::Duration = std::time::Duration::from_millis(100);

/// The start screen: the title with "Press ENTER to Start" under it, drawn until ENTER once the prompt has come in;
/// true to go on into the tracker, false where Ctrl+C quit, which it does at once as everywhere.
pub(crate) fn show_start_screen() -> Result<bool, String> {
    let mut out = io::stdout();
    let began = std::time::Instant::now();
    let mut drawn: Option<std::time::Instant> = None;
    let start_keys = keys_of(&StartScreen::START.keys);
    loop {
        let elapsed = began.elapsed().as_secs_f64();
        if drawn.is_none_or(|at| at.elapsed() >= TITLE_FRAME) {
            let (width, height) = terminal::size().map_err(|error| error.to_string())?;
            let lines = start_lines(width as usize, height as usize, elapsed);
            draw_lines(&mut out, lines, height as usize).map_err(|error| error.to_string())?;
            drawn = Some(std::time::Instant::now());
        }
        if !event::poll(TICK).map_err(|error| error.to_string())? {
            continue;
        }
        let Event::Key(pressed) = event::read().map_err(|error| error.to_string())? else {
            continue;
        };
        if pressed.kind != KeyEventKind::Press {
            continue;
        }
        // The start screen takes no text: every key is a key's name.
        let takes_text = false;
        let Some(name) = key_name(&pressed, takes_text) else {
            continue;
        };
        if name == keys::CTRL_C {
            return Ok(false);
        }
        // ENTER starts at any moment, before its prompt has come in too.
        if start_keys.contains(&name.as_str()) {
            return Ok(true);
        }
    }
}

/// Draw the screen, then press each key into the tracker, until it quits, Ctrl+C is pressed, which quits at once, or the
/// launch says to. While the launch shows its title, the title is drawn in place of the pages and no key but Ctrl+C acts.
pub(crate) fn run_keys(
    tracker: &mut Tracker,
    running: &mut Running,
    launch: &Launch,
) -> Result<(), String> {
    let mut out = io::stdout();
    let mut changed = true;
    let mut drawn = std::time::Instant::now();
    loop {
        let playing = tracker.app.transport.is_playing() || tracker.app.preview.is_playing();
        let on_arrange = tracker.top().name() == ARRANGE_PAGE;
        let showing_title = match running.tick(playing, on_arrange) {
            Tick::Quit => return Ok(()),
            Tick::Start => {
                start(tracker, launch);
                changed = true;
                None
            }
            Tick::Title { elapsed, seconds } => Some((elapsed, seconds)),
            Tick::Tracker => None,
        };
        let (width, height) = terminal::size().map_err(|error| error.to_string())?;
        if let Some((elapsed, seconds)) = showing_title {
            if drawn.elapsed() >= TITLE_FRAME {
                let lines = title_lines(width as usize, height as usize, elapsed, Some(seconds));
                draw_lines(&mut out, lines, height as usize).map_err(|error| error.to_string())?;
                drawn = std::time::Instant::now();
            }
            changed = true;
        } else {
            // The screen is drawn after each key, and while something plays every LIGHTS so that its lights move, less
            // often than the ticks, which keep the player ahead; a page that animates, such as Arrange under a visualizer,
            // as often as it asks.
            let lights_due = playing && drawn.elapsed() >= LIGHTS;
            let frame_due = tracker
                .top_page()
                .and_then(|page| page.animated())
                .and_then(|page| page.frame_interval())
                .is_some_and(|interval| drawn.elapsed() >= interval);
            if changed || lights_due || frame_due {
                tracker.resize(width as usize, height as usize);
                draw(&mut out, tracker).map_err(|error| error.to_string())?;
                changed = false;
                drawn = std::time::Instant::now();
            }
        }
        // While waiting for a key, real-time playback is planned ahead a tick at a time.
        // An edit made while something plays is heard once it settles; one that cannot be heard says why.
        // A sender that ended by itself is a bug, told once in a dialog; playing again starts it afresh.
        if tracker.app.transport.take_ended() {
            let lines = vec![errors::ERR_PLAYBACK_ENDED.to_string()];
            let told = MessageDialog::new(errors::ERR_PLAYBACK_ENDED_TITLE, lines);
            tracker.app.show_dialog(Box::new(told));
            changed = true;
        }
        let song_said = tracker.app.transport.tick(&tracker.app.document);
        let preview_said = tracker.app.preview.tick(&tracker.app.document);
        if let Some(said) = song_said.or(preview_said) {
            tracker.app.say(&said);
            changed = true;
        }
        if !event::poll(TICK).map_err(|error| error.to_string())? {
            continue;
        }
        changed = true;
        let Event::Key(pressed) = event::read().map_err(|error| error.to_string())? else {
            continue;
        };
        if pressed.kind != KeyEventKind::Press {
            continue;
        }
        let Some(name) = key_name(&pressed, tracker.top().takes_text()) else {
            continue;
        };
        if name == "ctrl+c" {
            return Ok(());
        }
        if showing_title.is_none() {
            tracker.press(&name);
        }
        if tracker.app.quitting {
            return Ok(());
        }
    }
}

/// Raw keys, the alternate screen and no cursor, with a panic hook that puts the terminal back first.
pub(crate) fn start_terminal() -> Result<(), String> {
    let earlier = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        end_terminal();
        earlier(info);
    }));
    terminal::enable_raw_mode().map_err(|error| error.to_string())?;
    let mut out = io::stdout();
    queue!(out, EnterAlternateScreen, cursor::Hide).map_err(|error| error.to_string())?;
    out.flush().map_err(|error| error.to_string())
}

/// Put the terminal back as the shell had it.
pub(crate) fn end_terminal() {
    let mut out = io::stdout();
    // The terminal is put back as well as it can be on the way out: a failure here has nowhere left to be reported.
    let _ = queue!(
        out,
        SetAttribute(Attribute::Reset),
        cursor::Show,
        LeaveAlternateScreen
    );
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
}

/// Draw the tracker's screen at a size, each piece in its style, in one update so that nothing flickers.
fn draw(out: &mut impl Write, tracker: &Tracker) -> io::Result<()> {
    draw_lines(out, tracker.screen(), tracker.app.screen.height)
}

/// Draw lines as the screen, each piece in its style, in one update so that nothing flickers.
fn draw_lines(out: &mut impl Write, lines: Vec<Text>, height: usize) -> io::Result<()> {
    queue!(out, BeginSynchronizedUpdate)?;
    for (row, line) in lines.into_iter().take(height).enumerate() {
        queue!(out, cursor::MoveTo(0, row as u16))?;
        for segment in line.segments() {
            write_styled(out, &segment.style)?;
            queue!(out, Print(segment.text))?;
        }
        queue!(
            out,
            SetAttribute(Attribute::Reset),
            Clear(ClearType::UntilNewLine)
        )?;
    }
    queue!(out, Clear(ClearType::FromCursorDown), EndSynchronizedUpdate)?;
    out.flush()
}

/// Set the terminal to draw a piece in a style: its attributes, then its color and its background.
fn write_styled(out: &mut impl Write, style: &Style) -> io::Result<()> {
    queue!(out, SetAttribute(Attribute::Reset))?;
    let attributes = [
        (style_names::BOLD, Attribute::Bold),
        (file_format::ChordSymbol::DIMINISHED, Attribute::Dim),
        (style_names::ITALIC, Attribute::Italic),
        (style_names::UNDERLINE, Attribute::Underlined),
        (style_names::REVERSE, Attribute::Reverse),
        (file_format::VactrolLight::STRIKE, Attribute::CrossedOut),
    ];
    for (name, attribute) in attributes {
        if style.is_on(name) {
            queue!(out, SetAttribute(attribute))?;
        }
    }
    if let Some(color) = style.color.as_deref().and_then(color_of) {
        queue!(out, SetForegroundColor(color))?;
    }
    if let Some(color) = style.bgcolor.as_deref().and_then(color_of) {
        queue!(out, SetBackgroundColor(color))?;
    }
    Ok(())
}

/// A color as the pages name one: a name, #rrggbb or rgb(r,g,b), and default for the terminal's own.
fn color_of(name: &str) -> Option<Color> {
    if let Some(hex) = name.strip_prefix(characters::HEX_COLOR_MARK) {
        let part = |at: usize| hex_channel(hex, at);
        let [red, green, blue] = HEX_PLACES;
        return Some(Color::Rgb {
            r: part(red)?,
            g: part(green)?,
            b: part(blue)?,
        });
    }
    if let Some(parts) = name
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(characters::CLOSING_PARENTHESIS))
    {
        let numbers: Vec<u8> = parts
            .split(characters::LIST_SEPARATOR)
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if let [r, g, b] = numbers[..] {
            return Some(Color::Rgb { r, g, b });
        }
        return None;
    }
    // A numbered color of the terminal's own palette, as Rich writes a dialog's colors.
    if let Some(number) = name
        .strip_prefix("color(")
        .and_then(|rest| rest.strip_suffix(characters::CLOSING_PARENTHESIS))
    {
        return number.trim().parse().ok().map(Color::AnsiValue);
    }
    let named = match name {
        style_names::DEFAULT => Color::Reset,
        style_names::BLACK => Color::Black,
        style_names::RED => Color::DarkRed,
        style_names::GREEN => Color::DarkGreen,
        style_names::YELLOW => Color::DarkYellow,
        style_names::BLUE => Color::DarkBlue,
        style_names::MAGENTA => Color::DarkMagenta,
        style_names::CYAN => Color::DarkCyan,
        style_names::WHITE => Color::Grey,
        style_names::BRIGHT_BLACK | style_names::GREY50 => Color::DarkGrey,
        style_names::BRIGHT_RED => Color::Red,
        style_names::BRIGHT_GREEN => Color::Green,
        style_names::BRIGHT_YELLOW => Color::Yellow,
        style_names::BRIGHT_BLUE => Color::Blue,
        style_names::BRIGHT_MAGENTA => Color::Magenta,
        style_names::BRIGHT_CYAN => Color::Cyan,
        style_names::BRIGHT_WHITE => Color::White,
        _ => return None,
    };
    Some(named)
}

/// The name the pages bind a key by, as Textual names it: a letter as it is typed where the page takes text and in lower
/// case otherwise, since no key binds Shift, ctrl+ before a letter held with Control, and the other keys by their names.
fn key_name(pressed: &KeyEvent, takes_text: bool) -> Option<String> {
    let shift = pressed.modifiers.contains(KeyModifiers::SHIFT);
    let name = match pressed.code {
        KeyCode::Char(character) if pressed.modifiers.contains(KeyModifiers::CONTROL) => named(
            name_templates::CONTROL_KEY,
            &[(
                fill::KEY,
                (character.to_ascii_lowercase()).to_string().into(),
            )],
        ),
        KeyCode::Char(characters::SPACE) => keys::SPACE.to_string(),
        KeyCode::Char(character) if takes_text => character.to_string(),
        KeyCode::Char(character) => character.to_lowercase().to_string(),
        KeyCode::Enter => keys::ENTER.to_string(),
        KeyCode::Esc => keys::ESCAPE.to_string(),
        KeyCode::Backspace | KeyCode::Delete => keys::BACKSPACE.to_string(),
        KeyCode::Tab => keys::TAB.to_string(),
        KeyCode::BackTab => "shift+tab".to_string(),
        KeyCode::Up if shift => "shift+up".to_string(),
        KeyCode::Down if shift => "shift+down".to_string(),
        KeyCode::Left if shift => "shift+left".to_string(),
        KeyCode::Right if shift => "shift+right".to_string(),
        KeyCode::Up => keys::UP.to_string(),
        KeyCode::Down => keys::DOWN.to_string(),
        KeyCode::Left => keys::LEFT.to_string(),
        KeyCode::Right => keys::RIGHT.to_string(),
        KeyCode::Home => keys::HOME.to_string(),
        KeyCode::End => keys::END.to_string(),
        KeyCode::PageUp => keys::PAGEUP.to_string(),
        KeyCode::PageDown => keys::PAGEDOWN.to_string(),
        KeyCode::F(number) => format!("f{number}"),
        _ => return None,
    };
    Some(name)
}
