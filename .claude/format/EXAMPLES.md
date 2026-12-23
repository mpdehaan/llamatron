# Examples and Demos

The rules for the sets in `examples/`, each with its ID.

## What lives where

| Id | Rule | |
| --- | --- | --- |
| EX1 | For musicians | `examples/` is for people interested in music, who may not be technical and may never develop the program. Every set there MUST be musically interesting to them. A set that exists only to test the program MUST NOT live there (`T17`). Test data MUST live beside the tests, in each crate's `src/tests/data/`. |
| EX2 | One song | A demo MUST contain one song. Where a feature seems to need more than one song, or a shape that no demo has, Claude MUST ask first and MUST do only what was asked. |
| EX3 | Track order | A new song, made by Claude or by the song wizard, MUST order its tracks with the chord tracks first, then the lead and the backing tracks, then the bass (Claude's choice), and the drums last. Existing examples MUST NOT change their order. |
| EX4 | Learning | `examples/learning/` MUST contain the demos in the order a newcomer learns. Each file MUST be numbered in that order, zero-padded so that the files sort (`01_hello_world.yml`). When a demo moves into, out of or within the order, Claude MUST renumber the learning demos after it, together with every reference to their files. A demo's song, and its sections and anchors in the documents, MUST go by the name after the number. |
| EX5 | By genre | `examples/by_genre/` MUST contain every other song, the pieces and the songs in the manner of others alike. Each MUST stand in a folder of its genre, named in lower case with spaces and hyphens made underscores (`examples/by_genre/tv_theme/`). A demo whose genre changes MUST move with it. The Entertainer, which has too many patterns to teach, is in `examples/by_genre/ragtime/`. |
| EX6 | Mashups | `examples/mashups/` MUST contain the mashups, each one work's notes set in another's style. Each MUST stand in a folder for its subgenre, which is the genre of the band that plays (`examples/mashups/metal/`). Each song's genre MUST be that subgenre and the word Mashup (Metal Mashup). That subgenre names the song's section (Metal) of `docs/demos/MASHUPS.md`, the Mashups chapter of the guide's Demo Songs. |
| EX7 | Synth and MIDI | A song played on the built-in synths MUST stand in its genre's folder, as every other demo does (`examples/by_genre/video_game/duck_blur.yml`). `examples/midi/` MUST contain the MIDI files to import, among them `examples/midi/entertainer.mid`, the Mutopia Project's public-domain piece, with its LilyPond source. |
| EX8 | Walked | `src/tests/playing/every_set.rs` walks the folders, opening and playing every demo without checking what it plays, and the comparisons check every export byte for byte. Claude MAY therefore edit a demo freely, and every change that is heard MUST be approved. |
| EX9 | Muted tracks | A muted track in a demo MUST have SILENT in its name. |

## Pieces, demos and their documents

| Id | Rule | |
| --- | --- | --- |
| EX10 | Two kinds | The pieces, `minimal_techno.yml` and `mainstreet_hoedown.yml`, MUST sound good and SHOULD last about three minutes. Every other set is a demo, which MUST teach one feature a scene at a time. |
| EX11 | Described | A demo MUST be described for people in `docs/DEMOS.md` and on its genre's page in `docs/demos/`, each written by hand (the document rules, "Generated files"): a section of its own, with a heading, a description and a summary of its key, tempo, length and features. A demo MUST also be described in the set's `description`, which says only what the demo is, how it sounds and how it works. The description MUST NOT contain an instruction for editing the demo, and MUST NOT mention Claude. |
| EX12 | Videos | A demo with a video MUST show it at the end of its section on its genre's page, under its summary, as a linked thumbnail like the guide's (`[![The Density demo, edm_density.yml, on YouTube](https://img.youtube.com/vi/ID/hqdefault.jpg)](https://www.youtube.com/watch?v=ID)`). A demo without a video MUST show none; the user adds them. A video is not redone when its demo changes; the disclaimer on Listening to the Demos says that a video may be out of date. The Density demo's video MUST also stand on the guide's front page and in `README.md`. |
| EX13 | No names | A demo's description MUST NOT reference another song or an artist. A heading MUST name the style ("Synth-Pop"), and a description MUST name the genre and the style. |
| EX14 | Length | A new example SHOULD aim at three minutes, and MAY run from two to four. It MAY be shorter where shorter is better, though several named scenes that show different options are usually worth their time. Another length is the user's to ask for. Existing demos MUST NOT change their length. Claude checks this rule by reading each demo's summary, not by a test. |
| EX15 | A demo for a feature | Claude MUST ask the user every time whether a new feature gets a demo (`F4`). |
| EX33 | Built-in generator tabs | A demo MUST put each generator on a track's, a scene's or a clip's built-in generator tab, and MUST use the "More Generators" section only as a last resort, when no built-in tab can do what it needs. |
| EX34 | True to its notes | When Claude edits a demo or an example, the result MUST stay true to the notes in its file, unless the user asks otherwise. |

## What may be taken from a work

| Id | Rule | |
| --- | --- | --- |
| EX16 | Chords and form | Claude MAY take from the work studied its chord progression and the order of its sections, because a progression is nobody's property. Claude MUST look them up from chord charts, and MUST NOT rely on memory alone. Claude MUST NOT take the work's melody, riff or bass line, and MUST NOT read or reproduce them, even where it knows them. |
| EX17 | Written new | Claude MUST write the demo's melody new: it moves the way the genre's melodies usually move, with the same kind of feel. Claude MUST write the rhythms of its parts new too (Claude's choice, so that each demo is an original piece). |
| EX18 | Traits only | Claude MUST write a genre demo's melody from measured traits of the studied melody, and MUST NOT write it from the melody's notes. A lookup MUST report only traits, section by section: the range and where it sits above the tonic, how busy the line is, how many beats a note lasts, the shares of steps, leaps and repeated notes, the share of chord tones, how syncopated it is. No note, rhythm or tab in order MAY reach Claude, and nothing of them MAY be stored. The traits MUST come from what Claude knows or from the user. Claude MUST NOT fetch a page of a site whose terms forbid copying or automated reading. |
| EX19 | What is known | Claude MAY freely use what it knows of the work: its chords and how long each lasts, its form, its arrangement and instruments, its groove and tempo, its devices (a key change, a stop), and the general traits of its melody. Claude MUST NOT write a run of notes of its melody, riff or bass line from memory. |
| EX20 | Mashups' band | A mashup MUST NOT give the borrowed work's main tune to the lead alone over a beat, which sounds like a medley record. The band MUST play in its genre throughout, with the genre's own licks, fills and answers around the borrowed phrases. The parts MUST trade the tune and reply to each other, sharing the borrowed notes as that genre's players would share them. The licks MUST be new, and MUST NOT be the reference work's. |

## Writing a genre demo

| Id | Rule | |
| --- | --- | --- |
| EX21 | Composed | Claude MUST compose a tune, and MUST NOT make it at random. Phrases MUST rise and fall with a shape; a motif MUST come back varied; a leap MUST be answered by steps the other way; note lengths MUST make a rhythm that repeats; a phrase MUST end on a longer note of the chord; the manner MUST be the genre's own. Claude MUST use an effect only where the style has it: a baroque or novelty tune MUST NOT get a modern club build (Shapes' Density or Swell). |
| EX22 | The two blocks | Before writing a note, Claude MUST put two blocks into the demo's notes, and MUST check every part against them. **Subgenre:** its exact name, its drums, tempo and feel, bass, builds, sounds, melody manner and form. **The checklist:** why the work is good and remembered, in a sentence, which every choice serves; the hook and the instrument carrying it; the emotion; the lift (where the biggest moment is and what changes there in register, loudness, voices and drums); the contrast between quiet and loud sections; the lead's, chords' and bass's sounds, each a General MIDI sound with the right attack, a sung lead never on a soft sound alone; each section's tune, its register, note lengths and shape, the chorus above the verse where the song lifts. |
| EX23 | Drums first | Claude MUST write the drums first. A genre demo with the wrong drum style has failed whatever else is right; the kick's rhythm and weight matter above all. Claude MUST write the bass's rhythm next. |
| EX25 | The generators | A genre demo that Claude writes or rewrites MUST use the generators that fit. It MUST use Chords heavily: a part is one written bar that the Progression mode moves through the song's chords, with voice leading on keyboard and pad chords. It MUST use the Accompaniment in guitar mode on guitar parts, and in strum mode on plucked parts that are not guitars. It MUST use a Hocket where two instruments trade a line, and Shapes for builds. A demo MUST NOT use Keyswitches while the demos play through FluidSynth. |

## A sung lead

Before writing or reworking a genre demo after a sung work, Claude MUST set out how the work's lines are sung: how
many lines a stanza has, how long each is, which start with a pickup, where the singer breathes, and what answers in
the gaps. Claude MUST NOT write a lyric into any file. The lead MUST follow that plan with pitches of its own. A song
MAY have a reason to do otherwise. A learning example, and a genre demo after an instrumental, are exempt.

| Id | Rule | |
| --- | --- | --- |
| EX26 | Room to breathe | The lead SHOULD sound for no more than about three quarters of a verse or chorus. A phrase SHOULD run no longer than four bars without a rest of at least half a beat. |
| EX27 | Pickups | A line SHOULD start with a pickup wherever the work's line does, and SHOULD land on the downbeat. |
| EX28 | Line lengths | A stanza SHOULD mix its line lengths as the work does: short clauses, then a longer last line. |
| EX29 | Answers | An instrument or a second voice SHOULD answer in the rests wherever the work has an answer. |

## Velocity

| Id | Rule | |
| --- | --- | --- |
| EX30 | A full default | A lead MUST have one default velocity, about 104, and MUST move from it by accents only. An accent SHOULD be at most 14 above the default and at most 12 below it. A lead's note MUST NOT be under 90. |
| EX31 | Accents | The accents MUST come from the phrase and the rhythm. A pickup MUST be softer. The stressed note that a line lands on MUST be accented. A line's highest note MUST take the strongest accent. A note sung ahead of the beat MUST be accented. A line's last note MUST ease a little. |
| EX32 | Quieter by fewer | Claude MUST NOT make a section quieter by lowering all of its notes; a quieter section MUST have fewer instruments. A section's loudest note MUST NOT fall under 100. Claude MUST use velocity sparingly: a song that is too quiet is worse than one that is plain. |
