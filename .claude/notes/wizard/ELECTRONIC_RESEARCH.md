# The song wizard without a band: electronic music

A review of the agreed design (`.claude/planning/WIZARD_DESIGNS.md`, the drawings under WIZ-59 in
`.claude/features/WIZARD_IDEAS.md`) against four kinds of electronic music: minimal techno, big beat, trance and
house. Nothing in the repository was changed. Every statement about what llamatron's generators, scenes and built-in
synths can do was read in `docs/` and in the design files; nothing was run, played or measured, so each such
statement is "read, not run".

Every label, field name, section word, layer name, picker entry and value in the drawings is a plain description
waiting for the user's names. That includes the middle tab, drawn here as "Layers", the section words "groove",
"build", "drop" and "breakdown", the field names "Moving", "Changes every", "Key lift", "Enters", "Moves by" and
"Runs", and every sound description. No tune or riff of any existing work is used; the few notes drawn are made up
for this report.

## 1. The short answer

The design holds for music without a band, and most of it holds better than it does for a band, because a dance
track is nothing but a chart: a schedule of who is in, how open each sound is, and what happens at each boundary.
Six things must be added or bent, each a numbered proposal in section 8:

1. A section needs one more fact than Energy: which sound is moving in it, and which way (P3).
2. A sweep that lasts 16 or 32 bars cannot live in a one-bar pattern; it needs a home (P10).
3. Loop music needs a section kind that is neither a build nor a drop, where the groove simply runs (P1).
4. A layer needs an entry order and a "kept for the drop" mark in place of a player's type (P5, P6).
5. The main idea of a loop is a rhythm and a way of changing, not a contour; its panel needs other choices (P8).
6. Several checks and two rules of the design are written for songs and must be read by form family (P13, and
   section 7).

What stays exactly as designed: the three things kept apart (choices, chart, performance); one chart every part
reads; the order the chart is written in; one main idea written first and heard early; Energy with a direction;
at most two things added at a boundary; a join at every boundary, never the same twice running; states that are
different things to play; sources under one seed; the five tabs in their order; only the Genre tab required.

## 2. How the model adapts

### 2.1 The same model in other words

| The design says | In electronic music it is | Written into llamatron as (read, not run) |
| --- | --- | --- |
| a player | a layer: one sound with one job (the pulse, the backbeat, the top, the low line, the figure, the bed, an event) | one track, one built-in instrument |
| a band's size | how many layers the track owns in all: 5 or 6 in minimal techno, 8 to 10 in trance | the count of tracks |
| a player's states (out, light, medium, strong, full) | out, muffled, half open, open; for drums: out, plain, accented, with its open or ride partner | a pattern for each written state, and the position of a filter |
| a player's type | nothing: a machine has no character. Its place is taken by the layer's entry order and by what moves it (P5) | no Musician (WIZ-40.14) |
| a section | a span of 8, 16 or 32 bars in which the set of layers does not change | one scene, a looped pattern for each layer, Repeat where bars repeat exactly (WIZ-40.2) |
| the form | the schedule: which layer enters or leaves at which section (WIZ-2.1) | the Arrange grid, a clip or no clip |
| Energy | the count of layers weighted by size, plus how open the moving sound is, plus open hats; loudness hardly moves (WIZ-47.2) | clips present; a controller sweep; the scene's Velocity left at 100% |
| Energy's direction | automation: rising is a filter opening or a roll doubling across the section; falling is a filter closing or an echo dying | a controller row with Slide; the scene's Density ramp for a roll that thickens |
| a join | a production move: a layer in or out, the kick out for the last bar, a roll and riser, a bar without drums, a beat of silence, a filter slammed shut | the last-bar pattern of WIZ-40.8; a riser clip on its own track |
| the hook | a loop: a rhythm, a sound, and the way that sound changes | one short pattern, exact every time |
| a chorus | the drop: the section where the main idea is heard whole, open, over the full groove | the fullest scenes |
| a bridge | the breakdown: once, the opposite texture, harmony heard clearly, sets up the peak | scenes with no drum clips |
| verse 1 the sparsest | the intro and first groove hold layers back; the main idea is heard early but muffled | the main idea's pattern from bar 1 with the filter closed |
| the lifted last chorus | the last drop adds one or two layers kept back for it | one or two more clips |

### 2.2 Blocks

Dance music counts in blocks of 8 bars, and a listener and a person mixing both feel a change that misses a block
boundary as a mistake. The rule the plan needs is narrow: every section is 8, 16 or 32 bars (64 in extended minimal
techno); a layer enters or leaves only at a section's first bar; and inside a section of 16 or more, one small
marker falls at each 8 bars (a missing kick on the last beat, one extra clap, a short hat roll, an echo throw). A
section that would need a layer to enter partway is two sections. That keeps WIZ-40.2 true (a scene is a section)
and makes the Form tab's chart the schedule itself.

How often something must change differs by genre, and it is the single most audible difference between them. A
field for it is proposed as P2, "Changes every": minimal techno 16 or 32 bars, house and trance 8, big beat 8 and
sometimes 4.

### 2.3 Builds, breakdowns, drops, risers and sweeps

- A build is a section whose only job is its direction. It is 8 bars (16 in extended trance), Energy rising. It is
  written from a fixed kit of moves, of which the subgenre picks two or three: a roll on the snare or clap that
  doubles (quarters for 4 bars, eighths for 2, sixteenths for 1, thirty-seconds for the last half bar); a riser, one
  held noise or tone whose pitch or brightness climbs; the kick taken out for the last 1, 2 or 4 bars; the main
  idea shortened (8 bars, then its last 2, then its last half bar, repeated); the moving sound opening. The last
  beat or bar is empty or nearly so.
- A breakdown removes the floor: the kick always, the bass nearly always. What remains is what the genre wants heard:
  the chords held (trance), the stab and a voice-like figure (house), the riff alone (big beat), or everything but
  the kick (minimal techno, where 8 bars is already long).
- A drop is the first bar after a build: everything that played before the breakdown returns at once, with one or
  two layers the plan kept back. Its first beat carries the kick, the bass's root and a noise burst standing for a
  crash. Nothing else may enter for 8 bars, or the arrival is blurred.
- A sweep is a controller moving one sound's brightness across a whole section. It is never reset inside the
  section, and never both opening and closing within 8 bars (SONG_STRUCTURE, "Intros of a Listening Demo").
- A riser is an event layer of its own: one long note, its filter or pitch climbing, cut dead at the drop.

### 2.4 Automation as Energy

For a band, Energy becomes Size and Busy (WIZ-47.2). For these genres Busy hardly moves and loudness hardly moves,
so Size has to be split in two: how many layers play, and how open the moving sound is. A section at Energy 6 can
be six layers with the stab muffled, or five layers with the stab open; they feel alike in level and differ in
color. The plan chooses by the subgenre: minimal techno spends openness first and layers last; house spends layers
first; trance spends both at the drop and little before it. The direction of a section (rising, falling) is the
sweep. Nothing new is shown for this but the section's "Moving" field (P3).

Written, as the documents describe the tools: the instrument's Mod Matrix takes one slot reading a MIDI CC into the
filter's Cutoff; the track sends that CC from a pattern's CC row, with Slide lit so that the value ramps between two
steps. The difficulty is in P10: the looped figure is one bar long and the ramp is 32.

### 2.5 The intro and outro made for mixing

A person mixing two records needs 16 or 32 bars at each end with a steady kick, no bass and no chords, so that two
tracks can overlap without two bass lines or two keys clashing, and with a marker every 8 bars to count by. The
design (WIZ-57.5) sets a dance intro at 8 bars "since nobody mixes into a song made to be heard". That is right as
a default for a tracker's song, and it should not be the only choice: the Length field already has three values,
and for the dance family "extended" should mean exactly this (P4): 32 bars of drums in, the main idea first heard
muffled from bar 17, and 32 bars out with bass and harmony gone for the last 16. "Single" keeps a 16-bar intro
that holds the main idea, muffled, from bar 1. "Short" starts at the first groove with a 4-bar pickup.

### 2.6 What the hook is

