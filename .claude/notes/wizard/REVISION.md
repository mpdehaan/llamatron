# The Song Wizard's Design, Revised: Summary and Questions

This goes with `/tmp/claude/llamatron/wizard_plan/WIZARD_DESIGNS_revised.md`,
a full replacement for `.claude/planning/WIZARD_DESIGNS.md`. It merges the
agreed design, Claude's own answer and the four research reports (electronic,
variety, melody, classical). Nothing in the repository was changed. Every name
a person would see, in the design and in the drawings here, is a plain
description waiting for the user's name. Nothing here was run or played: every
statement about what llamatron's generators, scenes and synths do was read in
the documents and the design.

Contents: 1. Synopsis. 2. What changed. 3. Questions. 4. Which research
belongs in which notes file. 5. Additional drawings.

## 1. Synopsis

The revised design keeps one composer with one method and makes it serve three
families of music, each with its own words for the same chart: a band song
(players, sections, joins), a layered track (layers, blocks, production moves)
and a movement (instruments or voices, themes, cadences). All three write a
main idea first, plan Energy with a direction, draw from named sources under
one seed and use the same five tabs (WIZ-1.30).

- **Without a band (WIZ-2).** A dance track is nothing but a chart: a schedule
  of which layer is in, how open each sound is and what happens at each block.
  A layer has an entry rank, a weight, a sound that moves and a mark "kept for
  the drop" in place of a player's type. A sixth section kind, where the loop
  simply runs, is added. The schedule is written by eight rules. Minimal
  techno, house, trance and big beat are each written out (WIZ-2.16 to
  WIZ-2.19) and drawn in section 5.
- **Variety (WIZ-62).** Two songs of one subgenre must differ in class in two
  of melody, harmony, form and groove. Draws are spent in the order a listener
  notices. Every list of a subgenre has a floor counted as an effective
  number, so that a list of twenty with one favorite does not pass for
  variety. A test finds two songs whose bars match once fills are set aside:
  the system that only swaps fills, made a failure a program reports.
- **Research and data (WIZ-63).** Each subgenre gets a dossier under fourteen
  fixed headings, a review, data written list by list, a floor check, thirty
  songs through the population tests and a listening set, before the next
  begins. The retired style templates are rebuilt as new data, each old row
  entering as one entry of one list.
- **Moods (WIZ-64).** Eight moods, each a lean on mode, tempo, rate of chord
  change, register, density, articulation, rhythm, arc and ending, a third of
  the way along the kind's own window, so that mood moves more than the scale
  and none is walled off.
- **Hooks (WIZ-28.23 to WIZ-28.29).** The main idea is the pick of about a
  hundred candidates, rhythm first, scored on fifteen measures and then drawn
  from the top band so that songs do not share one hook. A ledger says where
  the hook returns and the one thing each return changes.
- **Verses (WIZ-28.30 to WIZ-28.32).** A verse has its own writer and is held
  to fourteen contrasts with its chorus, of tune, harmony and band, with a
  ceiling so that it stays one song.
- **Solos (WIZ-28.34 to WIZ-28.36, WIZ-55.1, WIZ-21.17).** A line of target
  notes, sentences made from a small pool of motifs by named operations, and a
  story of stages; long solos in waves; the band rising a step a stage.
- **Feeling (WIZ-28.37 to WIZ-28.39, WIZ-16.14, WIZ-47.12, WIZ-26.15).** Each
  line shaped in loudness and breath; one leaning note; a small budget of
  harmonic colors by mood; planned space; timing that moves only for a reason.
- **Arcs and intros (WIZ-47.13, WIZ-58.12 to WIZ-58.16).** The plan is made
  back from the peak, so that the best additions are not spent early. A
  layered intro is two to four stages (drums, then bass, then a chord player,
  then the main idea), each worth hearing alone.
- **Key changes (WIZ-55.3 to WIZ-55.10).** Seven kinds, each with gates, a
  test of need, a lean by mood and the subgenre's shares; one field on the
  Form tab asks, and a Key field on each section shows the result. "None" is
  most subgenres' answer on purpose.
- **Classical (WIZ-65 to WIZ-70).** The public-domain corpus is measured once
  into small readable tables that cannot replay a passage. Movements are a
  genre of the same wizard: a form plan with a key for each section, a ledger
  of motifs developed by named operations, phrases written as a skeleton and a
  cadence and then the motif, a checker and writer of counterpoint for the
  imitative forms, and a scoring pass from a keyboard sketch to an ensemble by
  a ladder of ten rungs. Nine minutes is the natural length of five forms;
  short forms stay short.
- **Instrumentals (WIZ-1.31, WIZ-28.40, WIZ-60.33).** A theme leads, the
  harmony moves more than under a singer, and a background figure is in front
  only in an intro, a re-intro or a join.
- **Checks (WIZ-60.14 to WIZ-60.33).** Twenty new checks and listening sets;
  each check reads the song's form family.
- **Order of building (WIZ-1.9 to WIZ-1.34).** The eight steps stay; each
  gains its part of the above; step 9 is long playing and step 10 is
  movements, in twelve parts.

## 2. What Changed From the Agreed Design

No item was removed and no ID was reused. The agreed design had about 200
items; the revision has about 400. Items listed as "changed" keep their ID
with new words. New ideas are WIZ-62 to WIZ-70; WIZ-54 and WIZ-55, ideas that
had no design, now have sections; WIZ-37 is designed under WIZ-67.

### 2.1 Existing items changed

| Item | What changed | Why |
| --- | --- | --- |
| WIZ-1.2 | "a band", "one peak" became "parts", "one arc" | a level arc has no peak; not every family has a band |
| WIZ-1.7 | `music_theory` also holds counterpoint | WIZ-69 |
| WIZ-1.29 | the list of ideas designed elsewhere, brought up to date | new sections |
| WIZ-56.2 | the chart gains each section's key, the ledger of statements, the motif ledger and Tension | melody and classical reports |
| WIZ-56.3 | one exception, WIZ-56.11 | a band under a solo must read the soloist |
| WIZ-56.4 | the key plan at step 1; Energy planned from the peak; the ledger at step 7; one bounded step back | melody report, sections 1.4.1, 5.3, 6.4 |
| WIZ-56.6 | says where "drawn whole" stops | variety report: read literally, a kind was one fixed song |
| WIZ-56.8 | "best" is defined for the main idea; a failed section is named | melody report, section 1 |
| WIZ-56.10 | the one surprise is of form; harmonic colors counted apart | melody report, section 4.3 (question 10) |
| WIZ-57.1 | names the layered track's six kinds and the movement's forms | electronic and classical reports |
| WIZ-57.3 | a movement counts in phrases | classical report |
| WIZ-57.5 | an intro's length is its shape's; a subgenre may relax the 30 seconds | electronic D1, D10; melody 6.3 (question 8) |
| WIZ-16.2 | a mood leans, with WIZ-64; one more scale | variety report, section 5 |
| WIZ-16.7 | one join excepted: into a drop | electronic D3 |
| WIZ-16.11 | points at WIZ-16.17 | the key also serves the peak |
| WIZ-28.5 | the long note and the highest note are told apart | it contradicted WIZ-28.6's falling hooks |
| WIZ-28.9 | the pace differs in the subgenre's direction, not always "busier" | PHRASING: contrast, not one direction |
| WIZ-28.13 | a raised last chorus is the one way a chorus passes the top | key changes |
| WIZ-28.14 | the key center may be the bridge's one contrast of harmony | key changes |
| WIZ-28.15 | every solo is written in three layers | melody report, section 3 |
| WIZ-28.16 | a rise of key is a recipe of the last chorus, counted as two | key changes |
| WIZ-28.21 | points at WIZ-28.40 | the user's aim for instrumentals |
| WIZ-26.11 | the grid is the four-on-the-floor way; breaks are WIZ-26.14 | electronic D2 |
| WIZ-47.3 | Tension is planned in tracks and movements; still no field | electronic R4; classical 2.8 |
| WIZ-47.4 | "coming home quiet" added to the arcs | variety report's folk rock draft |
| WIZ-47.6 | the peak is the arc's: one, two or none | electronic D5 |
| WIZ-58.6 | a layered build is in stages; four shapes a subgenre at least | melody 6.2; variety floors |
| WIZ-2.1, WIZ-2.2 | six section kinds; exact repetition is the rule, the grid one way of it | electronic D2, D9 |
| WIZ-2.4 | an odd-length figure restarts at each section | electronic R11 |
| WIZ-2.5 | tune-led chip kinds join the song model | variety report, 6.3 |
| WIZ-2.7 | where the floor is absent, kick and bass are scheduled apart | electronic 4.2 |
| WIZ-59.2 to WIZ-59.6 | eight moods; the key field; layers and instruments on the middle tab; who plays the drums has three values | all four reports |
| WIZ-59.8, WIZ-59.10, WIZ-59.12 | a loop's choices; Listen on a join hears a key change; two more things never asked | electronic, melody |
| WIZ-59.16 | the chart's row: a name of 11 cells, bars of 3, a bar of 5 with half cells | fit findings F3, F4 |
| WIZ-59.18 | the Genre tab's widths; Tempo's range in the bottom edge | fit finding F1 |
| WIZ-40.1, WIZ-40.2 | an ensemble's track order; a stage is a scene | classical 3.7; melody 3.5, 6.2 |
| WIZ-40.12 | a scene's Scale carries a key | key changes |
| WIZ-40.14 | the sweep's home is WIZ-40.18; Drift only if it draws nothing at play | electronic D4 |
| WIZ-1.9 to WIZ-1.15 | each step gains its share of the new work | melody report, section 8; variety 6.5 |
| WIZ-1.18, WIZ-1.19 | the templates are entries of new lists, not a vocabulary; rhythm rows dropped | variety report, section 6 (question 6) |
| WIZ-1.22, WIZ-1.25, WIZ-1.27 | brought in line: planned loudness; tests that report; fewer "stay ideas" | key changes, solos and WIZ-37 are now designed |
| WIZ-60.1, WIZ-60.2 | every check reads the form family | electronic D5, P13 |
| WIZ-60.3 | a section is heard in its own key | key changes |
| WIZ-60.4, WIZ-60.5 | the verse check replaced; two takes differ by a distance | melody 2.1; variety proposal 16 (question 11) |
| WIZ-60.11 | headed "One set of choices, one song" | its old word clashed with the population tests |

