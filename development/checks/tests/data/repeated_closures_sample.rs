// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check for repeated closures: each closure the check must report carries the mark `flagged`.

/// The same closure in three places, one inside a macro and one laid out otherwise.
fn tracks(song: &Song, id: TrackId) -> bool {
    let place = song.tracks.iter().position(|track| track.id() == id); // flagged
    println!("{}", song.tracks.iter().any(|track| track.id() == id)); // flagged
    let found = song.tracks.iter().find(
        |track| // flagged
            track.id() == id,
    );
    place.is_some() && found.is_some()
}

/// A closure in two places.
fn scenes(song: &Song, name: &str) -> bool {
    song.scenes.iter().any(|scene| scene.name() == name)
        && song.others.iter().any(|scene| scene.name() == name)
}

/// The same work under other names in three places: only the same text is counted.
fn clips(song: &Song, id: ClipId) -> bool {
    song.first.iter().any(|clip| clip.id() == id)
        && song.second.iter().any(|slot| slot.id() == id)
        && song.third.iter().any(|item| item.id() == id)
}

/// Closures that only name a field or call one method.
fn notes(first: &[Note], second: &[Note], third: &[Note]) -> [i64; 6] {
    [
        first.iter().map(|note| note.step).sum(),
        second.iter().map(|note| note.step).sum(),
        third.iter().map(|note| note.step).sum(),
        first.iter().map(|note| note.end()).sum(),
        second.iter().map(|note| note.end()).sum(),
        third.iter().map(|note| note.end()).sum(),
    ]
}

/// The closure two places above write, a third time in code built for the crates' tests alone.
#[cfg(feature = "testing")]
fn has_scene(song: &Song, name: &str) -> bool {
    song.drafts.iter().any(|scene| scene.name() == name)
}

#[cfg(test)]
mod tests {
    fn scene(song: &Song, name: &str) -> bool {
        song.scenes.iter().all(|scene| scene.name() == name)
    }
}