| Genre | The main idea | What repeats exactly | What changes | Where it is first heard | Where it is whole |
| --- | --- | --- | --- | --- | --- |
| Minimal techno | a one-bar figure on one chord or one or two pitches | every note, for the whole track | brightness, note length, echo, over 32 bars | bar 33 or so, muffled | the last long groove |
| House | the rhythm of a chord stab over two bars, or the bass line | the rhythm; the chords under it | brightness, and the ending of bar 2 | bar 1, muffled | the drop |
| Trance | an 8-bar tune in long notes, and a sixteenth-note chord figure whose top notes trace it | the tune, note for note | which layer carries it: hidden in the figure, then alone, then over everything | bar 1, hidden in the figure | the breakdown alone, then the drop |
| Big beat | a low riff of one or two bars, driven hard, and beside it a short shouted figure of two or three notes | both, exactly | where each plays, its octave, how hard it is driven | bar 1, muffled, alone | the drops |

This fits WIZ-28.1 (one main idea, written first) and WIZ-2.3 with one addition: in three of the four the idea
has two faces heard at different times (muffled and open; hidden and alone). That is a state of the layer, not a
second idea, and the checks must count it so (P13).

### 2.7 How a track stays memorable rather than a loop

A loop is forgettable when nothing is withheld. The craft, in order of weight:

1. Withhold and reveal. The main idea is heard early and incomplete (muffled, or without its bass, or as a rhythm
   with no chords), and is heard whole only once the track has earned it. The reveal is the event a listener
   remembers. WIZ-57.8 ("the first pass may hold something back") is the same thought for songs.
2. One thing at a time. At each block exactly one thing a listener can name changes. Two is allowed at a drop.
   Nothing changing for more than the genre's span sounds stuck; three things changing sounds like a new track.
3. Something is always moving slowly. One sound's brightness is in motion somewhere in almost every section.
4. Absence. The kick's 8 bars away are worth more than any added layer. Every track takes the floor away at least
   once, and the design's one silence (WIZ-56.10) belongs in the last beat before the biggest drop.
5. Interlock. Each layer leaves the steps the others use: the bass between the kicks, the stab off the beat, the
   hats' accents where the stab is silent. A loop built this way is heard as one machine, and its composite rhythm
   is the hook as much as any one part.
6. One odd detail, exactly one (WIZ-28.5 says this of a sung hook; it is as true of a loop): one hit that is early,
   one note outside the chord, one step that slides.
7. A second drop that is not the first: the same main idea with one or two things added and kept (WIZ-47.9): a
   doubling an octave up, the open hat, a counter-line.

### 2.8 Tab by tab

| Tab | Stays | Changes for the electronic family |
| --- | --- | --- |
| Genre | every field and its place | "Instrumental" is absent (no singer to remove). Tempo's range is narrow and matters more. Length's three values mean a listening edit, a full track, and a track with mixing ends (P4). Key favors where the bass sounds best (P12). |
| Form | Arc, Contrast, Starts with, The middle, Ends with; the chart as the list; a section's Kind, Bars, Energy, Enters with, Chords, In front, Who plays | Section kinds are intro, groove, build, drop, breakdown, outro (P1). Two song fields are added: "Changes every" (P2) and "Key lift" (P11). "Answered by" gives its row to "Moving" (P3). The middle's choices are none, the kick out for 8 bars, one breakdown, two breakdowns, a long breakdown. The pickers for Starts with, Ends with and Enters with hold the genre's own moves (WIZ-58.1, last item). |
| Band | a list with the whole first, then a row each; Plays, Job, Sound | It is a tab of layers. Type goes; "Enters" (the entry order, and "kept for the drop") and "Moves by" take its rows (P5). Each drum is a layer of its own, since each enters alone; only a looped drum break is one row with a Kit. Performance sits at "tight" and is rarely touched. "Played by" gains a third value for a drum break (P7). |
| Composition | Chords, Main idea, a panel a melody, Listen, Another Take, Edit Notes | Chords is often one chord or a two-chord vamp, plus the breakdown's own chords. The main idea's five steering choices change to suit a loop (P8). A loop's picture is a row of steps, a tune's a piano roll. Panels: bass line, and the genre's own (hat pattern, chop, breakdown tune, drum break). |
| Apply | the summary, Apply as one undo step | The summary's best form is the schedule itself, a row a layer (P9). |

## 3. The screens

All at 80x24, in the frame of the drawings under WIZ-59. The middle tab's label is longer by two cells than "Band",
so the tab row is two cells wider; nothing else in the frame moves.

Fit findings met while drawing, which hold for the existing drawings too:

- F1. On the Genre tab the left column's values have 26 cells. "bittersweet (from subgenre) ▾" needs 29 and runs
  into the Tempo label. Mood's four values with their origin need 29 cells, or the origin a shorter form.
- F2. On the Form tab a panel value has 34 cells. Of the Arc picker's entries only "rising in steps", "level" and
  "one long climb" fit with " (from subgenre) ▾" after them; "build and drop, twice (from subgenre) ▾" needs 39.
  The arcs here are drawn with shorter descriptions for that reason alone.
- F3. The chart's name column has 8 cells. "breakdown" needs 9, and a second one 11. The list is drawn with
  "break-1"; the Kind field says "breakdown" in full. In big beat, where "break" also means the drummer's loop,
  the section of drums alone is drawn "drums".
- F4. The chart's Energy bar has 8 cells for a value from 1 to 10 (WIZ-47.1); the drawings fill four fifths of
  the value, rounded, as the existing ones appear to.
- F5. A track of this family at "extended" has 10 to 14 sections; the list shows 9, so it scrolls (SP5).
- F6. The list of layers follows the user's track order (chords, lead, bass, drums last); a producer thinks of
  drums first, and the entry order is carried by the "Enters" field instead.

### 3.1 Minimal techno

A made-up track: A minor at 130, one chord, six layers, seven sections, 136 bars, 4:11.

The Genre tab:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
│       └──────┴────────┴─────────────┴───────┴────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre          Electronic ▾              Tempo          130 (125 to 135)   │
│   Subgenre       minimal techno ▾          Length         single ▾  4:11     │
│   Kind of song   any (from subgenre) ▾     Name           song-1             │
│   Mood           dark (from subgenre) ▾                                      │
│   Scale          Minor (from mood)                                           │
│   Key            A ▾                                                         │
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

The Form tab on the song as a whole. The chart climbs in small steps and never jumps: this genre's contrast is low on purpose.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ███░░░░░  │ ▶ Arc            layer by layer (from subgenre) ▾  │
│   groove-2 16 ████░░░░  │   Contrast       ███░░░░░░░  3  (from subgenre)    │
│   groove-3 32 █████░░░  │   Starts with    drums alone (from subgenre) ▾     │
│   break-1   8 ███░░░░░  │   The middle     kick out, 8 bars ▾                │
│   groove-4 32 ██████░░  │   Ends with      layers out (from subgenre) ▾      │
│   outro    16 ██░░░░░░  │   Changes every  16 bars (from subgenre) ▾         │
│   + (New)               │   Key lift       none (from subgenre) ▾            │
│                         │   7 sections, 136 bars, 4:11                       │
│                         │   the peak: groove-4                               │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, a long groove whose only event is one sound opening:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ GROOVE-3                                           │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ███░░░░░  │ ▶ Kind           groove ▾                          │
│   groove-2 16 ████░░░░  │   Bars           32                                │
│ ▶ groove-3 32 █████░░░  │   Energy         █████░░░  6 rising (from arc)     │
│   break-1   8 ███░░░░░  │   Enters with    a layer in (from energy) ▾        │
│   groove-4 32 ██████░░  │   Chords         one chord, the song's ▾           │
│   outro    16 ██░░░░░░  │   In front       stab (from subgenre) ▾            │
│   + (New)               │   Moving         stab, opening (from energy) ▾     │
│                         │   + Who plays    (set)                             │
│                         │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The middle tab on the layers as a whole:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┘        └─────────────┴───────┴────────────────────────────────┐
│ ▶ Layers                │ THE LAYERS                                         │
│   stab                  │                                                    │
│   bass                  │ ▶ Size           stripped (from subgenre) ▾        │
│   kick                  │   Performance    ░░░░░░░░░░  tight (from subgenre) │
│   clap                  │   Sounds         built-in synths ▾                 │
│   hats                  │   Drums by       a machine (from subgenre) ▾       │
│   perc                  │                                                    │
│   + (New)               │   6 layers: the figure, the low line, the pulse,   │
│                         │   the backbeat, the top, a color                   │
│                         │                                                    │
│                         │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Composition tab on the main idea. The picture is one bar of sixteen steps; the figure never changes its notes, so the panel's last choice is what changes instead.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┘             └───────┴────────────────────────────────┐
│   Chords                │ MAIN IDEA                                          │
│ ▶ Main idea             │                                                    │
│   bass line             │ ▶ Kind           a one-bar figure (from subgenre) ▾│
│   hat pattern           │   Carried by     stab (from layers) ▾              │
│                         │   Runs           16 steps ▾                        │
│                         │   Hits           ███░░░  5                         │
│                         │   Pitches        one chord, never moved ▾          │
│                         │   Moves by       brightness, over 32 bars ▾        │
│                         │   Am │■··■··■···■·■···│                            │
│                         │       1   2   3   4                                │
│                         │   L Listen   B With Layers   T Another Take        │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
  PgUp  back   PgDn  next   Tab  to tabs
