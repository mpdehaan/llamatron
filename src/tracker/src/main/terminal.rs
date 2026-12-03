// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the tracker in a terminal and sends it key presses. A panic restores the terminal before
//! its message is printed.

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
use crate::main::launch::{Launch, LaunchProgress, Tick};
use crate::main::startup::{start, ARRANGE_PAGE};
use crate::main::tracker::Tracker;
use crate::screen::style::{hex_channel, Style, HEX_PLACES};
use crate::screen::text::Text;
use crate::widgets::panels::title_card::{start_lines, title_lines};

const TICK: std::time::Duration = std::time::Duration::from_millis(30);
const TITLE_FRAME: std::time::Duration = std::time::Duration::from_millis(33);
/// The longest time between the presses that a held key sends.
const HELD_INTERVAL: std::time::Duration = std::time::Duration::from_millis(120);
const LIGHTS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

pub(crate) fn show_start_screen() -> Result<bool, String> {
    let mut out = io::stdout();
    let started = std::time::Instant::now();
    let mut last_drawn: Option<std::time::Instant> = None;
    let start_keys = keys_of(&StartScreen::START.keys);
    loop {
        let elapsed = started.elapsed().as_secs_f64();
        if last_drawn.is_none_or(|drawn_at| drawn_at.elapsed() >= TITLE_FRAME) {
            let (width, height) = terminal::size().map_err(|error| error.to_string())?;
            let lines = start_lines(width as usize, height as usize, elapsed);
            draw_lines(&mut out, lines, height as usize).map_err(|error| error.to_string())?;
            last_drawn = Some(std::time::Instant::now());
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
        let takes_text = false;
        let Some(name) = key_name(&pressed, takes_text) else {
            continue;
        };
        if name == keys::CTRL_C {
            return Ok(false);
        }
        // ENTER works before the prompt appears.
        if start_keys.contains(&name.as_str()) {
            return Ok(true);
        }
    }
}

/// The last key pressed. A terminal sends a held key as the same key, again and again.
#[derive(Default)]
struct LastKey {
    name: String,
    pressed_at: Option<std::time::Instant>,
}

impl LastKey {
    fn is_repeated_by(&mut self, name: &str) -> bool {
        let is_recent = self
            .pressed_at
            .is_some_and(|pressed_at| pressed_at.elapsed() < HELD_INTERVAL);
        let is_same = self.name == name;
        self.name = name.to_string();
        self.pressed_at = Some(std::time::Instant::now());
        is_recent && is_same
    }
}

pub(crate) fn run_keys(
    tracker: &mut Tracker,
    progress: &mut LaunchProgress,
    launch: &Launch,
) -> Result<(), String> {
    let mut out = io::stdout();
    let mut changed = true;
    let mut last_drawn = std::time::Instant::now();
    let mut last_key = LastKey::default();
    loop {
        let playing = tracker.app.transport.is_playing() || tracker.app.preview.is_playing();
        let on_arrange = tracker.top().name() == ARRANGE_PAGE;
        let showing_title = match progress.tick(playing, on_arrange) {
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
            if last_drawn.elapsed() >= TITLE_FRAME {
                let lines = title_lines(width as usize, height as usize, elapsed, Some(seconds));
                draw_lines(&mut out, lines, height as usize).map_err(|error| error.to_string())?;
                last_drawn = std::time::Instant::now();
            }
            changed = true;
        } else {
            // Draws after each key. While something plays it draws for the lights, which is less
            // often than the ticks that keep the player ahead. An animated page sets its own rate.
            let lights_due = playing && last_drawn.elapsed() >= LIGHTS_INTERVAL;
            let frame_due = tracker
                .top_page()
                .and_then(|page| page.animated())
                .and_then(|page| page.frame_interval())
                .is_some_and(|interval| last_drawn.elapsed() >= interval);
            if changed || lights_due || frame_due {
                tracker.resize(width as usize, height as usize);
                draw(&mut out, tracker).map_err(|error| error.to_string())?;
                changed = false;
                last_drawn = std::time::Instant::now();
            }
        }
        // If the sender ended by itself, that is a bug. Playing again starts it again.
        if tracker.app.transport.take_ended() {
            let lines = vec![errors::ERR_PLAYBACK_ENDED.to_string()];
            let dialog = MessageDialog::new(errors::ERR_PLAYBACK_ENDED_TITLE, lines);
            tracker.app.show_dialog(Box::new(dialog));
            changed = true;
        }
        let song_message = tracker.app.transport.tick(&tracker.app.document);
        let preview_message = tracker.app.preview.tick(&tracker.app.document);
        if let Some(message) = song_message.or(preview_message) {
            tracker.app.say(&message);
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
            tracker.app.is_key_held = last_key.is_repeated_by(&name);
            tracker.press(&name);
        }
        if tracker.app.quitting {
            return Ok(());
        }
    }
}

pub(crate) fn start_terminal() -> Result<(), String> {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        end_terminal();
        previous_hook(info);
    }));
    terminal::enable_raw_mode().map_err(|error| error.to_string())?;
    let mut out = io::stdout();
    queue!(out, EnterAlternateScreen, cursor::Hide).map_err(|error| error.to_string())?;
    out.flush().map_err(|error| error.to_string())
}

pub(crate) fn end_terminal() {
    let mut out = io::stdout();
    // An error here cannot be reported, because the program is ending.
    let _ = queue!(
        out,
        SetAttribute(Attribute::Reset),
        cursor::Show,
        LeaveAlternateScreen
    );
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
}

fn draw(out: &mut impl Write, tracker: &Tracker) -> io::Result<()> {
    draw_lines(out, tracker.screen(), tracker.app.screen.height)
}

/// Uses one update, so that the screen does not flicker.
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
    if let Some(color) = style.color.as_deref().and_then(parse_color) {
        queue!(out, SetForegroundColor(color))?;
    }
    if let Some(color) = style.bgcolor.as_deref().and_then(parse_color) {
        queue!(out, SetBackgroundColor(color))?;
    }
    Ok(())
}

fn parse_color(name: &str) -> Option<Color> {
    if let Some(hex) = name.strip_prefix(characters::HEX_COLOR_MARK) {
        let part = |channel_start: usize| hex_channel(hex, channel_start);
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