### 2.2 New items, by section

- **WIZ-1**: 1.30 (three families, one method), 1.31 (melody and chord changes
  carry the music), 1.32 and 1.33 (steps 9 and 10), 1.34 (shared pieces built
  once).
- **WIZ-56**: 56.11 (accompanists read a soloist one sentence behind), 56.12
  (a key for each section).
- **WIZ-57**: 57.10 (the groove kind), 57.11 (blocks, markers, how often
  something changes), 57.12 (Length in a layered track, with mixing ends),
  57.13 (intro length by shape), 57.14 (uneven spans).
- **WIZ-16**: 16.13 (three harmonic contrasts of verse and chorus), 16.14
  (colors by mood, for all eight), 16.15 (the tune agrees with a borrowed
  chord), 16.16 (the chords' top line), 16.17 (the key chosen for the peak),
  16.18 to 16.21 (the layered track's key, chord kinds, implied and stated
  harmony, rotation), 16.22 (harmony's timing).
- **WIZ-28**: 28.23 to 28.27 (pool, rhythm stage, fifteen measures, placement
  on the strongest change, the pick and kept takes), 28.28 and 28.29 (the
  ledger and its count), 28.30 to 28.32 (fourteen contrasts, the verse writer,
  the ceiling), 28.33 (rhythm made, not picked), 28.34 to 28.36 (the solo's
  three layers), 28.37 to 28.39 (line shape, leaning notes, the order of
  worth), 28.40 (instrumentals).
- **WIZ-26**: 26.14 (a person's two bars, looped), 26.15 (timing for a
  reason), 26.16 (A and B bars and accent patterns).
- **WIZ-21**: 21.16 (the band's three contrasts), 21.17 (the band under a
  solo), 21.18 (types never all alike).
- **WIZ-47**: 47.12 (planned space), 47.13 (the plan from the peak back),
  47.14 (three curves), 47.15 and 47.16 (Size and Tension in a layered track),
  47.17 (Tension in a movement).
- **WIZ-58**: 58.12 to 58.16 (the layered intro: stages, order, what each
  plays, exits, prelude and rebuild), 58.17 (the layered track's joins).
- **WIZ-2**: 2.8 (the layer), 2.9 (the schedule's rules), 2.10 to 2.13 (build,
  breakdown, drop, sweep and riser), 2.14 and 2.15 (withhold and reveal; what
  keeps a loop), 2.16 to 2.19 (minimal techno, house, trance, big beat), 2.20
  (the pump), 2.21 (the draws every dance subgenre holds).
- **WIZ-62** (new idea): variety, 62.1 to 62.13.
- **WIZ-63** (new idea): research and data, 63.1 to 63.12.
- **WIZ-64** (new idea): moods, 64.1 to 64.12.
- **WIZ-55** (first design): 55.1 and 55.2 (waves, trading), 55.3 to 55.10
  (key changes).
- **WIZ-54** (first design): 54.1 (a jam inside a song).
- **WIZ-59**: 59.20 (values fit their panel), 59.21 (what a mood moved), 59.22
  (first player), 59.23 (which sound is moving), 59.24 (the layers tab), 59.25
  (a loop's choices and picture), 59.26 (the schedule on Apply), 59.27
  (takes), 59.28 and 59.29 (key changes, a section's key), 59.30 (a row a
  stage).
- **WIZ-40**: 40.18 (a home for long sweeps), 40.19 (a change of key in
  objects), 40.20 (a movement's objects), 40.21 (held notes that swell).
- **WIZ-65** (new idea): the corpus digest, 65.1 to 65.11.
- **WIZ-66** (new idea): movements, 66.1 to 66.16.
- **WIZ-67** (new idea, takes WIZ-37): the motif ledger, 67.1 to 67.6.
- **WIZ-68** (new idea): phrases, 68.1 to 68.4.
- **WIZ-69** (new idea): counterpoint and the imitative forms, 69.1 to 69.9.
- **WIZ-70** (new idea): scoring, 70.1 to 70.10.
- **WIZ-60**: 60.14 to 60.20 (statements, verse and chorus, tells, key
  changes, forty hooks, solos, layered intros), 60.21 (layered tracks), 60.22
  to 60.25 (distances, population tests, report, floor check), 60.26 and 60.27
  (listening sets), 60.28 to 60.32 (movements), 60.33 (instrumentals).

### 2.3 Where each report's proposal went

| Report | Its proposal | In the design as |
| --- | --- | --- |
| electronic | P1 groove kind; P2 changes every; P4 Length | WIZ-57.10; WIZ-57.11; WIZ-57.12 |
| electronic | P3 moving; P5 layers tab; P8 loop choices; P9 schedule | WIZ-59.23; WIZ-59.24, WIZ-2.8; WIZ-59.25; WIZ-59.26 |
| electronic | P6 schedule rules; P7 looped break; P10 sweeps | WIZ-2.9; WIZ-26.14; WIZ-40.18 |
| electronic | P11 key lift; P12 first key; P13 checks | WIZ-55.7, WIZ-59.28; WIZ-16.18; WIZ-60.21 |
| electronic | P14 chords; P15 pump; P16 joins | WIZ-16.19, WIZ-16.20; WIZ-2.20; WIZ-58.17 |
| electronic | risks R3, R5, R8, R11 | WIZ-57.14; WIZ-2.12; WIZ-16.19; WIZ-2.4 |
| variety | 1 to 4 model, floors, bundle, not like the last | WIZ-62.1 to WIZ-62.10 |
| variety | 5 rhythm made; 6 opening and sound; 7 key plan | WIZ-28.33; WIZ-62.11; WIZ-55.5 |
| variety | 8, 9 moods | WIZ-64, WIZ-59.21 |
| variety | 10 to 12 dossier, tiers, measured targets | WIZ-63.1 to WIZ-63.8 |
| variety | 13 to 17 tests and listening | WIZ-60.22 to WIZ-60.26, WIZ-60.5 |
| variety | 18, 19, 22 templates rebuilt, splits, mislabels | WIZ-63.9 to WIZ-63.11, WIZ-1.18 |
| variety | 20 blues; 21 electronic tests turned round | WIZ-62.8; WIZ-62.12, WIZ-60.21 |
| melody | hook pool to pick (its 28.23 to 28.27, 59.20) | WIZ-28.23 to WIZ-28.27, WIZ-59.27 |
| melody | ledger, count, correction (its 28.28 to 28.30) | WIZ-28.28, WIZ-28.29, WIZ-28.5 |
| melody | contrasts and verse writer (its 28.31 to 28.33, 16.13, 21.16) | WIZ-28.30 to WIZ-28.32, WIZ-28.9, WIZ-16.13, WIZ-21.16 |
| melody | solos (its 28.34 to 28.36, 55.1, 55.2, 21.17, 56.11, 54.1) | the same IDs |
| melody | feeling (its 28.37, 28.38, 16.14, 16.15, 47.12, 26.14, 16.16) | WIZ-28.37 to WIZ-28.39, WIZ-16.14 to WIZ-16.17, WIZ-47.12, WIZ-26.15 |
| melody | key changes (its 55.3 to 55.5, 59.21 to 59.23) | WIZ-55.3 to WIZ-55.6, WIZ-59.28, WIZ-59.29 |
| melody | intros and arcs (its 58.12 to 58.15, 47.13, 47.14) | WIZ-58.12 to WIZ-58.16, WIZ-47.13, WIZ-47.14 |
| melody | checks (its 60.14 to 60.20) | the same IDs |
| classical | 1 genre; 5 forms | WIZ-66 |
| classical | 2 a key for each section | WIZ-56.12, WIZ-55, WIZ-66.12, WIZ-40.19 |
| classical | 3 ledger; 4 phrases | WIZ-67; WIZ-68 |
| classical | 6 counterpoint; 7 fugue and imitative forms | WIZ-69 |
| classical | 8 scoring; 14 sounds; 15 track order | WIZ-70; WIZ-70.9; WIZ-40.1 |
| classical | 9 planned Tension | WIZ-47.17 |
| classical | 10 digest; 11 more scores | WIZ-65; WIZ-65.9 |
| classical | 12 checks; 13 swelling held notes | WIZ-60.28 to WIZ-60.32; WIZ-40.21 |
| Claude's answer | layers in place of players; the four charts | WIZ-2.8; its longer forms are the extended Length of WIZ-57.12 |
| Claude's answer | candidates scored; six verse contrasts; five solo stages | WIZ-28.23; WIZ-28.30; WIZ-28.36 |
| Claude's answer | the tells and their answers | WIZ-28.37 to WIZ-28.39, WIZ-16.22, WIZ-47.12 |
| Claude's answer | classical on a page of its own | not taken (question 1) |
| Claude's answer | Key Plan on the Form tab | WIZ-59.28 |

### 2.4 Where the sources disagreed, and what was written

| Subject | One side | The other | Written | Question |
| --- | --- | --- | --- | --- |
| Classical | its own composer and page (Claude's answer) | a genre of the one wizard (classical report) | a genre of the one wizard | 1 |
| Moods | four (the design; the melody report uses them) | eight (variety report) | eight; the color budget extended to all eight | 2 |
| Key changes | "none" resolved for most subgenres (melody, electronic) | a plan the wizard offers each time (Claude's answer) | one field, resolved, "none" mostly | 3 |
| The middle tab | "Band" becomes the list of layers (Claude's answer) | a tab of layers with its own rows (electronic report) | layers with entry and movement rows; the label the user's | 4 |
| A dance track's length | 6 to 7 minutes by default (Claude's answer) | about 4 minutes, long ends only at "extended" (electronic report) | the report's | 8 |
| The templates | a first vocabulary (the design) | single entries of new lists (variety report) | rebuilt | 6 |
| Verse contrast | six things (Claude's answer) | fourteen counts in three groups (melody report) | fourteen | 11 |
| The one surprise | one event of any kind (the design) | form apart from harmonic color (melody report) | apart | 10 |
| The band under a solo | at full (the note behind WIZ-28.15) | a slope of its own (melody report) | the slope | none: the notes agree with the report |
| Tension | no field, nobody sets it (the design) | planned in movements (classical), needed in breakdowns (electronic) | planned, still no field | none |

### 2.5 Decisions written without a question

Each is small enough to change later, and each is here so that it can be asked
if wanted.

- A layered intro and a staged solo are a row a stage on the chart
  (WIZ-59.30), not one row with a count: each stage is then an ordinary
  section a person edits.
- An ensemble's tracks follow the user's track order by job (WIZ-40.1), not
  score order with winds on top.
- The chorus's chords may be drawn two or three ways and chosen with the hook
  (WIZ-28.26), the one step back in the chart's order.
- Kept takes are a stepped field (WIZ-59.27), not a new key.
- The classical era on a keyboard is the first period style and ensemble, then
  the string quartet (WIZ-66.16).
- The home of a long sweep is to be proved, three candidates in order
  (WIZ-40.18).
- A finding, not a decision: the fetch script's comment names `output/corpus/`
  while the genre rules and the computer have `output/library/`, and three
  collections on the computer are not in the script. WIZ-65.9 asks for one
  folder.

## 3. Questions for the User

Fifteen questions, each explained first and then asked. They are numbered 1 to
15 here; whoever asks them continues the conversation's own running list and
adds the reply's header. Each recommendation is the option written into the
revised design, so that an answer of B names what to rewrite.

-----------------------------------------------------

1. **Whether classical is a genre of the one wizard or a page of its own.**

Claude's answer gave classical its own composer and page, because its spine is
a form and a key plan and not a band's sections. The classical report found
that most of the method carries over in other words: the chart is nearer a
short score than a number chart; a form is a family; the main motif is the
main idea; a cadence is a section's ending; the ladder of an orchestra is
Size. Three things must be added to the chart (a key for each section, a
ledger of motifs, a planned Tension), and each also serves songs. Only the
imitative forms need something new, a writer of voices, inside the same chart.
In an example scenario, a person picks Genre "Classical", Subgenre "classical
era", the kind "sonata form" and presses Next: the same Form tab shows
theme-1, bridge-1, theme-2 and so on as its chart, drawn in section 5.6.

[Need To Choose An Option] Is a classical movement made on the song wizard's
five tabs, as a genre, or on a page of its own?

- A. A genre of the same wizard, on the same tabs (WIZ-66.1).
- B. A page of its own, sharing Listen, Another Take and Apply.

Claude recommends A: the musical case is stronger, since a second composer is
how genres came to sound alike in the wrong way (WIZ-1.4, WIZ-1.19), and a new
thing should look like its nearest existing thing (`U2`). B's merit is a
simpler first build.

-----------------------------------------------------

2. **Whether Mood has eight values that lean many things, or four that pick
   the scale.**

As agreed, Mood has four values and picks the mode. The variety report shows
that dark and tense both land in minor and bright and bittersweet both in
major, so a mood has two audible outcomes. A listener hears mood from tempo,
register, how often chords move and how detached the playing is at least as
much as from the scale. The revision has eight moods (described as bright,
playful, tender, bittersweet, dreamy, dark, tense, defiant), each moving every
one of those a third of the way along what the kind of song allows. In an
example scenario, a made-up folk rock song set to the tender mood takes the
slow end of its tempo band, two bars a chord, a low falling tune, sparse
playing and a slowing into a held chord; the same song set to defiant takes a
chord a bar with flat-side chords, long high notes and a big finish. Both are
still folk rock.

[Need To Choose An Option] Does the Mood field hold eight moods that each lean
tempo, chords, register, density, arc and ending, or the four that pick the
scale?

- A. Eight moods as leans, each shown where it lives as "(from mood)"
  (WIZ-64).
- B. Four moods that pick the mode, as agreed.

Claude recommends A, because mode is not mood, and the blind test of WIZ-60.26
will show whether each mood carries. The eight names are the user's to give.

-----------------------------------------------------

3. **Whether "none" is most subgenres' resolved answer for key changes.**

The user asked for smart key changes that the wizard asks about. The revision
asks through one field on the Form tab's Song panel, drawn here as "Key
changes", which arrives resolved, such as `none (from subgenre)`, and whose
picker holds the kinds the song can take: the last chorus rising, a brighter
chorus, the bridge going away, a step down. Both reports that studied it say
the right default is "none" in most subgenres: a rise of key is the most
recognized device in popular song and reads as a joke when it is not earned.
The wizard raises its share only when the plan has run out of things to add
for the last chorus. In an example scenario, a made-up ballad whose band is
already full by chorus 2 draws "the last chorus rises" a whole step, so the
song is written in D and its last chorus arrives in E after a bar on B major;
a made-up punk song always shows "none".

[Confirm?] Is "none" the resolved answer in most subgenres (about four songs
in five across rock; a quarter to a third of ballads, big sixties pop and
disco rising), shown in a field a person can change?

- A. Yes: resolved by gates, need, mood and the subgenre's shares; "none"
  mostly (WIZ-55.5, WIZ-55.8).
- B. No: the wizard proposes a key change in every song that can take one, and
  a person turns it off.

Claude recommends A, because a change of key can be spent once and dates a
song when drawn outside its style.

-----------------------------------------------------

4. **Whether the middle tab lists layers, with its own rows, in the electronic
   genres.**

A band's player has a type (the busy one, the one who anchors). A machine has
no character. The electronic report puts two rows in the type's place: where
the layer stands in the order of entry, with "kept for the drop" as a value,
and what moves its sound (brightness, note length, echo). Each drum is a row,
since each enters alone. In an example scenario, the trance track's chord
figure shows Enters "first, muffled" and Moves by "brightness, note length";
the drawings in section 5.4 show the tab labeled "Layers", which makes the tab
row two cells wider.

[Need To Choose An Option] In the electronic genres, does the middle tab list
layers with entry and movement rows in place of a player's type?

- A. Yes, and the tab's label changes with the family (the user names both
  labels).
- B. Yes to the rows, with one label for bands and layers alike.

Claude recommends A, since a label that says "Band" over a kick and a riser is
a small lie on every screen of the family; B keeps the tab row one width. A
third course, keeping the Type row for layers, is not recommended.

-----------------------------------------------------

5. **Whether a new song avoids what the set's other wizard songs already
   drew.**

At the floors of WIZ-62, ten songs of one subgenre still expect about one pair
of near twins. The cheapest cure is for a draw left to the subgenre to avoid,
in the first-noticed draws only (the kind of song, the groove, the main idea's
shape and rhythm families, the verse's loop), what the set's other wizard-made
songs of that subgenre already have. It reads only the choices those songs
keep. Under `U1` nothing may act unseen, so it is a switch on the Genre tab,
drawn in section 5.2 as "Unlike others". In an example scenario, a set holds
two wizard songs of one subgenre that both open with a riff alone; the third,
with the switch on, draws another intro shape.

[Confirm?] Does the wizard, by a switch on the Genre tab that arrives on,
steer a new song away from the first-noticed draws of the set's other wizard
songs of the same subgenre?

- A. Yes (WIZ-62.10).
- B. No: every song is drawn independently.

Claude recommends A: it is the direct answer to "each run sounds the same",
and it only avoids a match; it never seeks distance.

-----------------------------------------------------

6. **Whether the retired style templates are rebuilt or extended.**

The agreed design keeps each template's figures "as a first vocabulary for
each subgenre's states". Counted in the files, a retired subgenre is one row
of picks: one drum beat, one bass figure, one guitar figure, one plan of
energy, with five tune rhythms and one hook shape shared by a whole genre. Two
songs of one subgenre therefore share groove, parts and shape and differ in
chords, fills and pitches: very nearly the system that only swaps fills.
Against the floors, the templates hold about a tenth of what is needed, and
their shape has no place for a kind of song, a mood, a state or a family. In
an example scenario, the folk rock row's one arpeggio bar becomes one of three
figures of the picked guitar's "medium" state, beside eleven other lists the
row never had.

[Need To Choose An Option] Is each subgenre's data written new, in a new file
shape with floors, each retired row entering as one entry of one list?

- A. Rebuilt (WIZ-63.9, WIZ-63.10, WIZ-1.18).
- B. Extended: the old shape kept and lists lengthened.

Claude recommends A, because the user asked for a drastic rebuild and the old
shape cannot hold what variety needs.

-----------------------------------------------------

7. **Which subgenres are split, merged or moved before their data is
   written.**

The notes (ARRANGING_ADVICE, Q23) and the variety report find some subgenres
too broad for one vocabulary and others that differ only in feel or meter.
Both a subgenre and a kind of song are names a person sees, so the split is
the user's. The report's list: punk, new wave, funk, house, dubstep and drum
and bass each split or given kinds; the three shuffles merged into one with a
choice of feel; the two rock ballads merged with a choice of meter; minimal
techno made a kind of techno; minor blues a kind or a mood of slow blues;
synth-pop, the two disco-like kinds filed under electronic, and chiptune moved
onto the song model. In an example scenario, a person picks Subgenre "techno"
and Kind of song "minimal", where today "minimal techno" is a subgenre.

[Need To Choose An Option] Are the too-broad subgenres given kinds, and the
ones that differ only in feel or meter merged, as listed?

- A. Yes as listed, each settled with the user when its genre is reached
  (WIZ-63.11).
- B. The retired list of subgenres stays as it is, each filled on its own.

Claude recommends A. One caution: the user asked to see minimal techno
working, and under A it is still chosen and still made; only the field it is
chosen in changes.

-----------------------------------------------------

8. **Whether an intro's length follows its shape, and "extended" dance tracks
   get mixing ends.**

The agreed design holds an intro under about 8 seconds and a dance build to 8
bars, "since nobody mixes into a song made to be heard". The user asked for
multi-part intros: drums, then bass, then instruments. That is a layered intro
of two to four stages, 8 to 16 bars, which the 8-second rule would cut to
nothing. The electronic report adds that full control should allow the long
ends this music is used with. The revision sizes an intro by its shape (a
count, a bar; a statement, 4 bars; a layered intro, up to about 20 seconds),
keeps the main idea inside 30 seconds, and gives the dance family's "extended"
Length 32 bars of drums at each end. In an example scenario, a made-up soul
song at 112 opens with two bars of drums, two with the bass, two with a muted
guitar and two with the hook from an organ, and the verse starts at second 17.

[Need To Choose An Option] Is an intro's length its shape's, with the main
idea still inside 30 seconds?

- A. Yes, by shape; mixing ends only at "extended" (WIZ-57.13, WIZ-57.12,
  WIZ-58.12).
- B. Intros stay under about 8 seconds everywhere.

Claude recommends A, since B cannot make the intro the user described.

-----------------------------------------------------

9. **Whether classical gets a notes file of its own.**

Research is not design, so most of what the reports explain belongs in
`.claude/notes/music_theory/` (section 4). The genre notes have no file for
classical, and a new `.claude/` file needs the user's agreement (`M5`). The
material is large: forms, phrase types, cadence kinds, the rules of
counterpoint, ranges and roles of instruments, and the digest's methods, all
with no composer named. In an example scenario, a later step that builds the
minuet reads one heading, "Minuet and trio", in one file.

[Need To Choose An Option] Is a new file,
`.claude/notes/music_theory/genres/CLASSICAL.md`, made for the classical
research?

- A. Yes, one new file.
- B. No: the material is spread over SONG_STRUCTURE, HARMONY, MELODY and the
  genre file for soundtracks.

Claude recommends A: the other genres each have a file, and the existing files
would each grow a long section on one subject.

-----------------------------------------------------

10. **Whether harmonic colors are counted apart from the song's one
    surprise.**

The agreed design allows one surprise a song. The melody report finds that
flat harmony is one of the plainest tells of machine-made music, and that a
dodged close in the ending and a borrowed chord in the bridge are both
ordinary in one song. The revision keeps the one surprise for events of form
(the added bar, the silence) and gives each mood a budget of two colors at
most, one a section, placed where the form wants an event. In an example
scenario, a made-up bittersweet song has one silent beat before its last
chorus (its surprise), the minor iv under the hook's second statement, and V
going to vi once in the ending's tag (its two colors).

[Confirm?] May a song hold up to two harmonic colors beside its one surprise
of form?

- A. Yes (WIZ-56.10, WIZ-16.14).
- B. No: a color is the song's one surprise.

Claude recommends A, because under B a song with a silent beat can never have
a borrowed chord, and feeling is carried by harmony first.

-----------------------------------------------------

11. **Whether the verse check's thresholds are replaced, and the population
    thresholds accepted.**

A check's threshold changes only with the user's yes (WIZ-60.13). Two sets
change here. First, the notes' check of a chorus against its verse asks three
differences of five, at small thresholds, on the tune alone; a chorus can pass
it and still sound like its verse sung a third higher. The revision asks
eleven of fourteen counts across tune, harmony and band (WIZ-60.15). Second,
the population tests are new: thirty songs of one subgenre fail when, for
instance, more than 5 percent of pairs are alike in three of melody, harmony,
form and groove, or when a player's bars are found note for note in another
song in more than 10 percent of bars (WIZ-60.23). In an example scenario, a
verse whose lines start on the downbeat as its chorus's do fails an
always-count and is written again, whatever its register.

[Confirm?] Are these thresholds accepted as starting values: eleven of
fourteen for a chorus against its verse, and the population tests' numbers of
WIZ-60.23?

- A. Yes, as starting values, each changed only after it is heard.
- B. The old check of three in five stays, and the population tests only
  report with no failing numbers.

Claude recommends A: a test that cannot fail does not protect the thing the
user asked for.

-----------------------------------------------------

12. **Whether long solos and the jam are offered before there is a pitch bend
    lane.**

The revision designs solos of 32 and 64 bars as waves with the band rising a
stage at a time, trading, and a written jam (WIZ-55.1, WIZ-55.2, WIZ-54.1). A
guitar lead's voice is mostly bends and vibrato, llamatron sends no pitch
bend, and the notes estimate that grace notes, ghosts and falls recover
perhaps a third of the loss, less in the blues. WIZ-54 was also marked for
more discussion. In an example scenario, a made-up blues with a 64-bar solo
has four waves and a peak near bar 58 and is well shaped, yet every note is a
fixed pitch.

[Need To Choose An Option] Are long solos and the jam built in step 9 with
defaults of 8 and 16 bars, the long lengths a person's choice?

- A. Yes: built, short by default, long by choice.
- B. Long solos in the blues and rock subgenres, and the jam, wait for a pitch
  bend lane.

Claude recommends A, since the user asked for long solos that stay
interesting, and keyboard, reed and synth leads lose nothing.

-----------------------------------------------------

13. **Whether nine minutes is asked of every classical form.**

At 126 beats a minute in 4/4 nine minutes is about 284 bars. That is natural
for sonata form with its exposition played twice, a seven-part rondo, a theme
with eight variations, a passacaglia and a slow three-part movement. A minuet
runs about four minutes, a fugue three and a half, an invention a minute and a
half; stretched to nine they sound padded. For a longer piece the short forms
are paired, as a prelude and a fugue or a suite of dances, which waits for
WIZ-14's Parts. In an example scenario, Length for a minuet offers 2:40, 4:05
and 5:30, and for sonata form 6:10, 9:01 and 11:30.

[Need To Choose An Option] Is about nine minutes the natural length of the
long forms only, short forms staying short?

- A. Yes: each form's own range, and short forms paired for length (WIZ-66.10,
  WIZ-66.11).
- B. Every form is stretched to about nine minutes.

Claude recommends A: more material, never longer repeats (WIZ-57.6).

-----------------------------------------------------

14. **Whether an ensemble takes General MIDI sounds by default where
    FluidSynth is installed.**

The agreed design uses the built-in synths, and General MIDI only where
FluidSynth is installed and a person asks. An orchestra needs sampled
instruments: a string section, winds, horns and timpani are all among the
standard's sounds, and none is a built-in engine. Without FluidSynth the piece
is the one "on synthesizers", which the user's rules already picture. In an
example scenario, on a computer with FluidSynth the Ensemble "string quartet"
arrives with Violin, Violin, Viola and Cello; on one without it the same
choice arrives as four built-in sounds, and Sounds says so.

[Confirm?] For a classical ensemble only, are General MIDI sounds the default
where FluidSynth is installed?

- A. Yes, for ensembles only (WIZ-70.9).
- B. No: built-in synths unless a person asks, as everywhere else.

Claude recommends A, because a person judges the sound first, and a quartet on
four synths will be judged as a poor quartet.

-----------------------------------------------------

15. **Where movements stand in the order of building.**

Movements build on the song wizard's first step (the chart, the writers' draw
and check, the guide tracks, the Genre and Apply tabs) and need three pieces
that songs also use: a key for each section, operations on a motif, a planned
Tension. The revision builds each of those with the first step that needs it,
in a shape movements can use (WIZ-1.34), and places movements last, as step
10, in twelve parts that start with an eight-bar theme and reach a nine-minute
theme with variations at the fifth. In an example scenario, the key field
built in step 2 for a last chorus that rises is the same field a sonata's
second theme uses eight steps later.

[Need To Choose An Option] Do movements come after the band and electronic
genres, or are they begun as soon as step 1 exists?

- A. After, as step 10, with the shared pieces built early in a shape they can
  use.
- B. Begun right after step 1, beside the band genres.

Claude recommends A: the largest risk in classical is music that is correct
and lifeless, and every lesson about hooks, contrast and arcs learned on songs
lowers it.

-----------------------------------------------------

1, choose A or B. 2, choose A or B. 3, yes or no. 4, choose A or B. 5, yes or
no. 6, choose A or B. 7, choose A or B. 8, choose A or B. 9, choose A or B.
10, yes or no. 11, yes or no. 12, choose A or B. 13, choose A or B. 14, yes or
no. 15, choose A or B.

## 4. Which Research Belongs in Which Notes File

Research and reviews go in `.claude/notes/` and never into a design. The notes
name no band, artist, maker, product or work, and no composer; a note made
from the classical report says "the classical-era sonata style" and the like.
All files below are in `.claude/notes/music_theory/` but the last two rows.

| Notes file | From which report | What goes there |
| --- | --- | --- |
| `genres/ELECTRONIC.md` | electronic, sections 2, 4.1, 4.4, 5 and 9 | the model in other words (the table of 2.1); builds, breakdowns, drops, risers and sweeps; mixing ends; what the hook is in each of the four genres; how a track stays memorable; order of entry by genre; the table of how the four differ; implied and stated harmony; modes by genre; tension and release; the written feel of a looped break; the tells of a made track; its eleven risks |
| `genres/ELECTRONIC.md` | variety, section 3.3 | the draft vocabulary for house, as a dossier's first pass under the fourteen headings |
| `genres/ROCK.md` | variety, section 3.2 | the draft vocabulary for folk rock, the same way |
| `DRUM_MACHINES.md` | electronic, section 5.5 and 5.6 | a person's two bars looped; fills as re-cuts; A and B bars; accent patterns |
| `README.md` | variety, sections 1 and 2.3 to 2.4; classical, 1.5 | how a subgenre is researched (the fourteen headings, sources and their limits, when research is enough); effective numbers and why floors are set on them; which models of a corpus suit and which do not |
| `ARRANGING_ADVICE.md` | variety, 2.1 and 7; melody, 4.1, 4.2 and 6.4 | the order a listener notices things; the risks of variety (identity, mud, everyone busy); the order of worth of feeling; the twenty tells of written music with their cures; planning an arc back from its peak |
| `HOOKS.md` | melody, 1.1, 1.4 and 1.6 | what makes a hook stick as things a program measures, with the reason for each of the fifteen measures; why the pick is not the top score; how a hook returns changed just enough |
| `PHRASING.md` | melody, 2.1 to 2.5 | why one writer made verses resemble choruses; the fourteen contrasts and their amounts; the withheld note and the handoff; that contrast has a ceiling |
| `MELODY.md` | melody, 4.4 and the phrase shape of 4.2 | leaning notes; the loudness and breath of a line |
| `LEADS.md` | melody, 3.1 to 3.4 and 3.7 | what a walk over a scale sounds like and why; target notes; operations on a motif; stages and waves; what notes alone cannot say without bends |
| `BAND_INTERPLAY.md` | melody, 3.5 and 3.6 | the band's slope under a solo; reading the soloist a sentence behind; trading |
| `genres/JAM.md` | melody, 3.6 | a jam inside and outside a song as a written thing; who offers the new idea |
| `HARMONY.md` | melody, 4.3 and 5; variety, 5; electronic, 5.2 and 6 | harmonic colors and what each pulls on; a borrowed chord against the tune; the seven kinds of key change, when a song should change key and when not; why mode is not mood and the table of eight moods; rotation of a loop; key changes by dance genre |
| `SONG_STRUCTURE.md` | melody, 6.1 to 6.3; classical, 2.1 | layered intros in stages and where the 8-second habit bends; what keeps a long piece from sameness |
| `RHYTHM_AND_GROOVE.md` | melody, 4.6 | timing that means something, in order of worth |
| `genres/CLASSICAL.md` (new, question 9) | classical, sections 1.2 to 1.4, 2, 3 and 7.1 | the limits of scores and MIDI as evidence; how keys, chords, cadences, phrases, skeletons, sequences and motif changes are found; the forms as plans; nine minutes laid out; making and developing motifs; counterpoint's refusals and costs; ranges, roles, doublings and color by section; the twelve musical risks |
| `MUSICIANSHIP_MAP.md` | classical, 2.7 and 4.1 | counterpoint as refusals and costs under "Four Kinds of Statement"; how the chart's ideas read in a movement |
| `.claude/notes/wizard/RETIRED_WIZARD.md` | variety, section 6 | the retired templates counted and judged, subgenre by subgenre, and what is worth keeping |
| nowhere | all four, their cost sections | cost and order of work are planning, kept out of notes and design alike |

Left out of the notes on purpose: the composers' names and collection names of
the classical report's corpus table, which describe files on the computer and
belong with the corpus, not in the theory notes.

## 5. Additional Drawings

These are additions to the drawings under WIZ-59 in
`.claude/features/WIZARD_IDEAS.md`. None is in the design. All are 80x24 in
the frame of the existing drawings. Every label, value, section word and layer
name is a plain description. The tracks and songs are made up for the
drawings.

### 5.1 Fit findings in the existing drawings, and shorter layouts

The electronic report found six things while drawing. Four are overflows in
the existing drawings too.

| Finding | In the existing drawings | Proposed |
| --- | --- | --- |
| F1 | On the Genre tab the left column's values have 26 cells. `bittersweet (from subgenre) ▾` needs 29 and runs into the Tempo label. | Labels take 14 cells and the right column moves right, so the left values have 29 cells and the right 15. Tempo shows `112 (from mood)`; its range moves to the tab box's bottom edge while the cursor is on Tempo, as `SP4` allows an edge to say what a row does (WIZ-59.18). |
| F2 | On the Form tab a panel value has 34 cells. Of the Arc picker's ten entries only "rising in steps", "one long climb" and "level" fit with ` (from subgenre) ▾` after them; "a player added each section" needs 45. "a held last chord" overflows the same way once Ends with shows an origin, and so will the types of player ("the one who leaves most out"). | A rule of naming, WIZ-59.20: a value that may come from the subgenre has at most 15 cells. The Arc picker is redrawn below with descriptions cut to fit; the user's names replace them. |
| F3 | The chart's name column has 8 cells; "breakdown" needs 9 and a second one 11. | The row is a name of 11 cells, bars of 3 and a bar of 5 (WIZ-59.16); the list keeps its 25 cells. |
| F4 | The chart's Energy bar has 8 cells for a value of 1 to 10, so two values share a picture. | A bar of 5 cells with a half cell (`▌`) for an odd value draws each of 1 to 10 exactly. On a section's panel the Energy gauge has 10 cells, as Contrast has. |
| F5 | A song of more than nine sections does not fit the list. | The list scrolls, keeping the cursor's row in sight (`SP5`); nothing is redrawn for it. |
| F6 | The layers' list follows the track order (chords, lead, bass, drums last), while a producer thinks drums first. | The order of entry is a field of each layer (WIZ-59.24); the list keeps the track order. |

Three values in the report's own screens touched the panel's right edge; they
are cut here ("one-bar figure", "person, looped", "long breakdown").

### 5.2 The existing screens that change, redrawn

A made-up song: driving rock in E at 112, eight sections, 80 bars. Every other
existing drawing of the Form tab takes the same list; the Band, Composition
and Apply drawings stand as they are but for the main idea's panel in 5.3.

The Genre tab, with the longest mood fitting, Tempo marked as the mood's, and
the switch of question 5:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
│       └──────┴──────┴─────────────┴───────┴──────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre         Rock ▾                         Tempo         112 (from mood) │
│   Subgenre      driving rock ▾                 Length        single ▾  2:51  │
│   Kind of song  any (from subgenre) ▾          Instrumental  □               │
│   Mood          bittersweet (from subgenre) ▾  Unlike others ▣               │
│   Scale         Major (from mood)              Name          song-1          │
│   Key           E ▾                                                          │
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

The same tab with the cursor on Tempo; the bottom edge says the subgenre's
range:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
│       └──────┴──────┴─────────────┴───────┴──────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│   Genre         Rock ▾                       ▶ Tempo         112 (from mood) │
│   Subgenre      driving rock ▾                 Length        single ▾  2:51  │
│   Kind of song  any (from subgenre) ▾          Instrumental  □               │
│   Mood          bittersweet (from subgenre) ▾  Unlike others ▣               │
│   Scale         Major (from mood)              Name          song-1          │
│   Key           E ▾                                                          │
│                                                                              │
│                                                                              │
│                                                                              │
│                                                                              │
│ PgDn Next >                                                                  │
└─ 110 to 150 in this subgenre ────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  type
  Bksp  from mood   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on the song as a whole, with the new list and the key changes
field:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro         4 █░░░░ │                                                    │
│   verse-1      16 ██░░░ │ ▶ Arc            rising in steps (from subgenre) ▾ │
│   chorus-1      8 ███░░ │   Contrast       ██████░░░░  6  (from subgenre)    │
│   verse-2      16 ██▌░░ │   Starts with    the riff alone (from subgenre) ▾  │
│   chorus-2      8 ████░ │   The middle     bridge ▾                          │
│   bridge        8 █▌░░░ │   Ends with      held last chord (from mood) ▾     │
│   chorus-3     16 █████ │   Key changes    none (from subgenre) ▾            │
│   ending        4 █▌░░░ │                                                    │
│   + (New)               │   8 sections, 80 bars, 2:51                        │
│                         │   the peak: chorus-3                               │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, with its Key field and a gauge of ten cells:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
│   Song                  │ CHORUS-1                                           │
│   intro         4 █░░░░ │                                                    │
│   verse-1      16 ██░░░ │ ▶ Kind           chorus ▾                          │
│ ▶ chorus-1      8 ███░░ │   Bars           8                                 │
│   verse-2      16 ██▌░░ │   Energy         ██████░░░░  6 rising (from arc)   │
│   chorus-2      8 ████░ │   Enters with    fill and crash (from energy) ▾    │
│   bridge        8 █▌░░░ │   Chords         the song's ▾                      │
│   chorus-3     16 █████ │   Key            E (the song's)                    │
│   ending        4 █▌░░░ │   In front       vocal (from subgenre) ▾           │
│   + (New)               │   Answered by    guitar-1 (from subgenre) ▾        │
│                         │   + Who plays    (set)                             │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The Arc picker, its descriptions cut to 15 cells:

```
╔════════════════════════════════════════╗
║  Arc (song-1)                          ║
║                                        ║
║  ▶ rising in steps (from subgenre)     ║
║    one long climb                      ║
║    big start, drop                     ║
║    loud choruses                       ║
║    adding players                      ║
║    two drops                           ║
║    long breakdown                      ║
║    peak, quiet end                     ║
║    home quiet                          ║
║    swell and fade                      ║
║    level                               ║
║                                        ║
╚════════════════════════════════════════╝
  ESC  cancel   ↑↓  move   ENTER  choose
```

### 5.3 New screens for songs

The Mood picker, the subgenre's commonest first (question 2):

```
╔════════════════════════════════════════╗
║  Mood (song-1)                         ║
║                                        ║
║  ▶ bittersweet (from subgenre)         ║
║    bright                              ║
║    defiant                             ║
║    tender                              ║
║    playful                             ║
║    dark                                ║
║    tense                               ║
║    dreamy                              ║
║                                        ║
╚════════════════════════════════════════╝
  ESC  cancel   ↑↓  move   ENTER  choose
```

The key changes picker for a made-up song that can take four kinds; a kind
whose gates fail is left out (question 3):

```
╔════════════════════════════════════════╗
║  Key changes (song-1)                  ║
║                                        ║
║  ▶ none (from subgenre)                ║
║    last chorus up                      ║
║    brighter chorus                     ║
║    bridge away                         ║
║    a step down                         ║
║                                        ║
╚════════════════════════════════════════╝
  ESC  cancel   ↑↓  move   ENTER  choose
```

The Composition tab on the main idea, with its kept takes as a stepped field:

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
│   bridge melody         │   Take           2 of 4                            │
│   intro statement       │   Shape          rises, then falls ▾               │
│   ending statement      │   Starts         just after the beat ▾             │
│                         │   Notes          ████░░  5                         │
│                         │   Reaches        a fifth above home ▾              │
│                         │   Ends           hanging ▾                         │
│                         │   L Listen   B With Band   T Another Take          │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to list   ↑↓  move   [  dec   ]  inc   ENTER  choose   Bksp  default
  PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab for a made-up soul song at 112 whose intro is in four stages of
two bars, drums first. The list has scrolled: the ending is below. Each stage
is a row:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro-1       2 ▌░░░░ │                                                    │
│   intro-2       2 █░░░░ │   Arc            adding players (from subgenre) ▾  │
│   intro-3       2 █▌░░░ │   Contrast       █████░░░░░  5  (from subgenre)    │
│   intro-4       2 ██░░░ │ ▶ Starts with    layer by layer (from subgenre) ▾  │
│   verse-1      16 ██░░░ │   First player   drums (from subgenre) ▾           │
│   chorus-1      8 ███░░ │   The middle     bridge ▾                          │
│   verse-2      16 ██▌░░ │   Ends with      layers out (from subgenre) ▾      │
│   chorus-2      8 ████░ │   Key changes    none (from subgenre) ▾            │
│   bridge        8 █▌░░░ │   11 sections, 88 bars, 3:09                       │
│   chorus-3     16 █████ │   the peak: chorus-3                               │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

### 5.4 The electronic report's 22 screens

Redrawn from the report with the layouts of 5.1: the Genre tab's widths, the
chart's new row, "breakdown" in full, ten-cell Energy gauges, the three cut
values, and the report's "Key lift" shown as the one key changes field. The
middle tab is drawn as "Layers" (question 4). In the Apply tab's schedule a
cell is 8 bars: `█` open, `▓` half open, `▒` muffled, `·` out. One fit finding
more: the minimal techno track's Apply tab is a line short of 24, since six
layers fill the pane and the blank line above the buttons is given up; a track
of more layers needs the schedule to scroll.

#### Minimal techno

A made-up track: A minor at 130, one chord, six layers, seven sections, 136
bars, 4:11.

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
│ ▶ Genre         Electronic ▾                   Tempo         130 (125-135)   │
│   Subgenre      minimal techno ▾               Length        single ▾  4:11  │
│   Kind of song  any (from subgenre) ▾          Name          song-1          │
│   Mood          dark (from subgenre) ▾                                       │
│   Scale         Minor (from mood)                                            │
│   Key           A ▾                                                          │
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

The Form tab on the song as a whole. The chart climbs in small steps and never
jumps: this genre's contrast is low on purpose.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro        16 █░░░░ │                                                    │
│   groove-1     16 ██░░░ │ ▶ Arc            layer by layer (from subgenre) ▾  │
│   groove-2     16 ██▌░░ │   Contrast       ███░░░░░░░  3  (from subgenre)    │
│   groove-3     32 ███░░ │   Starts with    drums alone (from subgenre) ▾     │
│   breakdown-1   8 ██░░░ │   The middle     kick out, 8 bars ▾                │
│   groove-4     32 ████░ │   Ends with      layers out (from subgenre) ▾      │
│   outro        16 █▌░░░ │   Changes every  16 bars (from subgenre) ▾         │
│   + (New)               │   Key changes    none (from subgenre) ▾            │
│                         │   7 sections, 136 bars, 4:11                       │
│                         │   the peak: groove-4                               │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, a long groove whose only event is one sound
opening:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ GROOVE-3                                           │
│   intro        16 █░░░░ │                                                    │
│   groove-1     16 ██░░░ │ ▶ Kind           groove ▾                          │
│   groove-2     16 ██▌░░ │   Bars           32                                │
│ ▶ groove-3     32 ███░░ │   Energy         ██████░░░░  6 rising (from arc)   │
│   breakdown-1   8 ██░░░ │   Enters with    a layer in (from energy) ▾        │
│   groove-4     32 ████░ │   Chords         one chord, the song's ▾           │
│   outro        16 █▌░░░ │   In front       stab (from subgenre) ▾            │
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

The Composition tab on the main idea. The picture is one bar of sixteen steps;
the figure never changes its notes, so the panel's last choice is what changes
instead.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┴──────┴────────┘             └───────┴────────────────────────────────┐
│   Chords                │ MAIN IDEA                                          │
│ ▶ Main idea             │                                                    │
│   bass line             │ ▶ Kind           one-bar figure (from subgenre) ▾  │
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

The Apply tab, with the schedule as its summary (WIZ-59.26). A cell is 8 bars:
`█` open, `▓` half open, `▒` muffled, `·` out.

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

#### Big beat

A made-up track: E blues at 126, led by a riff, seven layers, nine sections,
120 bars, 3:49.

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
│ ▶ Genre         Electronic ▾                   Tempo         126 (110-140)   │
│   Subgenre      big beat ▾                     Length        single ▾  3:49  │
│   Kind of song  led by a riff ▾                Name          song-1          │
│   Mood          tense (from subgenre) ▾                                      │
│   Scale         Blues (from mood)                                            │
│   Key           E ▾                                                          │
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

The Form tab on the song as a whole. The chart is the jagged one of the four:
hard cuts down and slams up.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro         8 █▌░░░ │                                                    │
│   groove-1     16 ███░░ │ ▶ Arc            two drops (from subgenre) ▾       │
│   drop-1       16 ████░ │   Contrast       ███████░░░  7  (from subgenre)    │
│   breakdown-1   8 █▌░░░ │   Starts with    riff, muffled (from subgenre) ▾   │
│   build         8 ███░░ │   The middle     one breakdown (from subgenre) ▾   │
│   drop-2       32 ████▌ │   Ends with      a hard stop (from subgenre) ▾     │
│   drums         8 ██▌░░ │   Changes every  8 bars (from subgenre) ▾          │
│   drop-3       16 █████ │   Key changes    none (from subgenre) ▾            │
│   outro         8 ██░░░ │   9 sections, 120 bars, 3:49                       │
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
│   intro         8 █▌░░░ │                                                    │
│   groove-1     16 ███░░ │ ▶ Kind           drop ▾                            │
│   drop-1       16 ████░ │   Bars           32                                │
│   breakdown-1   8 █▌░░░ │   Energy         █████████░  9 level (from arc)    │
│   build         8 ███░░ │   Enters with    a beat of silence (from energy) ▾ │
│ ▶ drop-2       32 ████▌ │   Chords         the riff's own ▾                  │
│   drums         8 ██▌░░ │   In front       riff (from subgenre) ▾            │
│   drop-3       16 █████ │   Moving         acid, opening (from energy) ▾     │
│   outro         8 ██░░░ │   + Who plays    (set)                             │
│   + (New)               │                                                    │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```

The middle tab on the drum break, the one layer here that is a person's
playing, frozen and looped:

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
│   chop                  │   Played by      person, looped (from subgenre) ▾  │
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

The Composition tab on the main idea, a two-bar riff on three pitches, with
the second idea named:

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

#### Trance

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
│ ▶ Genre         Electronic ▾                   Tempo         138 (132-142)   │
│   Subgenre      trance ▾                       Length        single ▾  3:57  │
│   Kind of song  any (from subgenre) ▾          Name          song-1          │
│   Mood          dark (from subgenre) ▾                                       │
│   Scale         Minor (from mood)                                            │
│   Key           A ▾                                                          │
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

The Form tab on the song as a whole. The chart shows the genre's shape at a
glance: a long valley and the highest wall after it.

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│ ▶ Song                  │ THE SONG                                           │
│   intro        16 █▌░░░ │                                                    │
│   groove-1     16 ██▌░░ │ ▶ Arc            long breakdown (from subgenre) ▾  │
│   groove-2     16 ███░░ │   Contrast       ████████░░  8  (from subgenre)    │
│   breakdown-1  16 █░░░░ │   Starts with    figure, muffled (from subgenre) ▾ │
│   breakdown-2  16 █▌░░░ │   The middle     long breakdown (from subgenre) ▾  │
│   build         8 ███░░ │   Ends with      layers out (from subgenre) ▾      │
│   drop-1       32 █████ │   Changes every  8 bars (from subgenre) ▾          │
│   outro        16 █▌░░░ │   Key changes    none (from subgenre) ▾            │
│   + (New)               │   8 sections, 136 bars, 3:57                       │
│                         │   the peak: drop-1                                 │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, the second half of the breakdown, where the tune
is first heard alone:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ BREAKDOWN-2                                        │
│   intro        16 █▌░░░ │                                                    │
│   groove-1     16 ██▌░░ │ ▶ Kind           breakdown ▾                       │
│   groove-2     16 ███░░ │   Bars           16                                │
│   breakdown-1  16 █░░░░ │   Energy         ███░░░░░░░  3 rising (from arc)   │
│ ▶ breakdown-2  16 █▌░░░ │   Enters with    the tune alone (from energy) ▾    │
│   build         8 ███░░ │   Chords         the song's, 2 bars each ▾         │
│   drop-1       32 █████ │   In front       lead (from subgenre) ▾            │
│   outro        16 █▌░░░ │   Moving         arp, opening (from energy) ▾      │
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

The Composition tab on the main idea. This one is a tune, so the design's own
choices (shape, reach, ending) all apply; its picture is on the "breakdown
tune" row, as a melody's is.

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

#### House

A made-up track: D Dorian at 124, led by a chord stab, eight layers, seven
sections, 120 bars, 3:52.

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
│ ▶ Genre         Electronic ▾                   Tempo         124 (118-128)   │
│   Subgenre      house ▾                        Length        single ▾  3:52  │
│   Kind of song  led by a chord stab ▾          Name          song-1          │
│   Mood          bittersweet (from subgenre) ▾                                │
│   Scale         Dorian (from mood)                                           │
│   Key           D ▾                                                          │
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
│   intro        16 █▌░░░ │                                                    │
│   groove-1     16 ██▌░░ │ ▶ Arc            build and drop (from subgenre) ▾  │
│   groove-2     16 ███░░ │   Contrast       ██████░░░░  6  (from subgenre)    │
│   breakdown-1  16 █▌░░░ │   Starts with    stab, muffled (from subgenre) ▾   │
│   build         8 ██▌░░ │   The middle     one breakdown (from subgenre) ▾   │
│   drop-1       32 ████▌ │   Ends with      layers out (from subgenre) ▾      │
│   outro        16 █▌░░░ │   Changes every  8 bars (from subgenre) ▾          │
│   + (New)               │   Key changes    none (from subgenre) ▾            │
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
│   Song                  │ BREAKDOWN-1                                        │
│   intro        16 █▌░░░ │                                                    │
│   groove-1     16 ██▌░░ │ ▶ Kind           breakdown ▾                       │
│   groove-2     16 ███░░ │   Bars           16                                │
│ ▶ breakdown-1  16 █▌░░░ │   Energy         ███░░░░░░░  3 level (from arc)    │
│   build         8 ██▌░░ │   Enters with    kick and bass out (from energy) ▾ │
│   drop-1       32 ████▌ │   Chords         its own: Dm7 G7 Em7 Am7 ▾         │
│   outro        16 █▌░░░ │   In front       chop (from subgenre) ▾            │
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

The same section with Who plays opened; the switches are the schedule's column
for this section:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: song-1
┌───────┬──────┬────────┬─────────────┬───────┐
│ Genre │ Form │ Layers │ Composition │ Apply │
├───────┘      └────────┴─────────────┴───────┴────────────────────────────────┐
│   Song                  │ BREAKDOWN-1                                        │
│   intro        16 █▌░░░ │                                                    │
│   groove-1     16 ██▌░░ │   Chords         its own: Dm7 G7 Em7 Am7 ▾         │
│   groove-2     16 ███░░ │   In front       chop (from subgenre) ▾            │
│ ▶ breakdown-1  16 █▌░░░ │   Moving         stab, muffled (from energy) ▾     │
│   build         8 ██▌░░ │ ▶ - Who plays                                      │
│   drop-1       32 ████▌ │     pad          ▣      kick       □               │
│   outro        16 █▌░░░ │     stab         ▣      clap       □               │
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

The Composition tab on the main idea: two bars of sixteen steps, no hit on any
kick, the second bar the same but for one hit moved.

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



### 5.5 The four arcs as schedules, and a tune

From the electronic report, section 4.3 and 5.4: each made-up track's sections
with what changes at each first bar, and its schedule, a row a layer. These
are the pictures WIZ-59.26 proposes for the Apply tab.

Minimal techno. A terrace: nothing ever falls far. The whole middle is one
sound opening.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  2 level     bar   1: kick and soft closed hats
                                                alone
groove-1    16   ███░░░░░  4 level     bar  17: the bass enters
groove-2    16   ████░░░░  5 level     bar  33: the stab enters, muffled; the
                                                hats take their accents
groove-3    32   █████░░░  6 rising    bar  49: the clap enters; the stab
                                                opens slowly over all 32 bars
breakdown-1  8   ███░░░░░  4 level     bar  81: the kick and clap leave for 8
                                                bars; nothing else moves
groove-4    32   ██████░░  8 level     bar  89: the kick and clap return, the
                                                rim click enters, the stab is
                                                fully open
outro       16   ██░░░░░░  3 falling   bar 121: stab, bass and clap leave; the
                                                drums run out

136 bars at 130 = 4:11.
A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

stab     │··│··│▒▒│▓▓▓▓│▓│████│··│
bass     │··│██│██│████│█│████│··│
kick     │██│██│██│████│·│████│██│
clap     │··│··│··│████│·│████│··│
hats     │▒▒│▒▒│██│████│█│████│██│
perc     │··│··│··│····│·│████│██│
Energy   │22│44│55│6666│4│8888│33│   (0 stands for 10)
```

Big beat. A saw: 8-bar cuts to almost nothing, and full weight a beat later.
Sections are short and there are many.

```
section    bars  Energy                 what changes at its first bar
intro        8   ██░░░░░░  3 level     bar   1: the riff alone, muffled, with
                                                the chop
groove-1    16   █████░░░  6 level     bar   9: the drum break slams in with
                                                the bass; the riff half open
drop-1      16   ██████░░  8 level     bar  25: the riff fully open and
                                                driven, the stab on its
                                                accents
breakdown-1  8   ██░░░░░░  3 level     bar  41: drums and bass cut dead; the
                                                riff muffled, the chop
build        8   █████░░░  6 rising    bar  49: a snare roll from the break,
                                                the siren, the acid line
                                                creeping open
drop-2      32   ███████░  9 level     bar  57: everything, with the acid line
                                                on top
drums        8   ████░░░░  5 level     bar  89: the drum break alone with the
                                                chop: 8 bars to breathe
drop-3      16   ████████ 10 level     bar  97: everything, the riff doubled
                                                an octave up; the peak
outro        8   ███░░░░░  4 falling   bar 113: riff and drums, then a hard
                                                stop on the first beat

120 bars at 126 = 3:49.
A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

stab     │·│··│██│·│·│████│·│██│·│
riff     │▒│▓▓│██│▒│·│████│·│██│█│
acid     │·│··│··│·│▒│████│·│██│·│
chop     │█│··│··│█│█│····│█│██│·│
bass     │·│██│██│·│·│████│·│██│·│
break    │·│██│██│·│▓│████│█│██│█│
siren    │·│··│··│·│█│····│·│··│·│
Energy   │3│66│88│3│6│9999│5│00│4│   (0 stands for 10)
```

Trance. A valley and a wall: 32 bars without a drum, placed just before the
middle, and the peak straight after it.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  3 level     bar   1: kick, hats and the chord
                                                figure, muffled
groove-1    16   ████░░░░  5 level     bar  17: the off-beat bass and the clap
                                                enter
groove-2    16   █████░░░  6 rising    bar  33: the pad enters; the chord
                                                figure opens to half
breakdown-1 16   ██░░░░░░  2 level     bar  49: drums and bass leave; the four
                                                chords are heard held, two
                                                bars each
breakdown-2 16   ██░░░░░░  3 rising    bar  65: the tune enters alone over the
                                                chords: the main idea revealed
build        8   █████░░░  6 rising    bar  81: the roll doubles, the riser
                                                climbs, the tune shortens to
                                                its last 2 bars
drop-1      32   ████████ 10 level     bar  89: everything at once under the
                                                tune; the peak
outro       16   ██░░░░░░  3 falling   bar 121: tune and pad leave; the figure
                                                closes; drums and bass run out

136 bars at 138 = 3:57.
A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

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

House. A slope, one dip, a plateau: the groove is established before anything
is taken away, and the drop is long.

```
section    bars  Energy                 what changes at its first bar
intro       16   ██░░░░░░  3 level     bar   1: kick, hats and the stab's
                                                rhythm, muffled: the main idea
                                                from bar 1
groove-1    16   ████░░░░  5 level     bar  17: bass and clap enter
groove-2    16   █████░░░  6 rising    bar  33: the open hat enters; the stab
                                                opens to half
breakdown-1 16   ██░░░░░░  3 level     bar  49: kick, bass and every drum
                                                leave; held chords, the chop,
                                                the stab muffled
build        8   ████░░░░  5 rising    bar  65: hats return, the clap rolls
                                                and doubles, the stab opens
drop-1      32   ███████░  9 level     bar  73: everything at once, the stab
                                                fully open for the first time
outro       16   ██░░░░░░  3 falling   bar 105: harmony and bass leave; drums
                                                alone to the end

120 bars at 124 = 3:52.
A cell is 8 bars: █ in and open, ▓ half open, ▒ muffled, · out.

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

### 5.6 A movement on the same tabs

A made-up movement: sonata form in D major at 126 for a keyboard, twelve
sections, 284 bars with the first four played twice. The section words are
descriptions cut to the chart's 11 cells.

The Genre tab, with Meter and the ensemble in the right column:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: movement-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
│       └──────┴──────┴─────────────┴───────┴──────────────────────────────────┐
│ GENRE                                                                        │
│                                                                              │
│ ▶ Genre         Classical ▾                    Tempo         fast, 126 ▾     │
│   Subgenre      classical era ▾                Meter         4/4 ▾           │
│   Kind of piece sonata form ▾                  Length        usual ▾  9:01   │
│   Mood          bright (from subgenre) ▾       Ensemble      keyboard ▾      │
│   Scale         Major (from mood)              Name          movement-1      │
│   Key           D ▾                                                          │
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

The Form tab on the movement as a whole. The list has scrolled: closing-2 and
the coda are below:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: movement-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
│ ▶ Song                  │ THE MOVEMENT                                       │
│   theme-1      16 ███░░ │                                                    │
│   bridge-1     14 ███▌░ │ ▶ Arc            away and back (from subgenre) ▾   │
│   theme-2      24 ██▌░░ │   Contrast       ██████░░░░  6  (from subgenre)    │
│   closing-1    16 ███▌░ │   Starts with    theme at once (from subgenre) ▾   │
│   develop-1    12 ██░░░ │   The middle     development (from subgenre) ▾     │
│   develop-2    28 ███▌░ │   Ends with      a coda (from subgenre) ▾          │
│   develop-3    15 ███░░ │   Key changes    the form's own (from subgenre) ▾  │
│   return-1     16 ███▌░ │   12 sections, 284 bars, 9:01                      │
│   bridge-2     16 ███▌░ │   the first four play twice                        │
│   return-2     24 ███░░ │   keys: D, A, B minor, G   the peak: coda          │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   [  dec   ]  inc   ENTER  choose
  Bksp  from subgenre   PgUp  back   PgDn  next   Tab  to tabs
```

The Form tab on one section, the second theme, in the dominant:

```
 SONG WIZARD                       llamatron  set: tour.yml   ● unsaved changes
                                              song: untitled
 NEW SONG WIZARD: movement-1
┌───────┬──────┬──────┬─────────────┬───────┐
│ Genre │ Form │ Band │ Composition │ Apply │
├───────┘      └──────┴─────────────┴───────┴──────────────────────────────────┐
│   Song                  │ THEME-2                                            │
│   theme-1      16 ███░░ │                                                    │
│   bridge-1     14 ███▌░ │ ▶ Kind           second theme ▾                    │
│ ▶ theme-2      24 ██▌░░ │   Bars           24                                │
│   closing-1    16 ███▌░ │   Energy         █████░░░░░  5 rising (from arc)   │
│   develop-1    12 ██░░░ │   Enters with    a breath (from energy) ▾          │
│   develop-2    28 ███▌░ │   Chords         its own ▾                         │
│   develop-3    15 ███░░ │   Key            A (from key changes)              │
│   return-1     16 ███▌░ │   In front       upper part (from subgenre) ▾      │
│   bridge-2     16 ███▌░ │   Answered by    (none)                            │
│   return-2     24 ███░░ │   + Who plays    (set)                             │
│                                                                              │
│ PgUp < Back   PgDn Next >                                                    │
└──────────────────────────────────────────────────────────────────────────────┘

────────────────────────────────────────────────────────────────────────────────
  ESC  to tabs   ↑↓  move   ENTER  edit   A  add   C  copy   M  move
  Bksp  delete   L  listen   PgUp  back   PgDn  next   Tab  to tabs
```