```

The Apply tab, with the schedule as its summary (P9). A cell is 8 bars: `█` open, `▓` half open, `▒` muffled, `·` out.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┴─────────────┘       └────────────────────────────────┐
│ APPLY                                                                        │
│                                                                              │
│   Song      song-1                Genre    Electronic, minimal techno        │
│   Key       A Minor               Tempo    130      Length   4:11            │
│   Form      intro groove groove groove breakdown groove outro                │
│   stab   │··│··│▒▒│▓▓▓▓│▓│████│··│  a short, dark chord                      │
│   bass   │··│██│██│████│█│████│··│  a round low tone                         │
│   kick   │██│██│██│████│·│████│██│  a short, deep kick                       │
│   clap   │··│··│··│████│·│████│··│  a dry clap                               │
│   hats   │▒▒│▒▒│██│████│█│████│██│  ticking hats                             │
│   perc   │··│··│··│····│·│████│██│  a rim click                              │
│   [ Apply ]   writes the song as one undo step, then shows Arrange           │
│ PgUp < Back                                                                  │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  apply   PgUp  back   Tab  to tabs
```

### 3.2 Big beat

A made-up track: E blues at 126, led by a riff, seven layers, nine sections, 120 bars, 3:49.

The Genre tab:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
│       └──────┴────────┴─────────────┴───────┴────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre          Electronic ▾              Tempo          126 (110 to 140)   │
│   Subgenre       big beat ▾                Length         single ▾  3:49     │
│   Kind of song   led by a riff ▾           Name           song-1             │
│   Mood           tense (from subgenre) ▾                                     │
│   Scale          Blues (from mood)                                           │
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

The Form tab on the song as a whole. The chart is the jagged one of the four: hard cuts down and slams up.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro     8 ██░░░░░░  │                                                    │
│   groove-1 16 █████░░░  │ ▶ Arc            two drops (from subgenre) ▾       │
│   drop-1   16 ██████░░  │   Contrast       ███████░░░  7  (from subgenre)    │
│   break-1   8 ██░░░░░░  │   Starts with    riff, muffled (from subgenre) ▾   │
│   build     8 █████░░░  │   The middle     one breakdown (from subgenre) ▾   │
│   drop-2   32 ███████░  │   Ends with      a hard stop (from subgenre) ▾     │
│   drums     8 ████░░░░  │   Changes every  8 bars (from subgenre) ▾          │
│   drop-3   16 ████████  │   Key lift       none (from subgenre) ▾            │
│   outro     8 ███░░░░░  │   9 sections, 120 bars, 3:49                       │
│   + (New)               │   the peak: drop-3                                 │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, the second drop:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ DROP-2                                             │
│   intro     8 ██░░░░░░  │                                                    │
│   groove-1 16 █████░░░  │ ▶ Kind           drop ▾                            │
│   drop-1   16 ██████░░  │   Bars           32                                │
│   break-1   8 ██░░░░░░  │   Energy         ███████░  9 level (from arc)      │
│   build     8 █████░░░  │   Enters with    a beat of silence (from energy) ▾ │
│ ▶ drop-2   32 ███████░  │   Chords         the riff's own ▾                  │
│   drums     8 ████░░░░  │   In front       riff (from subgenre) ▾            │
│   drop-3   16 ████████  │   Moving         acid, opening (from energy) ▾     │
│   outro     8 ███░░░░░  │   + Who plays    (set)                             │
│   + (New)               │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The middle tab on the drum break, the one layer here that is a person's playing, frozen and looped:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┘        └─────────────┴───────┴────────────────────────────────┐
│   Layers                │ BREAK                                              │
│   stab                  │                                                    │
│   riff                  │ ▶ Plays          ▣                                 │
│   acid                  │   Job            the time (from subgenre) ▾        │
│   chop                  │   Played by      a person, looped (from subgenre) ▾│
│   bass                  │   Sound          a dry, heavy kit (from layers) ▾  │
│ ▶ break                 │   Kit            3 pieces (from subgenre) ▾        │
│   siren                 │   Enters         second (from subgenre) ▾          │
│   + (New)               │                                                    │
│                         │   two bars with ghost notes, repeated exactly      │
│                         │   re-cut for fills: 3, drawn from the seed         │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Composition tab on the main idea, a two-bar riff on three pitches, with the second idea named:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┘             └───────┴────────────────────────────────┐
│   Chords                │ MAIN IDEA                                          │
│ ▶ Main idea             │                                                    │
│   bass line             │ ▶ Kind           a riff (from subgenre) ▾          │
│   chop                  │   Carried by     riff (from layers) ▾              │
│   acid line             │   Runs           2 bars ▾                          │
│   drum break            │   Second idea    a shouted chop, 2 notes ▾         │
│                         │   A2 │        ■■      │          ■■    │           │
│                         │   G2 │      ■■   ■    │      ■■      ■ │           │
│                         │   E2 │■■ ■        ■■  │■■ ■            │           │
│                         │       1   2   3   4    1   2   3   4               │
│                         │   L Listen   B With Layers   T Another Take        │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
  PgUp  back   PgDn  next   Tab  to tabs
```

### 3.3 Trance

A made-up track: A minor at 138, eight layers, eight sections, 136 bars, 3:57.

The Genre tab:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
│       └──────┴────────┴─────────────┴───────┴────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre          Electronic ▾              Tempo          138 (132 to 142)   │
│   Subgenre       trance ▾                  Length         single ▾  3:57     │
│   Kind of song   any (from subgenre) ▾     Name           song-1             │
│   Mood           dark (from subgenre) ▾                                      │
│   Scale          Minor (from mood)                                           │
│   Key            A ▾                                                         │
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

The Form tab on the song as a whole. The chart shows the genre's shape at a glance: a long valley and the highest wall after it.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ████░░░░  │ ▶ Arc            long breakdown (from subgenre) ▾  │
│   groove-2 16 █████░░░  │   Contrast       ████████░░  8  (from subgenre)    │
│   break-1  16 ██░░░░░░  │   Starts with    figure, muffled (from subgenre) ▾ │
│   break-2  16 ██░░░░░░  │   The middle     a long breakdown (from subgenre) ▾│
│   build     8 █████░░░  │   Ends with      layers out (from subgenre) ▾      │
│   drop-1   32 ████████  │   Changes every  8 bars (from subgenre) ▾          │
│   outro    16 ██░░░░░░  │   Key lift       none (from subgenre) ▾            │
│   + (New)               │   8 sections, 136 bars, 3:57                       │
│                         │   the peak: drop-1                                 │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, the second half of the breakdown, where the tune is first heard alone:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ BREAK-2                                            │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ████░░░░  │ ▶ Kind           breakdown ▾                       │
│   groove-2 16 █████░░░  │   Bars           16                                │
│   break-1  16 ██░░░░░░  │   Energy         ██░░░░░░  3 rising (from arc)     │
│ ▶ break-2  16 ██░░░░░░  │   Enters with    the tune alone (from energy) ▾    │
│   build     8 █████░░░  │   Chords         the song's, 2 bars each ▾         │
│   drop-1   32 ████████  │   In front       lead (from subgenre) ▾            │
│   outro    16 ██░░░░░░  │   Moving         arp, opening (from energy) ▾      │
│   + (New)               │   + Who plays    (set)                             │
│                         │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The middle tab on one layer, the sixteenth-note chord figure:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┘        └─────────────┴───────┴────────────────────────────────┐
│   Layers                │ ARP                                                │
│   pad                   │                                                    │
│ ▶ arp                   │ ▶ Plays          ▣                                 │
│   lead                  │   Job            the figure (from subgenre) ▾      │
│   bass                  │   Pattern        sixteenths, the tune on top ▾     │
│   kick                  │   Sound          a bright pluck (from layers) ▾    │
│   clap                  │   Enters         first, muffled (from subgenre) ▾  │
│   hats                  │   Moves by       brightness, note length ▾         │
│   riser                 │                                                    │
│   + (New)               │   states: out, muffled, half open, open            │
│                         │   follows the chords; its top notes are the tune's │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Composition tab on the main idea. This one is a tune, so the design's own choices (shape, reach, ending) all apply; its picture is on the "breakdown tune" row, as a melody's is.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┘             └───────┴────────────────────────────────┐
│   Chords                │ MAIN IDEA                                          │
│ ▶ Main idea             │                                                    │
│   breakdown tune        │ ▶ Kind           a slow tune (from subgenre) ▾     │
│   chord figure          │   Carried by     lead (from layers) ▾              │
│   bass line             │   Also in        the arp's top notes ▾             │
│                         │   Runs           8 bars ▾                          │
│                         │   Shape          rises late, then falls ▾          │
│                         │   Reaches        a seventh above home ▾            │
│                         │   Ends           hanging ▾                         │
│                         │   held in: breakdown tune, bars 1 to 8             │
│                         │   L Listen   B With Layers   T Another Take        │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
  PgUp  back   PgDn  next   Tab  to tabs
```

