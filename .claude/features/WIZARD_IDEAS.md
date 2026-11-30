# Song Wizard Ideas

Wanted work on the song wizard, its players and its style templates. Agreed designs are in
`.claude/planning/WIZARD_DESIGNS.md`, each section headed by its idea's ID; the wizard's rules are in `SONG_WIZARD.md`.
The rules every ideas file follows are in `.claude/rules/COMMUNICATION.md`, "The ideas files and the queue".

## The Wizard

Each designed in its section of `WIZARD_DESIGNS.md`.

- WIZ-1 **The wizard in Rust**: built new from the design, the retired wizard a reference and its templates a vocabulary to
  review, never a target or a sweep; in eight steps, each ending in songs and a listening set, the first a plain song in
  one chord-led, sung rock subgenre. The player types are discussed with the user before any building starts.
- WIZ-56 **The chart**: one plan of the song that every player reads: the frame, the form, each section's chords and
  how it ends, the named melodies, the main idea, the register plan, and each section's Energy, who is in front, who
  answers and how it is entered.
- WIZ-57 **Forms by family**, and the job of each kind of section.
- WIZ-16 **Harmony**: chord families, each section's chords, and the ending of each section set from the next one's first
  chord; then what the wizard's progression picker does well worked back into the Chords generator.
- WIZ-28 **Melody and hooks**: one writer, rhythm first, early notes as a pass of their own, the hook written first with
  the chorus as its frame, returns that differ by recipe.
- WIZ-26 **Rhythm and groove**: the drummer and the feel; an IDM subgenre after.
- WIZ-21 **The band**: roles, a player's states and type, and how players share space; one Musician kind.
- WIZ-47 **Energy**, with Size, Busy and Tension inside it; Tension with no field until heard to need one.
- WIZ-58 **Joins and playing together**: joins, starts, endings, and the pushes, stops and silences the whole band plays
  in the same bar.
- WIZ-2 **Electronic genres on the built-in synths**: their own model of blocks and layers, with exact repetition and no
  Musicians; FluidSynth's General MIDI sounds only where FluidSynth is installed and the person opts in.
