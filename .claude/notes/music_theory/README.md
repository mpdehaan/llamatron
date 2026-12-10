# Music Theory Notes

What Claude knows about how songs are put together, kept by Claude and for
Claude, so that the song wizard and the style templates are built on stated
principles rather than on what is remembered that day. The user may ask for a
summary of any of it written for people.

## The Rules of These Notes

- The notes run ahead of the code: a note need not match what is built, and a
  build is checked against the notes. Where a note says the code holds
  something, that is a convenience, never a limit: the note is updated rather
  than followed.
- No band, artist, composer, song or other work is named, only genres and
  subgenres. A name the user mentions in conversation is never written down
  anywhere. No melody, riff, bass line or lyric is written down. One exception:
  a note Claude wrote in another conversation, handed over by the user as
  Claude's own, is folded in nearly whole, in a section that says so, and keeps
  the names it has, in these notes only.
- Principles are stated high level, in Claude's own words, with no source
  listed. What may go in: what public searching finds, general theory, and the
  theory books the user lent, paraphrased as principles with no passage,
  example or exercise taken. Nothing learned from the homage work goes in.
- Each statement says how sure it is where that matters: **measured** (a study
  counted it), **practice** (what arrangers and players commonly say and do),
  **judgment** (Claude's own, to be tested by listening).
- Claude reads the subject's file before building in its area, and adds to the
  notes freely whenever the work teaches something; a new file is proposed
  first. A note never read while working in its subject is proposed for
  removal.
- As a principle is built in the `music_theory` package, its note shrinks to a
  line pointing at its module; the notes keep what is not built yet, and the
  reasons, certainty and examples, which stay out of the code.

## The Files

| File | Subject |
| --- | --- |
| `SONG_STRUCTURE.md` | sections, forms, lengths, intros, endings, every join |
| `HOOKS.md` | what a hook is, where hooks go, repetition and variation |
| `HOOK_AND_CHORUS.md` | the hook against the rest of its chorus in notes: plans of lines, the six operations, pushes, the one odd detail, genres, a constructive writer's steps, and a professor's second opinion on the genres |
| `MELODY.md` | how a melody is made and made interesting |
| `PHRASING.md` | lines, each section's layout of them, density, stress, checks a program runs |
| `HARMONY.md` | progressions, borrowed chords, chords across sections |
| `RHYTHM_AND_GROOVE.md` | drumming: groove, fills, ghost notes, feel, the kit by section |
| `ARPEGGIOS.md` | arpeggiators, sequenced lines, the ostinato |
| `KEYBOARDS.md` | organs, keyboard bass, voicings and accompaniment by genre |
| `LEADS.md` | composing a lead line: target notes, development, the arc |
| `BASS_LINES.md` | bass parts by family, keyboard and organ bass |
| `DRUM_MACHINES.md` | what each kind of machine gave its genres, never named |
| `BAND_INTERPLAY.md` | who answers whom, layering, room, trading parts |
| `ACCOMPANIMENT.md` | the catalog of accompaniment styles for every instrument, what each needs, and where each subgenre starts |
| `ARRANGING_ADVICE.md` | energy, joins, bridges, solos, players, each genre's tell |
| `PLAYER_STYLE.md` | what separates skilled players, and when a rule is broken |
| `MUSICIANSHIP_MAP.md` | the bodies of musical knowledge, how they depend on each other, where the code holds them |
| `SONG_ANALYSIS.md` | reading a score into an analysis and Markov chains: keys, chords, non-chord tones, figures, realizations, sections |
| `.claude/notes/music_theory/genres/` | a file for each genre and its subgenres, and for kinds of music not yet a genre of the wizard |

## Measuring, and Weighting

- A statement marked (measured) comes from counting chords and sections in the
  transcriptions of `output/library/` (chart songs by decade, chords by genre
  tag, drummers by style), never from melodies, and names no song. Measures
  correct a template's settings: lengths, shares, what a decade or a style
  really does.
- Averaging many styles together makes mud. A style is a range of habits with
  shares, and where two habits fight, the style is split rather than blended.
- The user weights habits up and down. Weighted up so far: craft in the tune
  (melody first, a bright tune over a sad story, a hook every few bars), and a
  lead instrument that sings like a voice over a funk groove. Recorded as
  habits, never as names.