### 3.4 House

A made-up track: D Dorian at 124, led by a chord stab, eight layers, seven sections, 120 bars, 3:52. The Mood is drawn as a person's choice, because of F1.

The Genre tab:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
│       └──────┴────────┴─────────────┴───────┴────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre          Electronic ▾              Tempo          124 (118 to 128)   │
│   Subgenre       house ▾                   Length         single ▾  3:52     │
│   Kind of song   led by a chord stab ▾     Name           song-1             │
│   Mood           bittersweet ▾                                               │
│   Scale          Dorian (from mood)                                          │
│   Key            D ▾                                                         │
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

The Form tab on the song as a whole:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ████░░░░  │ ▶ Arc            build and drop (from subgenre) ▾  │
│   groove-2 16 █████░░░  │   Contrast       ██████░░░░  6  (from subgenre)    │
│   break-1  16 ██░░░░░░  │   Starts with    stab, muffled (from subgenre) ▾   │
│   build     8 ████░░░░  │   The middle     one breakdown (from subgenre) ▾   │
│   drop-1   32 ███████░  │   Ends with      layers out (from subgenre) ▾      │
│   outro    16 ██░░░░░░  │   Changes every  8 bars (from subgenre) ▾          │
│   + (New)               │   Key lift       none (from subgenre) ▾            │
│                         │   7 sections, 120 bars, 3:52                       │
│                         │   the peak: drop-1                                 │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, the breakdown:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ BREAK-1                                            │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ████░░░░  │ ▶ Kind           breakdown ▾                       │
│   groove-2 16 █████░░░  │   Bars           16                                │
│ ▶ break-1  16 ██░░░░░░  │   Energy         ██░░░░░░  3 level (from arc)      │
│   build     8 ████░░░░  │   Enters with    kick and bass out (from energy) ▾ │
│   drop-1   32 ███████░  │   Chords         its own: Dm7 G7 Em7 Am7 ▾         │
│   outro    16 ██░░░░░░  │   In front       chop (from subgenre) ▾            │
│   + (New)               │   Moving         stab, muffled (from energy) ▾     │
│                         │   + Who plays    (set)                             │
│                         │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The same section with Who plays opened; the switches are the schedule's column for this section:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ BREAK-1                                            │
│   intro    16 ██░░░░░░  │                                                    │
│   groove-1 16 ████░░░░  │   Chords         its own: Dm7 G7 Em7 Am7 ▾         │
│   groove-2 16 █████░░░  │   In front       chop (from subgenre) ▾            │
│ ▶ break-1  16 ██░░░░░░  │   Moving         stab, muffled (from energy) ▾     │
│   build     8 ████░░░░  │ ▶ - Who plays                                      │
│   drop-1   32 ███████░  │     pad          ▣      kick       □               │
│   outro    16 ██░░░░░░  │     stab         ▣      clap       □               │
│   + (New)               │     chop         ▣      hats       □               │
│                         │     bass         □      open hat   □               │
│                         │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   Space/ENTER  open or close   L  listen
  PgUp  back   PgDn  next   Tab  to tabs
```

The middle tab on one layer, the stab:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┘        └─────────────┴───────┴────────────────────────────────┐
│   Layers                │ STAB                                               │
│   pad                   │                                                    │
│ ▶ stab                  │ ▶ Plays          ▣                                 │
│   chop                  │   Job            the figure (from subgenre) ▾      │
│   bass                  │   Pattern        off-beat stabs (from subgenre) ▾  │
│   kick                  │   Sound          a warm chord (from layers) ▾      │
│   clap                  │   Enters         first, muffled (from subgenre) ▾  │
│   hats                  │   Moves by       brightness (from subgenre) ▾      │
│   open hat              │                                                    │
│   + (New)               │   states: out, muffled, half open, open            │
│                         │   variations: 2, and a marker every 8 bars         │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Composition tab on the main idea: two bars of sixteen steps, no hit on any kick, the second bar the same but for one hit moved.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┘             └───────┴────────────────────────────────┐
│   Chords                │ MAIN IDEA                                          │
│ ▶ Main idea             │                                                    │
│   bass line             │ ▶ Kind           a stab's rhythm (from subgenre) ▾ │
│   chop                  │   Carried by     stab (from layers) ▾              │
│   breakdown chords      │   Runs           2 bars ▾                          │
│                         │   Starts         off the beat ▾                    │
│                         │   Hits           ████░░  8                         │
│                         │   Moves by       brightness ▾                      │
│                         │      │···■··■···■···■·│···■··■····■··■·│           │
│                         │       1   2   3   4    1   2   3   4               │
│                         │   L Listen   B With Layers   T Another Take        │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
  PgUp  back   PgDn  next   Tab  to tabs
```

## 4. Arcs, and intros in several parts

### 4.1 How a track builds layer by layer

An intro in this family is not one section. It is two to four sections, each adding a layer, and the listener hears
the track being assembled. The order of entry is the genre's signature:

| Genre | Order of entry | What is held for the drop | What the breakdown keeps | How the drop returns |
| --- | --- | --- | --- | --- |
| Minimal techno | kick, hats, bass, the figure (muffled), clap, percussion | nothing; the last layer and the figure's full brightness arrive late | everything but the kick and clap, for 8 bars | the kick comes back on a first beat with no build at all |
| House | kick and hats with the stab muffled, then bass and clap, then the open hat, then the pad | the stab fully open, the pad under the groove | pad, stab, a voice-like chop; no drums, no bass | an 8-bar build, then everything |
| Trance | kick and hats with the figure muffled, bass and clap, pad | the tune, which is not heard alone until the breakdown, and not over drums until the drop | the pad, then the tune; 16 to 32 bars with no drums | a build with a roll and a riser, a beat of nothing, then everything under the tune |
| Big beat | the riff alone and muffled, then the drum break and bass together, then the stab | the acid line, the riff's octave doubling | the riff muffled and the chop, or the drums alone: both are used, at different places | a hard cut to silence for a beat, then everything; no long build is needed |

Minimal techno and house begin with drums because the groove is the subject. Trance begins with drums because the
tune is being saved. Big beat begins with the riff because it is a rock record made of loops, and the drums are
its entrance, not its floor. A plan that entered layers in one order for all four would make four tracks that
differ only in sounds.

### 4.2 How the plan decides which layer enters where

Read with WIZ-56.4, steps 2, 3 and 9; this is the electronic family's version of WIZ-21.10 and WIZ-47.8, and
proposal P6.

1. Each layer has, from the subgenre: an entry rank (first, second and so on); a weight (the kick and the bass
   weigh most, a hat least); and at most two layers carry a mark, "kept for the drop".