- WIZ-59 **The wizard's pages**: Genre, Form, Band, Composition and Apply, only Genre required, as drawn.
  The screens, at 80x24, every name in them a plain description until the user names it (a made-up song: driving rock
  in E at 128, eight sections, 80 bars):

  The Genre tab, opened on Genre:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  │       └──────┴──────┴─────────────┴───────┴──────────────────────────────────┐
  │ GENRE                                                                        │
  │                                                                              │
  │ ▶ Genre          Rock ▾                    Tempo          128 (110 to 150)   │
  │   Subgenre       driving rock ▾            Length         single ▾  2:30     │
  │   Kind of song   any (from subgenre) ▾     Instrumental   □                  │
  │   Mood           bright (from subgenre) ▾  Name           song-1             │
  │   Scale          Major (from mood)                                           │
  │   Key            E ▾                                                         │
  │                                                                              │
  │                                                                              │
  │                                                                              │
  │                                                                              │
  │ PgDn Next >                                                                  │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Form tab on the song as a whole; the list is the chart:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
  │ ▶ Song                  │ THE SONG                                           │
  │   intro     4 ██░░░░░░  │                                                    │
  │   verse-1  16 ████░░░░  │   Arc            rising in steps (from subgenre) ▾ │
  │   chorus-1  8 ██████░░  │   Contrast       ██████░░░░  6  (from subgenre)    │
  │   verse-2  16 █████░░░  │   Starts with    the riff alone (from subgenre) ▾  │
  │   chorus-2  8 ███████░  │   The middle     bridge ▾                          │
  │   bridge    8 ███░░░░░  │   Ends with      a held last chord ▾               │
  │   chorus-3 16 ████████  │                                                    │
  │   ending    4 ███░░░░░  │   8 sections, 80 bars, 2:30                        │
  │   + (New)               │   the peak: chorus-3                               │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Arc picker:

  ```
  ╔════════════════════════════════════════╗
  ║  Arc (song-1)                          ║
  ║                                        ║
  ║  ▶ rising in steps (from subgenre)     ║
  ║    one long climb                      ║
  ║    big start, drop to the verse        ║
  ║    loud choruses, quiet verses         ║
  ║    a player added each section         ║
  ║    build and drop, twice               ║
  ║    one long breakdown                  ║
  ║    a peak and a quiet close            ║
  ║    a swell and a fade                  ║
  ║    level                               ║
  ║                                        ║
  ╚════════════════════════════════════════╝
    ESC  cancel   ↑↓  move   ENTER  choose
  ```

  The Form tab on one section:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
  │   Song                  │ CHORUS-1                                           │
  │   intro     4 ██░░░░░░  │                                                    │
  │   verse-1  16 ████░░░░  │ ▶ Kind           chorus ▾                          │
  │ ▶ chorus-1  8 ██████░░  │   Bars           8                                 │
  │   verse-2  16 █████░░░  │   Energy         ██████░░  6 rising (from arc)     │
  │   chorus-2  8 ███████░  │   Enters with    fill and crash (from energy) ▾    │
  │   bridge    8 ███░░░░░  │   Chords         the song's ▾                      │
  │   chorus-3 16 ████████  │   In front       vocal (from subgenre) ▾           │
  │   ending    4 ███░░░░░  │   Answered by    guitar-1 (from subgenre) ▾        │
  │   + (New)               │   + Who plays    (set)                             │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
    Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Enters with picker, on a rising join:

  ```
  ╔════════════════════════════════════════╗
  ║  Enters with (chorus-1)                ║
  ║                                        ║
  ║  ▶ fill and crash (from energy)        ║
  ║    a build                             ║
  ║    a drop-out and crash                ║
  ║    a pickup                            ║
  ║    stop and slam                       ║
  ║    a push                              ║
  ║    stops                               ║
  ║    a walk in the bass                  ║
  ║    straight in                         ║
  ║                                        ║
  ╚════════════════════════════════════════╝
    ESC  cancel   ↑↓  move   ENTER  choose
  ```

  The Form tab with Who plays opened:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
  │   Song                  │ CHORUS-1                                           │
  │   intro     4 ██░░░░░░  │                                                    │
  │   verse-1  16 ████░░░░  │   Chords         the song's ▾                      │
  │ ▶ chorus-1  8 ██████░░  │   In front       vocal (from subgenre) ▾           │
  │   verse-2  16 █████░░░  │   Answered by    guitar-1 (from subgenre) ▾        │
  │   chorus-2  8 ███████░  │ ▶ - Who plays                                      │
  │   bridge    8 ███░░░░░  │     vocal        ▣                                 │
  │   chorus-3 16 ████████  │     guitar-1     ▣      guitar-2   ▣               │
  │   ending    4 ███░░░░░  │     bass         ▣      drums      ▣               │
  │   + (New)               │     keys         □  (from energy)                  │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to list   ↑↓  move   Space/ENTER  open or close   L  listen
    PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Band tab on the band as a whole:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┘      └─────────────┴───────┴──────────────────────────────────┐
  │ ▶ Band                  │ THE BAND                                           │
  │   vocal                 │                                                    │
  │   guitar-1              │ ▶ Size           full band (from subgenre) ▾       │
  │   guitar-2              │   Performance    ██████░░░░  tight to loose        │
  │   bass                  │   Sounds         General MIDI ▾                    │
  │   drums                 │                                                    │
  │   keys                  │   6 players: the tune, the answer, the chords,     │
  │   + (New)               │   the bass, the time, a color                      │
  │                         │                                                    │
  │                         │                                                    │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Band tab on one player:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┘      └─────────────┴───────┴──────────────────────────────────┐
  │   Band                  │ GUITAR-1                                           │
  │   vocal                 │                                                    │
  │ ▶ guitar-1              │ ▶ Plays          ▣                                 │
  │   guitar-2              │   Type           the busy one (from subgenre) ▾    │
  │   bass                  │   Job            the answer (from subgenre) ▾      │
  │   drums                 │   Sound          overdriven guitar (from band) ▾   │
  │   keys                  │                                                    │
  │   + (New)               │   states: out, light, medium, strong, full         │
  │                         │   figures: 3, drawn from the seed                  │
  │                         │                                                    │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Band tab on the drums:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┘      └─────────────┴───────┴──────────────────────────────────┐
  │   Band                  │ DRUMS                                              │
  │   vocal                 │                                                    │
  │   guitar-1              │ ▶ Plays          ▣                                 │
  │   guitar-2              │   Type           the one who anchors ▾             │
  │   bass                  │   Played by      a person (from subgenre) ▾        │
  │ ▶ drums                 │   Sound          standard kit (from band) ▾        │
  │   keys                  │   Kit            6 pieces (from subgenre) ▾        │
  │   + (New)               │                                                    │
  │                         │                                                    │
  │                         │                                                    │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Type picker:

  ```
  ╔════════════════════════════════════════╗
  ║  Type (guitar-1)                       ║
  ║                                        ║
  ║  ▶ the busy one (from subgenre)        ║
  ║    the one who anchors                 ║
  ║    the melodic one                     ║
  ║    the one who leaves most out         ║
  ║    the one who shows off               ║
  ║                                        ║
  ╚════════════════════════════════════════╝
    ESC  cancel   ↑↓  move   ENTER  choose
  ```

  The Composition tab on Chords:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┴──────┘             └───────┴──────────────────────────────────┐
  │ ▶ Chords                │ CHORDS                                             │
  │   Main idea             │                                                    │
  │   verse melody          │ ▶ Progression    I V vi IV (from subgenre) ▾       │
  │   chorus melody         │                                                    │
  │   bridge melody         │   verse          E    B    C#m  A                  │
  │   intro statement       │   chorus         A    E    B    B                  │
  │   ending statement      │   bridge         C#m  A    E    B7                 │
  │                         │   ending         A    B    E                       │
  │                         │                                                    │
  │                         │   each section closes into the next                │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
    Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Composition tab on the main idea:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┴──────┘             └───────┴──────────────────────────────────┐
  │   Chords                │ MAIN IDEA                                          │
  │ ▶ Main idea             │                                                    │
  │   verse melody          │ ▶ Kind           a sung hook (from subgenre) ▾     │
  │   chorus melody         │   Carried by     vocal (from band) ▾               │
  │   bridge melody         │   Shape          rises, then falls ▾               │
  │   intro statement       │   Starts         just after the beat ▾             │
  │   ending statement      │   Notes          ████░░  5                         │
  │                         │   Reaches        a fifth above home ▾              │
  │                         │   Ends           hanging ▾                         │
  │                         │   L Listen   B With Band   T Another Take          │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
    PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Another take dialog:

  ```
  ╔════════════════════════════════════════╗
  ║  Another take (main idea)?             ║
  ║                                        ║
  ║  ▶ the same rhythm, new notes          ║
  ║    the same notes, a new rhythm        ║
  ║    something else                      ║
  ║                                        ║
  ╚════════════════════════════════════════╝
    ESC  cancel   ↑↓  move   ENTER  choose
  ```

  The Composition tab on a melody:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┴──────┘             └───────┴──────────────────────────────────┐
  │   Chords                │ CHORUS MELODY                                      │
  │   Main idea             │                                                    │
  │   verse melody          │   B4 │        ■■■             │                    │
  │ ▶ chorus melody         │   G#4│    ■■■■   ■■■■         │                    │
  │   bridge melody         │   E4 │■■■■            ■■■■■■■■│                    │
  │   intro statement       │      1        2       3       4                    │
  │   ending statement      │   written by the wizard: holds the main idea       │
  │                         │                                                    │
  │                         │   L Listen   B With Band                           │
  │                         │   T Another Take   E Edit Notes                    │
  │                         │                                                    │
  │                                                                              │
  │ PgUp < Back   PgDn Next >                                                    │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to list   ←↑↓→  move   ENTER  press
    PgUp  back   PgDn  next   Tab  to tabs
  ```

  The Apply tab:

  ```
   SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                                song: untitled
   NEW SONG WIZARD: song-1
  ┌───────┬──────┬──────┬─────────────┬───────┐
  │ Genre │ Form │ Band │ Composition │ Apply │
  ├───────┴──────┴──────┴─────────────┘       └──────────────────────────────────┐
  │ APPLY                                                                        │
  │                                                                              │
  │   Song      song-1                Genre    Rock, driving rock                │
  │   Key       E Major               Tempo    128      Length   2:30            │
  │   Form      intro verse chorus verse chorus bridge chorus chorus ending      │
  │   Band      vocal: voice oohs      guitar-1: overdriven guitar               │
  │             guitar-2: clean guitar bass: picked bass                         │
  │             drums: standard kit    keys: organ                               │
  │                                                                              │
  │   [ Apply ]   writes the song as one undo step, then shows Arrange           │
  │                                                                              │
  │                                                                              │
  │ PgUp < Back                                                                  │
  └──────────────────────────────────────────────────────────────────────────────┘

  ────────────────────────────────────────────────────────────────────────────────
    ESC  to tabs   ↑↓  move   ENTER  apply   PgUp  back   Tab  to tabs
  ```

- WIZ-40 **How a song is written into llamatron's objects**: guide tracks, a scene a section, a pattern a player's state,
  and the generators that play them.
- WIZ-60 **The musical checks**, and listening.
- WIZ-62 **Variety**: two songs of one subgenre are two songs, differing first in melody, harmony, form and groove, never
  only in fills.
- WIZ-63 **Researching and filling each subgenre**: a dossier for each subgenre, and the style templates rebuilt as data
  from it.
- WIZ-64 **Moods**: eight, each a lean on everything, never the scale alone.
- WIZ-65 **The corpus digest**: tables measured once from the public-domain corpus.
- WIZ-66 **Movements**: classical as a genre of the one wizard, its forms about nine minutes long where they suit it.
- WIZ-67 **The motif ledger**, and development by named operations.
- WIZ-68 **Phrases**: a skeleton and a cadence, then the motif.
- WIZ-69 **Counterpoint**: a checker, a writer of voices, and the imitative forms.
- WIZ-70 **Scoring**: from a keyboard sketch to an ensemble.

The research behind these, Claude's answer, and the revision's summary, questions and further drawings, are in
`.claude/notes/wizard/`.

## Beyond the Design

- WIZ-5 **The read head in a melody's notes**: while a melody's notes are edited and Listen is pressed, the editor shows
  the read head as the piano roll does.
- WIZ-11 **A chorus edited by hand, quoted**: the intro, a bridge and a solo quoting a chorus whose notes a person edited.
- WIZ-14 **A second Part** on the page (the list of Parts, the arc, transitions); the model already has the Part level. Main
  ideas beyond one in a Part, and a later Part referring to an earlier one's main idea.
- WIZ-15 **Section kinds still to write**: a recall of an earlier melody refitted to the key and tempo; a chain of
  fragments.
- WIZ-19 **The Scale field** offering every scale; a meter changing inside a song.
- WIZ-20 **The documentation**, deep and complete, held back until release; the wizard stays out of the documents for
  people until the user says it is ready.
- WIZ-23 **Twin leads and trading**: harmonized hooks and two leads at once; trading the tune, and Interplay in the solo.
- WIZ-25 **A stronger Humanize generator** for the wizard to use.
- WIZ-46 **A section's place on the line of fifths**: each section moved up to two places either way, chords and tune
  together, such as a verse in major with a mixolydian chorus.
- WIZ-53 **More than two guitarists**: a third guitarist doubling the chords an octave apart or in another voicing,
  playing an acoustic guitar under electric ones, or joining the lead in a tune harmonized in thirds; the solo passing
  between two lead players. Undecided: whether the count alone is chosen and the genre decides what the extra player does,
  or the person picks the extra player's job.
- WIZ-55 **The wizard's unfinished parts**: key changes for a longer song, asking the person about them; stages inside one
  long solo with the band rising a step a stage, a second player trading, a jam on a vamp, the drum solo's named stages
  and a closing solo that jumps the tempo.
- WIZ-61 **Remaking one section**: the wizard reopened on a song it made, to write one section again.

## Genres

- Classical, then the other styles.
- Country, then rock subgenres (pop punk, emo, ska punk, power pop, yacht rock), jazz last, template corrections from corpus
  measures first. "Ska" as a subgenre (which genre holds it, asked).
- "Soundtrack" with "adventure score" and "synth score".
- "TV sitcom" and "music box": proposals for subgenres, bands and forms, then templates. "TV epic": web research first.
- The obvious subgenres and genres missing: a discussion.
- WIZ-51 **A Hip Hop genre**: a style template for hip hop, with its subgenres, from clean research, with nobody named. It
  would lean on drum breaks and loops and on a voice part that is rhythm more than tune.
- WIZ-52 **An Archaic genre**: old styles as a genre, with subgenres such as plainchant (one unaccompanied line in a church
  mode, free of a beat), harp music, renaissance songs and dances, and whatever else of early music fits (medieval dance
  tunes, lute songs, rounds, a drone under a tune). Each from clean research and from what the public-domain corpus can be
  measured for, with nobody named. It would want music with no meter, the church modes as scale choices, a band of one
  line or of voices alone, and no drums.
- WIZ-54 **Jamming: a song interpreted and stretched out**: jam music not as a genre or a set of sounds but as a way of
  interpreting a song, stretching it out in interesting ways. To be discussed further. Agreed in principle: something a
  song of any rock or blues subgenre can do, a long section on one or two chords with rising Energy and the lead passing
  between players, of two kinds, inside the song (the song's chords, quiet to a peak) and outside it (a new groove in a
  mode, a change of key, a return); jams can be long. The "southern epic" ending, a jump in tempo and a long outro, goes
  with it. The notes are `.claude/notes/music_theory/genres/JAM.md`.

## More Wizard Ideas

- WIZ-49 **The wizard's modes: Song, Chord Jam and charts**: the wizard opens on a choice of mode, the modes sharing as many
  panels and as much of the engine as they can; to discuss before anything is built. 1. Song: the song wizard. 2. Chord
  Jam: open-source chord progressions brought in, some as long as 64 bars; the person chooses the accompaniment, and the
  wizard makes a song of the progression. 3. A chord-chart app's charts: a chart holds chords and a form rather than
  notes, so its chords are broken into scenes by the chart's sections and repeats, prompting where the chart leaves it
  unclear, and accompaniment is added as Chord Jam does. Claude may need to download a sample file to see the format.
  Where the corpus is installed and browsing it, not with a file picker but a browser built for it, with what a user may
  download settled first by each source's terms.
