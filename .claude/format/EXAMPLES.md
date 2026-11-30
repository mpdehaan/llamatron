# Examples and Demos

The rules for the sets in `examples/`, each with its ID.

## What lives where

| Id | Rule | |
| --- | --- | --- |
| EX1 | For musicians | `examples/` is for people interested in music, who may not be technical and may never develop the program: every set there is musically interesting to them. A set that exists only to test the program never lives there (`T17`); test data lives beside the tests, in each crate's `tests/data/` and `py_legacy/frozen_test_data/test_data/`. |
| EX2 | One song | A demo holds one song. Where a feature seems to need more than one song, or a shape no demo has, Claude asks first and keeps to what was asked. |
| EX3 | Track order | A new song, made by Claude or by the song wizard, orders its tracks with the chord tracks first, then the lead and the backing tracks, then the bass (Claude's choice), and the drums last. Existing examples keep their order. |
| EX4 | Learning | `examples/learning/` holds the demos in the order a newcomer learns, each file numbered in that order, zero-padded so that the files sort (`01_hello_world.yml`). A demo moved into, out of or within the order renumbers the learning demos after it, with every reference to their files; a demo's song and its sections and anchors in the documents go by the name after the number. |
| EX5 | By genre | `examples/by_genre/` holds every other song, the pieces and the songs in the manner of others alike, each in a folder of its genre, in lower case with spaces and hyphens made underscores (`examples/by_genre/tv_theme/`); a demo whose genre changes moves with it. The Entertainer, with too many patterns to teach, is in `examples/by_genre/ragtime/`. |
| EX6 | Mashups | `examples/mashups/` holds the mashups, each one work's notes set in another's style, in a folder for each subgenre, the genre of the band that plays (`examples/mashups/metal/`); each song's genre is that subgenre and the word Mashup (Metal Mashup), which names its page, `docs/demos/METAL_MASHUP.md`, listed under the guide's Mashups heading. |
| EX7 | Synth and MIDI | `examples/synth/` holds the songs played wholly on the built-in synths (`duck_blur.yml`); `examples/midi/` the MIDI files to import, among them `examples/midi/entertainer.mid`, the Mutopia Project's public-domain piece, with its LilyPond source. |
| EX8 | Walked | `src/tracker/tests/every_set_plays.rs` walks the folders, opening and playing every demo without checking what it plays, and the comparisons hold every export byte for byte, so a demo is edited freely and every change heard is approved. |
| EX9 | Muted tracks | Muted tracks in the demos have SILENT in their names. |

## Pieces, demos and their documents

| Id | Rule | |
| --- | --- | --- |
| EX10 | Two kinds | The pieces, `minimal_techno.yml` and `mainstreet_hoedown.yml`, are meant to sound good and last about three minutes. Every other set is a demo, which teaches one feature a scene at a time. |
| EX11 | Described | A demo is described for people in `docs/DEMOS.md` and on its genre's page in `docs/demos/`, each written by hand (`DC13`): a section of its own, a heading, a description and a summary of its key, tempo, length and features; and in the set's `description`, whose "When changing this demo" part says what to keep true when editing it. |
| EX12 | Videos | A demo with a video shows it at the end of its section on its genre's page, under its summary, as a linked thumbnail like the guide's (`[![The Density demo, edm_density.yml, on YouTube](https://img.youtube.com/vi/ID/hqdefault.jpg)](https://www.youtube.com/watch?v=ID)`); a demo without one shows none, and the user adds them. A video is not redone when its demo changes; the disclaimer on Listening to the Demos says a video may be out of date. The Density demo's is also on the guide's front page and in `README.md`, under the visualizers' video. |
| EX13 | No names | Demos reference no other song or artist in their descriptions: a heading names the style ("Synth-Pop"), and a description the genre and the style. |
| EX14 | Length | A new example aims at three minutes and may run from two to four; shorter where shorter is better, though several named scenes that show different options are usually worth their time. Another length is the user's to ask for; existing demos keep theirs. Kept by reading each demo's summary, not by a test. |
| EX15 | A demo for a feature | Whether a new feature gets a demo is asked of the user every time (`F4`). |

## What may be taken from a work

| Id | Rule | |
| --- | --- | --- |
| EX16 | Chords and form | From the work studied, its chord progression and the order of its sections may be taken, since a progression is nobody's property, looked up from chord charts and never from memory alone; never its melody, riff or bass line, which Claude neither reads nor reproduces, even where it knows them. |
| EX17 | Written new | The demo's melody moves the way the genre's melodies usually move, with the same kind of feel, written new; the rhythms of its parts are written new too (Claude's choice, to keep each demo an original piece). |
| EX18 | Traits only | A genre demo's melody is written from measured traits of the studied melody, never from its notes: a lookup reports only traits, section by section (the range and where it sits above the tonic, how busy the line is, how many beats a note lasts, the shares of steps, leaps and repeated notes, the share of chord tones, how syncopated it is); no note, rhythm or tab in order reaches Claude, and nothing of them is stored. The traits come from what Claude knows or from the user; Claude fetches no page of a site whose terms forbid copying or automated reading. |
| EX19 | What is known | What Claude knows of the work is used freely: its chords and how long each lasts, its form, its arrangement and instruments, its groove and tempo, its devices (a key change, a stop), and the general traits of its melody. No run of notes of its melody, riff or bass line is written from memory. |
| EX20 | Mashups' band | A mashup never gives the borrowed work's main tune to the lead alone over a beat, which sounds like a medley record: the band plays in its genre throughout, with the genre's own licks, fills and answers around the borrowed phrases, parts trading the tune and replying to each other, the borrowed notes shared as that genre's players would share them. The licks are new, never the reference work's. |

## Writing a genre demo

| Id | Rule | |
| --- | --- | --- |
| EX21 | Composed | A tune is composed, never random: phrases rise and fall with a shape, a motif comes back varied, a leap is answered by steps the other way, note lengths make a rhythm that repeats, a phrase ends on a longer note of the chord, the manner the genre's own. An effect is used only where the style has it: no modern club build (Shapes' Density or Swell) on a baroque or novelty tune. |
| EX22 | The two blocks | Before a note is written, two blocks go into the demo's notes, and every part is checked against them. **Subgenre:** its exact name, its drums, tempo and feel, bass, builds, sounds, melody manner and form. **The checklist:** why the work is good and remembered, in a sentence, which every choice serves; the hook and the instrument carrying it; the emotion; the lift (where the biggest moment is and what changes there in register, loudness, voices and drums); the contrast between quiet and loud sections; the lead's, chords' and bass's sounds, each a General MIDI sound with the right attack, a sung lead never on a soft sound alone; each section's tune, its register, note lengths and shape, the chorus above the verse where the song lifts. |
| EX23 | Drums first | The drums come first: a genre demo with the wrong drum style has failed whatever else is right, the kick's rhythm and weight above all; the bass's rhythm is next. |
| EX24 | Rebuilds counted | A genre demo's notes say which rebuild the file is ("Rebuild version 2."), counted from 1 for the first version checked in. |
| EX25 | The generators | A genre demo written or rewritten uses the generators that fit: Chords heavily, a part being one written bar its Progression mode moves through the song's chords, its voice leading on keyboard and pad chords; Guitarify on guitar parts, its Strum mode on plucked parts that are not guitars; a Hocket where two instruments trade a line; Shapes for builds. Keyswitches stay out while the demos play through FluidSynth. |

## A sung lead

Before a genre demo after a sung work is written or reworked, Claude sets out how the work's lines are sung: how many
lines a stanza has, how long each is, which start with a pickup, where the singer breathes, and what answers in the
gaps. No lyric is written into any file. The lead follows that plan with pitches of its own. A song may have a reason
to do otherwise; a learning example and a genre demo after an instrumental are exempt.

| Id | Rule | |
| --- | --- | --- |
| EX26 | Room to breathe | The lead generally sounds for no more than about three quarters of a verse or chorus, and a phrase generally runs no longer than four bars without a rest of at least half a beat. |
| EX27 | Pickups | A line generally starts with a pickup wherever the work's does, and lands on the downbeat. |
| EX28 | Line lengths | A stanza generally mixes its line lengths as the work does: short clauses, then a longer last line. |
| EX29 | Answers | An instrument or a second voice generally answers in the rests wherever the work has an answer. |

## Velocity

| Id | Rule | |
| --- | --- | --- |
| EX30 | A full default | A lead keeps one default velocity, about 104, and moves from it by accents only: generally up to 14 above and no more than 12 below, never under 90. |
| EX31 | Accents | The accents come from the phrase and the rhythm: a pickup is softer, the stressed note a line lands on is accented, a line's highest note takes the strongest accent, a note sung ahead of the beat is accented, and a line's last note eases a little. |
| EX32 | Quieter by fewer | A section is never made quieter by lowering all of its notes; a quieter section has fewer instruments. No section's loudest note falls under 100. Velocity is used sparingly: a song too quiet is worse than one that is plain. |