2. The arc gives each section an Energy. The subgenre's curves turn it into a weight of layers to reach and an
   openness of the moving sound.
3. Sections are walked in order. To rise, the next layer by rank enters, then another if the weight is still short,
   never more than two at one boundary (WIZ-47.8); what is still missing is spent as openness, or as the hats' next
   state. Marked layers are skipped until a drop.
4. The main idea's layer is forced in, muffled, by the section that holds second 30 (WIZ-57.5), whatever its rank;
   in trance its place is taken by the figure that hides the tune. Minimal techno is excepted by its subgenre: its
   figure may wait a minute, since the groove is its subject.
5. A breakdown does not walk: it sets the layers the subgenre's breakdown keeps, and nothing else.
6. A build keeps the breakdown's layers and adds only event layers (the roll, the riser) and the hats.
7. A drop restores every layer that played in the last full section before the breakdown, and adds the marked
   layers, one at the first drop and the other at the second where there are two.
8. The outro is the intro walked backward (WIZ-58.11), harmony and bass leaving first.
9. A reserve is kept: before the last drop, at least one layer and the moving sound's last step of openness are
   unspent. This is the family's form of velocity headroom (ARRANGING_ADVICE, item 10 of its summary).
10. Where the subgenre has the floor (WIZ-2.7), the kick and the bass leave and return in the same bar; where it
    does not (minimal techno here, where the bass stays through the kick's absence), they are scheduled apart.

Every step reads only choices and the chart, so a person's change to one section's Who plays moves nothing else.

### 4.3 The four arcs

The values are the same made-up tracks as the screens. Each is the "single" length; at "extended" each gains 16
bars of drums at the front, 16 at the end, and (but for minimal techno) a second, shorter breakdown and drop.

Minimal techno. A terrace: nothing ever falls far. The whole middle is one sound opening.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  2 level     bar   1: kick and soft closed hats alone
groove-1    16   ███░░░░░  4 level     bar  17: the bass enters
groove-2    16   ████░░░░  5 level     bar  33: the stab enters, muffled; the hats take their accents
groove-3    32   █████░░░  6 rising    bar  49: the clap enters; the stab opens slowly over all 32 bars
break-1      8   ███░░░░░  4 level     bar  81: the kick and clap leave for 8 bars; nothing else moves
groove-4    32   ██████░░  8 level     bar  89: the kick and clap return, the rim click enters, the stab is fully open
outro       16   ██░░░░░░  3 falling   bar 121: stab, bass and clap leave; the drums run out

136 bars at 130 = 4:11. A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

stab     │··│··│▒▒│▓▓▓▓│▓│████│··│
bass     │··│██│██│████│█│████│··│
kick     │██│██│██│████│·│████│██│
clap     │··│··│··│████│·│████│··│
hats     │▒▒│▒▒│██│████│█│████│██│
perc     │··│··│··│····│·│████│██│
Energy   │22│44│55│6666│4│8888│33│   (0 stands for 10)
```

Big beat. A saw: 8-bar cuts to almost nothing, and full weight a beat later. Sections are short and there are many.

```
section    bars  Energy                 what changes at its first bar
intro        8   ██░░░░░░  3 level     bar   1: the riff alone, muffled, with the chop
groove-1    16   █████░░░  6 level     bar   9: the drum break slams in with the bass; the riff half open
drop-1      16   ██████░░  8 level     bar  25: the riff fully open and driven, the stab on its accents
break-1      8   ██░░░░░░  3 level     bar  41: drums and bass cut dead; the riff muffled, the chop
build        8   █████░░░  6 rising    bar  49: a snare roll from the break, the siren, the acid line creeping open
drop-2      32   ███████░  9 level     bar  57: everything, with the acid line on top
drums        8   ████░░░░  5 level     bar  89: the drum break alone with the chop: 8 bars to breathe
drop-3      16   ████████ 10 level     bar  97: everything, the riff doubled an octave up; the peak
outro        8   ███░░░░░  4 falling   bar 113: riff and drums, then a hard stop on the first beat

120 bars at 126 = 3:49. A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

stab     │·│··│██│·│·│████│·│██│·│
riff     │▒│▓▓│██│▒│·│████│·│██│█│
acid     │·│··│··│·│▒│████│·│██│·│
chop     │█│··│··│█│█│····│█│██│·│
bass     │·│██│██│·│·│████│·│██│·│
break    │·│██│██│·│▓│████│█│██│█│
siren    │·│··│··│·│█│····│·│··│·│
Energy   │3│66│88│3│6│9999│5│00│4│   (0 stands for 10)
```

Trance. A valley and a wall: 32 bars without a drum, placed just before the middle, and the peak straight after it.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  3 level     bar   1: kick, hats and the chord figure, muffled
groove-1    16   ████░░░░  5 level     bar  17: the off-beat bass and the clap enter
groove-2    16   █████░░░  6 rising    bar  33: the pad enters; the chord figure opens to half
break-1     16   ██░░░░░░  2 level     bar  49: drums and bass leave; the four chords are heard held, two bars each
break-2     16   ██░░░░░░  3 rising    bar  65: the tune enters alone over the chords: the main idea revealed
build        8   █████░░░  6 rising    bar  81: the roll doubles, the riser climbs, the tune shortens to its last 2 bars
drop-1      32   ████████ 10 level     bar  89: everything at once under the tune; the peak
outro       16   ██░░░░░░  3 falling   bar 121: tune and pad leave; the figure closes; drums and bass run out

136 bars at 138 = 3:57. A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

pad      │··│··│██│██│██│█│████│··│
arp      │▒▒│▒▒│▓▓│▒▒│▓▓│▓│████│▒▒│
lead     │··│··│··│··│██│█│████│··│
bass     │··│██│██│··│··│·│████│██│
kick     │██│██│██│··│··│·│████│██│
clap     │··│██│██│··│··│▓│████│··│
hats     │██│██│██│··│··│·│████│██│
riser    │··│··│··│··│··│█│····│··│
Energy   │33│55│66│22│33│6│0000│33│   (0 stands for 10)
```

House. A slope, one dip, a plateau: the groove is established before anything is taken away, and the drop is long.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  3 level     bar   1: kick, hats and the stab's rhythm, muffled: the main idea from bar 1
groove-1    16   ████░░░░  5 level     bar  17: bass and clap enter
groove-2    16   █████░░░  6 rising    bar  33: the open hat enters; the stab opens to half
break-1     16   ██░░░░░░  3 level     bar  49: kick, bass and every drum leave; held chords, the chop, the stab muffled
build        8   ████░░░░  5 rising    bar  65: hats return, the clap rolls and doubles, the stab opens
drop-1      32   ███████░  9 level     bar  73: everything at once, the stab fully open for the first time
outro       16   ██░░░░░░  3 falling   bar 105: harmony and bass leave; drums alone to the end

120 bars at 124 = 3:52. A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

pad      │··│··│··│██│█│████│··│
stab     │▒▒│▒▒│▓▓│▒▒│▓│████│··│
chop     │··│··│··│██│█│████│··│
bass     │··│██│██│··│·│████│··│
kick     │██│██│██│··│·│████│██│
clap     │··│██│██│··│▓│████│██│
hats     │██│██│██│··│█│████│██│
open hat │··│··│██│··│·│████│··│
Energy   │33│55│66│33│5│9999│33│   (0 stands for 10)
```

### 4.4 How the four differ, in one table

| | Minimal techno | Big beat | Trance | House |
| --- | --- | --- | --- | --- |
| Tempo | 125 to 135 | 110 to 140 | 132 to 142 | 118 to 128 |
| Something changes every | 16 or 32 bars | 8 bars, sometimes 4 | 8 bars | 8 bars |
| Contrast (the step between sections) | low | high, sudden | highest, prepared | middle |
| Breakdown | the kick out for 8 bars | 8 bars, a hard cut | 16 to 32 bars (64 extended) | 16 bars |
| Build | none | 8 bars, or only a beat of silence | 8 or 16 bars, a roll and a riser | 8 bars, a roll and a filter |
| Peak | none to speak of; the last long groove | the last drop | the drop after the breakdown | the drop |
| Timing | on the grid | the drum break loose inside its two bars, everything else on the grid | on the grid | a light swing on the sixteenths |
| Loudness | flat, with accents | wide inside the drum break, flat elsewhere | flat | flat, the hats accented |

## 5. Emotion and memorability without a singer

### 5.1 Chords and their timing

- In the groove the harmony is implied and in the breakdown it is stated. Under drums a house or trance track can
  give its chords through one bass note a bar and a muffled figure; a listener senses a key and no more. In the
  breakdown the same chords are held as long notes, two bars each, with nothing in the way. Hearing a progression
  one has only half heard for a minute is the feeling people call lift. So the breakdown's chords are the song's
  chords at half the speed of change, and the plan must write the groove's version as the thinner one.
- The bass's return changes what the chords mean. A tune and pad heard alone over A minor, F, C and G sound
  suspended; the same bars with the roots under them sound certain. The drop needs no new notes.
- The last chord of the breakdown and build is the one that wants home most (the fourth chord of the loop, held
  through the build, or the major chord a fifth above home). WIZ-16.7 says no approach is written in loop music;
  that is right inside a groove and wrong at this one join in trance and in house (section 7, D3).
- A two-chord vamp is a full harmony for house and a one-chord track is a full harmony for techno (WIZ-16.1: "a
  verse of two chords is normal"). A third and fourth chord saved for the breakdown is a strong, cheap contrast.
- Chords made from one sampled chord move in parallel: every chord has the same shape, whatever the scale says,
  so a minor chord a step up is still minor. That out-of-scale sound is the color of older house, of techno stabs
  and of big beat. The Chords generator's AutoChord with a fixed quality does exactly this (read in
  `docs/generators/CHORDS.md`), and it is offered by the Composition tab's Chords panel as a kind of progression
  (P14).

### 5.2 Key and mode

About six dance tracks in ten are minor (HARMONY, "Measured: Chords by Genre"). What each mode gives here:

| Mode | Heard as | Belongs in |
| --- | --- | --- |
| natural minor, the loop i, bVI, bIII, bVII and its rotations | yearning, then triumphant when the loop is started from bVI, since three of its four chords are major | trance; anthem-like house |
| minor with the raised sixth, the vamp i to IV | warm, moving, never sad | house; any track with seventh and ninth chords |
| minor with a lowered second, one chord and the note a half step above home | menace, pressure | techno; dark big beat |
| the blues mixture over one chord or a riff | swagger | big beat |
| major, or major with the flat seventh | open, joyful, a piano's sound | piano-led house; a bright trance track by small share |

The Mood field already chooses the mode (WIZ-16.2). What the family adds is rotation: the same four chords
started from another one change the mood more than a change of mode does, so a bright mood in trance should pick
the rotation that starts away from home before it picks major.

### 5.3 Tension and release

Tension here is made of four things, and the chart's Tension value (WIZ-47.3) should rise with each: a sound
closing or opening without arriving; the floor missing; a roll doubling; the harmony held off home. Release is
their meeting on one first beat. Two cautions: tension that is not released (a build into a section no fuller
than the one before the breakdown) is the most common fault of a made track, so a drop must outweigh the last
groove by at least one layer and one step of openness; and minimal techno wants tension held level for minutes,
with no release at all, which is why its arc has no build.

### 5.4 The tune over the breakdown, and three kinds of hook

A trance tune (made up, 8 bars, a column a quarter note):

```
  G5 │                        ■■■     │
  E5 │■■■             ■■■        ■    │
  D5 │   ■       ■■■     ■        ■■■■│
  C5 │    ■■    ■         ■■ ■        │
  B4 │              ■■                │
  A4 │      ■■              ■         │
  G4 │        ■■                      │
      1   2   3   4   5   6   7   8
      Am  F   C   G   Am  F   C   G
```

What makes it this genre's: notes of half a bar and longer, each bar starting on a note of its chord; one rhythm
cell used in nearly every bar; bars 5 and 6 repeating bars 1 and 2, so that the peak in bar 7 is heard as a
departure; one leap, upward, into the peak, which is the highest note of the track and comes late; an ending that
hangs on the fourth note of the scale, a step under the note the tune began on, so that the eighth bar pulls into
the first again. It is the design's sung hook (WIZ-28.5, WIZ-28.13) stretched to four times the length and given
to a synth: the rules of contour, of the longest note and of the highest note carry over unchanged, and the
limits of length and of range do not. The sixteenth-note figure plays the same top notes over the chords, which
is how the tune is in the listener's ear before it is ever played.

| | Trance | House | Minimal techno | Big beat |
| --- | --- | --- | --- | --- |
| Length | 8 bars, sometimes 16 | 1 or 2 bars | 1 bar, or 3, 5 or 7 steps against 16 | 1 or 2 bars, and a second figure of half a bar |
| Pitches | 5 to 7, over more than an octave | 2 or 3, or the chords' own | 1 or 2, or one chord | 3 to 5, low, around home |
| What is remembered | the contour and the peak | the rhythm against the kick | the sound, and how it changed | the riff's attack and the shout |
| On the beat or off | on, long notes | off, short notes, an early last hit | interlocked with the hats | a strong first beat, syncopation after |
| Emotion comes from | the tune against slow chords | the chord's color and the swing | the groove, and patience | force, and the cuts |
| Ends | hanging, into its own start | unresolved, it simply loops | it has no end | on home, hard |

In minimal techno there is next to no melody, and a design that insists on one will make bad techno. Memorability
there is a timbre's journey (dark to bright to dark across the track), the composite rhythm of three or four
interlocked parts, the hats' accent pattern, which carries more feeling than anything else in the track, and one
event: the bar the kick returns. The Composition tab's main idea panel for it has no Shape, no Reaches and no
Ends, and the wizard should say nothing about that (WIZ-59.13).

### 5.5 Big beat's sampled feel, written as MIDI

The genre was made by cutting up recordings; llamatron has no samples, so the wizard writes what the cutting did:

- The drum break is a drummer's two bars: ghost notes on the snare, an uneven kick, hats that lean late, every
  stroke at its own loudness. It is written once with that looseness and then repeated exactly, because a loop of
  a recording is identical every time. This is the one place in the family where the notes are loose and the
  repeats are exact. A Timing generator's Rush and Drag rows hold a bar's leaning steps and repeat them each pass,
  which is the right tool (read in `docs/generators/TIMING.md`).
- Fills are re-cuts, not new playing: the same hits in another order. The bar restarted from its third beat; the
  snare hit repeated in sixteenths and then thirty-seconds; one beat looped four times; a beat of silence where a
  slice was left out. WIZ-26.12 (two or three fills of the player's own, recurring) fits unchanged.
- A sample played lower is also slower and darker; a riff or chop "pitched" down a fourth or an octave is written
  as the whole figure moved in parallel, out of the scale, with longer notes.
- The shouted figure is rhythm before pitch (WIZ-28.2): two or three syllables' worth of notes on one or two
  pitches, placed as speech would stress them, then silence. It is repeated, stuttered into a build (its first
  note alone, in eighths, then sixteenths), and cut off mid-figure at a breakdown.
- Grit is part of the notes' meaning: a Bitcrush and a Drive on the break and the riff (read in
  `docs/synths/EFFECTS.md`) stand for the old samplers' sound.

### 5.6 Avoiding tracks that sound machine-made and all alike

Two different faults. Machine-made in the bad sense is not exactness, which the style wants (WIZ-2.2); it is
changes with no reason behind them, or none at all.

- Never vary notes or timing at random to seem alive. Vary by plan: one named thing at each block.
- Give every layer an accent pattern. A row of equal sixteenths is dead; the same row with two loudnesses in a
  pattern of three against the bar's four is a groove (WIZ-26.8, WIZ-26.11).
- Write an A and a B of each drum bar and a marker (DRUM_MACHINES, "What the Step Sequencer Did to Rhythm"): B
  differs by one hit and plays as every fourth or eighth bar.
- Keep one sound moving, slowly, almost always.
- Make a drop differ from the drop before it.

All alike, from one track to the next, is a fault of the presets, and is prevented the way WIZ-28.6 prevents it
for hooks: every part is drawn from families that differ in kind, with shares. For this family the draws that must
exist, each with at least four members a subgenre: the kick bar (for the genres not on four beats); the hats'
accent pattern; the bass's way (BASS_LINES, "Dance Music Ways"); the stab's or figure's rhythm family; the order of
entry (two or three orders a subgenre, not one); the breakdown's kind; the build's kit of moves; the intro's shape;
which sound moves and by what. A subgenre whose every track enters kick, hats, bass, stab in that order with the
same build will sound like one track however the notes differ.

## 6. Key changes

A change of key is a strong device in a family whose harmony is thin, and it works only where the track has a tune
or a chord loop for the change to be heard on.

| Genre | A lift at the last drop | Other movement of the home note | Default |
| --- | --- | --- | --- |
| Trance | Helps, by small share and at "extended" length: after a second, short breakdown the last drop arrives a half step or a whole step up. The tune is the same tune, brighter, and the build's riser and the bar without drums cover the seam, so no pivot chord is needed. | The breakdown may sit on the relative major's side of the same loop. | none |
| House | Helps in the kinds led by chords and a piano-like sound, by small share: the same lift, a whole step, at the last drop. In the kinds led by a bass line or a one-chord stab it is only confusing. | The better lift is by mode: the breakdown's chords from the relative major (one scene's Scale), or a third and fourth chord that the groove never had. | none |
| Big beat | Hurts more often than not: the riff's weight depends on its lowest note. | The riff moved up a minor third or a fourth for 4 or 8 bars and back, in parallel, as a rock band would. That is a variation of the riff, not a change of key. | none |
| Minimal techno | Hurts. The track's whole argument is that nothing moves but the sound; a new key reads as a new record starting. | The figure moved up a fourth, a fifth or a minor third for one phrase and back (ELECTRONIC, "Changing the line in a track"), rarely. | none, and not offered |

How the wizard decides (P11):

1. One field on the Form tab's song panel, "Key lift": none; the last drop, a half step up; the last drop, a
   whole step up; the breakdown, in the relative major. The subgenre gives the default and the shares. In minimal
   techno and the one-chord kinds the field shows "none" and its picker holds nothing else.
2. A lift is placed only at a join that has a build and a gap in the drums, never straight in.
3. A lift is the track's one surprise (WIZ-56.10): a track with a lift has no added bar and no other odd event.
4. The lifted key must keep the bass's home note inside the range where a low note still has weight, about E1 to
   A1 for the root. If the lift would carry the root above it, the song's first key is drawn lower to make room,
   and the lift is never met by dropping the bass an octave at the drop, which takes away the weight the drop is
   for.
5. After a lift the outro has no harmony and no bass at all for its last 16 bars, since a person mixing out of the
   track is now in another key than the one the track started in.
6. Phrase transposition (a figure up a fourth for 4 bars and back) is not a key lift and is not in this field; it
   is one of the main idea's planned variations, by the subgenre's share.
7. Written as the design already says (WIZ-40.12): the scene's Scale on the last scenes; every pattern is in scale
   degrees and follows. Parallel chord stabs follow too, since their quality is fixed.

WIZ-55 holds "key changes for a longer song, asking the person about them" as an idea not yet designed, and
WIZ-1.27 leaves it there. This section is material for that idea, not a change to the agreed steps.

## 7. Where I disagree with the current design

- D1. WIZ-57.5, "a dance build is 8 bars, since nobody mixes into a song made to be heard". As a default, yes. As
  the only choice, no: the user's rule is full control, and the long ends are how this music is used. Length's
  "extended" should make them (P4).
- D2. WIZ-2.2 and WIZ-26.11 say timing is on the grid and loudness hardly changes in every electronic subgenre.
  True of the four-on-the-floor genres. False of every genre built on a drum break (big beat, drum and bass),
  where the break is loose and wide in loudness and is repeated exactly. Exact repetition is the rule; the grid is
  only one way of having it (P7).
- D3. WIZ-16.7, "no approach is written in loop music". True inside a groove. At the join from a breakdown or
  build into a drop, trance and chord-led house want the held chord that leads home. The rule should except that
  one join in the subgenres whose breakdown states the chords.
- D4. WIZ-40.14, "a filter's opening is a controller row of the pattern". The pattern that plays the figure is one
  or two bars long and loops; a ramp of 16 or 32 bars cannot be a row of it. This needs a decision before step 7
  (P10). The same item names Drift for a slow change; `docs/generators/DRIFT.md` says a drift "picks new amounts"
  at each trigger, and WIZ-56.9 forbids a generator that draws at play time, so whether Drift may be used at all
  must be settled by reading its code.
- D5. WIZ-47.6 and WIZ-60.2, one peak, at the last chorus, the last chorus the fullest. Minimal techno has no
  peak worth the name and must not be given one; two-drop forms have two near-equal peaks by design. The checks
  must take the peak from the arc and the form family (P13).
- D6. WIZ-59.4 fixes a section's fields, "Answered by" among them. In this family nothing answers (but in a few
  house kinds, where the stab answers the chop), and the fact a section most needs is which sound is moving (P3).
- D7. WIZ-21.4, the type of player as "the one choice a person makes about a player's character". A layer has
  none. The row should not be shown empty or filled with a made-up type; entry order and what moves the sound are
  the choices that matter (P5).
- D8. WIZ-16.11 picks a first key by what suits guitars or horns. This family has a reason of its own, the bass's
  weight (P12).
- D9. WIZ-57.1 gives the family five section words: intro, build, drop, breakdown, outro. A track of minimal
  techno, and the first minute of any house track, is none of them (P1).
- D10. WIZ-57.5 and WIZ-60.2 ask for the main idea within 30 seconds. Three of the four can meet it with a muffled
  statement. Minimal techno should not: its figure arriving at bar 33, a minute in, is the style, and the groove
  is what a listener is given first. The rule should be the subgenre's to relax.
- D11. Not a disagreement, a caution on WIZ-2.6: the built-in synths as documented have no reverb, no cymbal or
  crash among the drum machine's ten drums, and the engine of many stacked saws is planned, not built. Trance on
  the built engines will sound drier and thinner than the genre; it is the genre of the four most exposed by the
  sounds, and should be the last of them to be given a listening set.

## 8. Proposals

Each is a design change or addition, with a suggested ID. None is built or recorded anywhere.

1. P1 (WIZ-57.10). A sixth section kind for the dance family, drawn here as "groove": a full section where the loop
   runs, the layers hold, and at most one sound moves. It is the default kind for everything that is not an intro,
   a build, a drop, a breakdown or an outro, and the only middle kind minimal techno uses.
2. P2 (WIZ-57.11). A song field on the Form tab, drawn as "Changes every": 8, 16 or 32 bars, the subgenre's by
   default. It sets the shortest section the plan makes and how often a marker falls. Every section's Bars is a
   multiple of 8 in this family; a layer enters or leaves only at a section's first bar.
3. P3 (WIZ-59.20). In this family a section's "Answered by" row is replaced by a row drawn as "Moving": which
   layer's sound moves through the section and which way (opening, closing, held muffled, held open, none), marked
   as coming from the Energy until changed. "Answered by" stays in the subgenres that have answers.
4. P4 (WIZ-57.12). Length in the dance family: short starts at the first groove after a 4-bar pickup; single has
   a 16-bar intro that holds the main idea, muffled; extended has 32 bars of drums at each end for mixing, the
   last 16 with no bass and no harmony, and a second breakdown and drop. Starts with and Ends with show what
   Length chose and can be changed alone.
5. P5 (WIZ-59.21). The middle tab in this family lists layers. A layer's panel holds Plays, Job, Pattern (the
   part's way, from the subgenre's vocabulary), Sound, and two rows in place of Type: its place in the order of
   entry, with "kept for the drop" as a value, and what moves its sound (brightness, note length, echo, octave,
   nothing). Each drum is a layer. Whether the tab's label changes with the family, or one word serves both bands
   and layers, is the user's to name; the drawings show the first.
6. P6 (WIZ-2.8). The schedule's rules of section 4.2: rank, weight and the "kept for the drop" mark from the
   subgenre; at most two entries at a boundary; the main idea's layer in, muffled, by second 30 unless the
   subgenre relaxes it; a breakdown's layers set by the subgenre; a drop restoring the last full section plus a
   marked layer; the outro mirrored; a reserve of one layer and one step of openness before the last drop.
7. P7 (WIZ-26.14). A third way drums are played, beside a person and a machine: a person's two bars, loose and
   varied in loudness, repeated exactly, with fills made by re-cutting the same hits. It is the default of the
   subgenres built on a drum break.
8. P8 (WIZ-59.22). The main idea's steering choices by kind. A tune keeps the design's five. A loop has: how long
   it runs (a bar, two, or 3, 5, 7 or 12 steps against 16, WIZ-2.4); where it starts against the beat; how many
   hits; how many pitches (one chord never moved, one or two, the chords' own); and what moves it over the track.
   Its panel shows the loop as a row of steps. "Another take" keeps its three choices.
9. P9 (WIZ-59.23). The Apply tab's summary, in this family, is the schedule: a row a layer, a cell 8 bars, with
   block characters that only report (never the toggle marks), and each layer's sound after its row, as WIZ-2.6
   asks. It would be a new widget (DR5), nearest to the step grid; the Arrange grid cannot stand in for it because
   the song does not exist until Apply. The same picture would serve the middle tab's first row at 160x50.
10. P10 (WIZ-40.18). A home for long sweeps. Three candidates, to be proved in step 1 of the electronic work, in
    this order: (A) a second track for each moving layer, playing the same instrument, whose pattern holds only
    rests with a controller row and Slide, at a long step size, one pattern a section; (B) the section's clip
    listing a pattern as long as the section; (C) a ramp on the scene. A costs tracks and keeps the looped figure
    one bar long and editable, which matters most (WIZ-1.3); B makes a 512-step pattern a person will not want to
    edit; C does not exist for controllers today. I recommend A, if two tracks sharing one built-in instrument
    behave as the documents suggest (read, not run).
11. P11 (WIZ-55.1, or a new item under WIZ-16). The "Key lift" field and the seven rules of section 6.
12. P12 (WIZ-16.13). In this family the first key is drawn so that the bass's home note falls between about E1 and
    A1, and leaves room for a lift where one is chosen. Sounds dictate it, as guitars and horns do in WIZ-16.11.
13. P13 (WIZ-60.14). The checks by form family. For this family: every section's bars a multiple of 8; no layer
    entering or leaving inside a section; at most two entries at a boundary that is not a drop; a drop heavier by
    at least one layer and one step of openness than the last full section before its breakdown; the main idea's
    layer sounding by second 30 where the subgenre asks it; the kick absent for at least 8 bars somewhere; no bass
    note on a kick's step in the subgenres where they take turns; one sound moving in at least half the sections;
    identical bars expected and reported, not failed (WIZ-60.10 already excepts them); a muffled and an open state
    of one figure counted as one idea; and no peak asked of a level arc.
14. P14 (WIZ-16.14). Chords in this family, on the Composition tab: one chord; a two-chord vamp; a four-chord loop
    and its rotations; and one chord shape moved in parallel, out of the scale. A breakdown may have chords of its
    own, shown on its own line, at half the groove's rate of change.
15. P15 (WIZ-2.9). The pump, where a subgenre has it (the pad and bass dipping under each kick), written as a
    modulator in time with the beat moving the layer's level, not as shortened notes, if the built-in modulators'
    Sync offers a quarter note (read only as a heading in `docs/synths/LFOS.md`, not checked).
16. P16 (WIZ-58.12). The family's joins as picker entries of "Enters with", in the user's words once named. Rising:
    a layer in; the kick out for the last bar; a roll that doubles; a riser; the sound opening; a bar without
    drums; a beat of silence; straight in. Falling: drums and bass cut; the sound slammed shut; a layer out; an
    echo left ringing; straight in. The subgenre's list of what sounds wrong (WIZ-58.1): a roll and a riser in
    minimal techno; a long build in big beat; a tom fill anywhere.

## 9. Musical risks

- R1. Sameness is the largest risk, larger than in band genres. A track here is a schedule and four or five short
  patterns, so two tracks from one subgenre can differ in every note and still be heard as the same track. The
  families of section 5.6 are the cure, and they are a great deal of preset work.
- R2. The muffled main idea from bar 1 (P4, P6) meets the user's rule that the hook comes early, and it costs the
  reveal some of its force. In trance the tune itself must not be heard alone before the breakdown, only its
  outline in the figure, or the breakdown has nothing to give.
- R3. A rule of "one change at each block" made mechanical is itself a machine tell: a track that adds one layer
  every 8 bars like a staircase. The spans should be uneven on purpose (16, 16, 32, 8, 32), which the examples
  show and the plan should draw from the subgenre's shares.
- R4. Energy as one number understates a breakdown. The chart shows the trance breakdown as the lowest bar on the
  page, and it is the emotional center of the track. A person reading the chart may "fix" it by raising its
  Energy and bring the drums in. Tension would say what Energy cannot; it has no field (WIZ-47.3), and this family
  is where it will first be heard to need one.
- R5. A drop with every layer and an open filter can simply be too much sound on the built-in synths: a limiter
  holds the peaks (read in `docs/SYNTHS.md`), and a limited drop sounds smaller than the breakdown before it.
  Loudness must be planned backward from the drop, as WIZ-47.8 plans a chorus.
- R6. Minimal techno judged by the design's own standard of a song (a main idea, a peak, contrast between
  sections) fails, and the temptation will be to add a tune or a bigger drop. That makes it another genre. Its
  listening set should be judged for groove over two minutes, not for events.
- R7. A drum break written as MIDI on synthesized drums may never sound like a recording of a drummer, however
  right the notes. Big beat is the genre most at risk of sounding like an imitation; the riff and the cuts must
  carry it.
- R8. Parallel chords and a key lift both leave the scale. Together with a bass line written in the scale they can
  clash by a half step. A lift moves everything, and is safe; a parallel stab over a scale-bound bass needs the
  bass to hold the root while the stab moves.
- R9. A key lift in the last drop is easily heard as a cliché. The shares should be small, and the field's default
  none everywhere.
- R10. Swing on the sixteenths in house against a straight trance or techno preset is a small number with a large
  effect; set by ear only (WIZ-60.13), and never shown as a number (WIZ-59.12).
- R11. Figures of 3, 5 or 7 steps against 16 (WIZ-2.4) drift against the bar and so against the section's
  boundary: at a drop the figure may land anywhere. It must restart at every section's first bar.

## 10. Cost, stated apart

What these proposals would cost to build, apart from whether they are right. Sizes are judgments from reading the
design and the documents, not measurements.

| Item | Cost | Why |
| --- | --- | --- |
| The section kind "groove" and "Changes every" (P1, P2) | small | data in the form family; one field |
| "Moving" in a section (P3) | small on the page, middle underneath | it needs the sweep written (P10) |
| Length's meanings (P4) | small | three forms a subgenre |
| The layer's panel (P5) and the schedule's rules (P6) | middle | a second player model beside WIZ-21's states and types; it reuses states and "who is in" |
| The looped drum break (P7) | middle | a new vocabulary of breaks and re-cuts for each subgenre that has it |
| The loop's steering choices and step picture (P8) | middle | a second set of choices and a second picture on one panel |
| The schedule on the Apply tab (P9) | middle to large | a new widget with its own tests (DR5, T21); the page works without it |
| Long sweeps (P10) | unknown until proved | it rests on behavior of shared instruments and controller rows not yet run; the largest technical unknown of the family |
| Key lift (P11, P12) | small to middle | the scene's Scale already carries it; the rules of range and of the outro are checks |
| Checks by family (P13) | middle | about ten new checks; several existing ones made to read the family |
| Chords of the family (P14) | small | data, and one use of AutoChord |
| The pump (P15) | small if the modulator's Sync allows it, otherwise not available | no sidechain exists in the documents read |
| The joins (P16) | middle | the roll, the riser and the cut each written as patterns; a riser needs a noise sound and a track |
| Presets for four subgenres, each with families of four or more members (section 5.6) | large | the real cost of the family, and all of it is listening |
| Sounds | outside the wizard | no reverb, no crash or ride, no engine of many stacked saws built yet: trance and house will be judged partly on what the synths lack |

Time on the timing paths (PR8): more tracks (a sweep track for each moving layer, a riser, each drum alone) mean
more clips for the render and more voices for the synths at a drop. A trance drop on the documents' engines is
eight layers, one of them chords of several voices of three oscillators each. That should be measured against the
headroom before the subgenre's size is fixed.
