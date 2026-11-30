# The Song Wizard: Designs Not Yet Built

The design of the song wizard as it is to be built in Rust, from the music
theory notes (`.claude/notes/music_theory/`, cited by file and heading). It
replaces every earlier design of the wizard and its arranger. The retired
program's wizard (`.claude/notes/wizard/RETIRED_WIZARD.md`) is a reference,
never a target. The user's rules are in `.claude/features/SONG_WIZARD.md`
and win over anything here. Each section's heading starts with its idea's ID
in `.claude/features/WIZARD_IDEAS.md`. Every number is a starting value, tuned by ear.
Every name a person would see is a plain description until the user names
it, but for the names the user already gave.

## WIZ-1 The wizard in Rust: what it is for and what it makes

- WIZ-1.1 The wizard makes one song from a few choices: an ordinary song of
  the set, its tracks, patterns, scenes, clips and generators, every note
  open to the pattern editor and every decision visible on Arrange.
- WIZ-1.2 The song is heard as written and rehearsed, not assembled: one
  main idea heard early and returned to, sections that each do a job and
  differ from each other, joins the harmony sets up, a band that shares
  space and does a few things together, one arc with one peak, and an ending
  that ends (MUSICIANSHIP_MAP, "What Accompanying and Fixing Need").
- WIZ-1.3 It is a starting point a person enjoys untouched and then changes:
  a part is heard alone, made again alone, or edited by hand, and nothing
  else moves.
- WIZ-1.4 It is one composer with one method, and a genre is a preset of
  that method: its forms, its chords, its vocabulary of rhythms and figures,
  its band and its habits at the joins. No genre has a simpler writer of its
  own (MELODY, "The Objects of a Song's Melodies").
- WIZ-1.5 Rules give a song that is not bad; only the ear finds a good one.
  So every rule is a cost or a redraw, never a refusal of a person's choice,
  and listening sets decide the numbers (MUSICIANSHIP_MAP, "Four Kinds of
  Statement"; HOOKS, "What Makes a Hook Good").
- WIZ-1.6 It is built new from the notes. No part is ported line for line,
  no answer of the retired wizard is frozen or compared, and where a made
  song differs from the retired wizard's, the notes are the argument.
- WIZ-1.7 Two crates: `music_theory`, which holds what the notes state as
  rules a program runs (functions of chords, approach chords, line kinds,
  the loudness ladder, join choosing, the checks of WIZ-60) and knows
  nothing of the wizard; and `wizard`, which holds the chart, the writers,
  the players and the writing of the set. The page is in the tracker.
- WIZ-1.8 A genre's presets are data, a folder a genre and a file a
  subgenre, registered once; no writer names a genre.
- WIZ-1.29 Ideas designed under another idea's heading: WIZ-43, WIZ-45 and
  WIZ-55's chord items under WIZ-16; WIZ-31, WIZ-33 to WIZ-37, WIZ-41,
  WIZ-42, WIZ-44 and WIZ-48 under WIZ-28; WIZ-25 and WIZ-50 under WIZ-26;
  WIZ-23, WIZ-24 and WIZ-39 under WIZ-21; WIZ-27 and WIZ-30 under WIZ-47;
  WIZ-10, WIZ-13 and WIZ-17 under WIZ-58; WIZ-4, WIZ-8, WIZ-9, WIZ-12 and
  WIZ-18 under WIZ-59. WIZ-56 to WIZ-60 are new ideas: the chart; forms by
  family; joins and what the band does together; the wizard's pages; the
  musical checks.

## WIZ-56 The chart: one plan of the song that every player reads

- WIZ-56.1 Three things are kept apart. The choices: what a person or the
  subgenre chose, each with where it came from. The chart: the song's own
  material. The performance: what each player makes of the chart, written
  as patterns and generators. A song is made again with other choices
  without losing its chart, and with other players without losing its tune.
- WIZ-56.2 The chart is a band's number chart with the tune written in
  (BAND_INTERPLAY, "House Bands and Session Players", number charts): the
  frame (key, mode, tempo, meter, feel); the form, each section with its
  kind, bars, lines and which return it is; each section's chords as
  degrees, with its ending type and its marks (a chord struck once and left
  to ring, a push, a stop); the melodies, named, which sections point at;
  the main idea; the register plan; and for each section its Energy, its
  direction, who is in front, who answers, who is in, and the join into it.
- WIZ-56.3 Every player reads the same chart, which is what lets parts
  lock, leave room and land together; no player is written from another
  player's notes (JAM, "Playing a Song: A Shared Plan").
- WIZ-56.4 The chart is written in one order, each step reading only the
  steps before it: (1) the frame and the kind of song, drawn whole;
  (2) the form; (3) the Energy of each section; (4) the harmony, section by
  section, then each section's ending; (5) the main idea; (6) the other
  melodies, the chorus's body first, then verse, pre-chorus, bridge;
  (7) what differs at each return; (8) the intro, the re-intro and the
  ending, which quote what exists; (9) the band's parts; (10) the joins
  and the figures played together; (11) loudness, timing and phrasing
  (MELODY, "The Objects of a Song's Melodies"; SONG_STRUCTURE, "Intros as
  Shapes", last item).
- WIZ-56.5 Where a riff leads the song, the riff is written at step 4,
  before the chords it implies, and the singing is written into its gaps
  (ARRANGING_ADVICE, Q15; HOOKS, "What Makes a Hook Good", last item).
- WIZ-56.6 A subgenre holds several kinds of song, each with a share. A song
  is one kind drawn whole, never a blend: riff-led or chord-led, sung or
  instrumental, with its own form family, chord family and band
  (ARRANGING_ADVICE, Q24, item 13; README, "Measuring, and Weighting").
- WIZ-56.7 Every draw has a named source of its own under the song's seed
  (the hook's notes, the verse's rhythm, the drummer's fills), so that
  making one thing again never moves another. The seed is never shown.
- WIZ-56.8 Each writer draws, checks its result against the rules of its
  section of this file, and draws again a bounded number of times, keeping
  the best; it never fails to make a song.
- WIZ-56.9 What the wizard writes plays the same notes at every play: no
  generator that draws at play time is used but a Musician's Looseness of
  loudness. A varied answer or fill is written out, not left to chance.
- WIZ-56.10 Something happens once: at most one bar added or dropped, one
  silence of the whole band, and one surprise in a song, each placed at a
  moment the form wants an event (PLAYER_STYLE, "When to Break a Rule").
`
## WIZ-57 Forms, and the job of each kind of section

- WIZ-57.1 A subgenre draws its form from a family, by share: verses in a
  row with a refrain line and a break; verse and chorus; verse, chorus and
  a middle (a bridge, a solo, or both); thirty-two bars with a middle
  eight; chorus first; one vamp with sections made by who plays; and
  intro, build, drop, breakdown, outro. Each family uses its own words on
  the page (SONG_STRUCTURE, "Shapes of Whole Songs", "Measured: Structure
  by Genre"; ARRANGING_ADVICE, Q24, item 5).
- WIZ-57.2 A kind of section is a role that gives defaults, never the
  identity of a melody (SONG_STRUCTURE, "Long Pieces in Several Parts").
  The jobs: a verse tells, low, busy and open at its end; a pre-chorus is
  a ramp that returns the same each time; a chorus states the main idea
  and arrives home; a bridge comes once, late, to make the last chorus
  fresh; a solo puts an instrument in the singer's place over a section's
  chords; an intro sets tempo, key and mood and differs from the first
  verse; a re-intro resets after a chorus; an ending resolves.
- WIZ-57.3 Lengths are counted in seconds and in passes of the chord loop:
  a verse 20 to 30 seconds, a chorus 15 to 25, a bridge 12 to 20, each two
  or four passes of its loop. The twelve-bar forms stay twelve at any
  tempo; dance music keeps blocks of 8, 16 and 32 (ARRANGING_ADVICE, Q22).
- WIZ-57.4 A second verse is half its first where the first is 16 bars, in
  rock, pop and soul alone. A chorus is as long as its verse or half of
  it, never longer the first time; the last may double (SONG_STRUCTURE,
  "What Makes a Chorus Good").
- WIZ-57.5 The main idea is heard within 30 seconds and the first chorus
  starts by bar 16 to 24. An intro runs under about 8 seconds unless its
  shape needs a statement and an arrival; a dance build is 8 bars, since
  nobody mixes into a song made to be heard (SONG_STRUCTURE, "Intros of a
  Listening Demo", "Measured: Chart Songs by Decade").
- WIZ-57.6 A longer song has more material, never longer repeats: the
  short length is the family's plainest form; the middle length adds the
  pre-chorus and the middle the subgenre favors; the long one adds a full
  second verse, both a bridge and a solo, a doubled last chorus and a
  play-out.
- WIZ-57.7 A pre-chorus is offered in every song genre and is in the
  default form by the subgenre's share: rare in roots styles, where the
  verse's last line turns around instead (SONG_STRUCTURE, "The
  Pre-Chorus").
- WIZ-57.8 The first pass may hold something back: the first chorus is
  modest, and the first verse is the sparsest full section of the song
  (SONG_STRUCTURE, "Intro Into the First Verse", headroom).
- WIZ-57.9 A bar added before a chorus, to make a listener wait, is drawn
  by a small share in the subgenres that have it and counts as the song's
  one irregular bar (PHRASING, "Loose Verse, Tight Chorus").

## WIZ-16 Harmony: families, each section's chords, and the ending of each

- WIZ-16.1 Each subgenre draws its progressions, with shares and a long
  tail, from its own harmonic family, never one list for a genre. Flat-side
  chords (bVII, bIII, bVI) and sharp-side minors (ii, iii, vi) are not
  mixed in one loop. A verse of two chords is normal (HARMONY, "Measured:
  Chords by Genre", "Measured: Rock Harmony, Chord by Chord").
- WIZ-16.2 The mood a person chooses picks the mode and the part of the
  family used, and the scale is shown as coming from the mood: major;
  major with the flat seventh; minor with the raised sixth; natural minor;
  the blues mixture. A mode is carried by one or two marker chords
  (HARMONY, "Modes in Rock and Pop"; ARRANGING_ADVICE, Q20).
- WIZ-16.3 Sections have harmonic jobs. A verse circles home. A pre-chorus
  leaves the verse's loop, avoids home, changes twice as fast and ends
  held on V or IV. A chorus arrives home on its first bar, or withholds
  home until the main idea lands. A bridge starts off home (IV, vi, bVII
  or bVI by family), uses none of the chorus's progression, keeps home off
  its strong bars and ends on V, held (HARMONY, "Sections and chords";
  SONG_STRUCTURE, "What Makes a Bridge a Bridge").
- WIZ-16.4 Home is made audible by placement: in a verse and a chorus the
  home chord falls on the first or third bar of a four-bar group and lasts
  longest. A loop that keeps home on weak bars is used only where the
  family has it, and is marked in the chart as meant (HARMONY, "Measured:
  Rock Harmony", the home chord).
- WIZ-16.5 Every section has an ending type: closed (on I), open (on a
  chord that wants to move) or loop (wherever the loop ends). The last bar
  or half bar is then set from the next section's first chord
  (ARRANGING_ADVICE, Q7). This is the largest single gain over the retired
  wizard.
- WIZ-16.6 The approach chord is drawn by the family's shares: V; V
  suspended and resolved; IV; bVII; bVII then IV; bVI then bVII; I made a
  dominant before IV; the dominant of the dominant; a walk in the bass; a
  half step above. In minor the V is major or bVII is used (ARRANGING_ADVICE,
  Q7, the table; WIZ-43).
- WIZ-16.7 No approach is written in loop music, punk, modal rock or a
  funk vamp: there the loop carries on and texture marks the join.
- WIZ-16.8 A chorus that shares its verse's loop is allowed and is marked
  in the chart, so that the melody and the band carry the contrast and the
  checks of WIZ-60 expect it there.
- WIZ-16.9 Chords change once a bar or every two bars, and may quicken in
  a section's last two bars. Two chords in a bar and a chord over two bars
  are both written.
- WIZ-16.10 The plagal habits are kept as marks of the chart in the
  families that have them: the band hitting IV on a phrase's fourth bar
  and stopping while the voice runs on; a long IV to I at the close
  (HARMONY, "Measured: Rock Harmony", plagal idioms).
- WIZ-16.11 A song's first key suits the band: E, A, D or G where guitars
  lead; F, B flat or E flat where horns do (ARRANGING_ADVICE, Q24, item 8).
- WIZ-16.12 Chord players are voiced near each other between C3 and C5,
  under the tune; nothing but the bass sounds below C3, and no third
  sounds below C3 (ARRANGING_ADVICE, Q19).

## WIZ-28 Melody and hooks: one design for a song

- WIZ-28.1 A song has one main idea, of a kind the song's kind gives: a
  sung hook; a refrain line that closes each verse; a riff; an
  instrumental theme; a looped cell. It is written first and everything
  else is written to make it land (SONG_STRUCTURE, "Long Pieces in Several
  Parts"; HOOKS, "What Makes a Hook Good").
- WIZ-28.2 Rhythm before pitch, in every line. A line starts as a count of
  syllables and a pattern of stresses, written on the beat, the last
  stress the longest note; pitches are found for it afterwards (PHRASING,
  "Stress Without Words"; ARRANGING_ADVICE, Q24, item 1). Nothing of this
  is shown.
- WIZ-28.3 Early notes are a pass of their own: chosen stresses are pulled
  an eighth early, a sixteenth only under 120 BPM, the pulled note fitting
  the chord of the beat it belongs to. The share is the style's: none in a
  march or a hymn, 5 to 15 percent in a ballad, 15 to 30 in pop and rock,
  more in funk and soul (PHRASING, "Stress Without Words", "Loose Verse,
  Tight Chorus").
- WIZ-28.4 Each line's last note and peak are chosen first and the line is
  written toward them; a motif of three to seven notes comes first, the
  plan second, and steps only fill between planned notes. One rhythm cell
  is drawn for a section and used in most of its lines (MELODY, "What
  Makes a Melody Good").
- WIZ-28.5 A sung hook is two bars, a figure and its answer. The figure
  has three to seven notes on three or four pitches within a sixth, at
  most one leap, something inside it that repeats, and one odd detail,
  exactly one. Its last note is its longest, half a bar or more, a note of
  the chord on a strong beat or just ahead of one, and the highest note of
  the song. The answer is lower and ends in a breath (HOOKS, "Building a
  Sung Hook"; ARRANGING_ADVICE, Q13).
- WIZ-28.6 A hook is drawn from a family of shape and a family of rhythm,
  by the subgenre's shares, so that two takes differ in kind: one note and
  a neighbor; up to a peak and down; falling; a leap then steps back; two
  notes rocking; a cell repeated a step higher; short notes into one long
  note (ARRANGING_ADVICE, Q13).
- WIZ-28.7 A chorus is the frame that shows the hook. The hook is at its
  edges, the first line or the last, best both, two to four times, the
  same but for a changed ending; the second statement's answer may rise;
  the other lines are plainer, lower and run, never a second catchy
  figure. The last line comes down home, held, with a bar of space (HOOKS,
  "The Hook and Its Chorus"; PHRASING, "Line Kinds for a Program").
- WIZ-28.8 A chorus ends on a note of the home chord; the last chorus ends
  on the home note, the song's longest note, after one extra line or bar
  that delays it (PHRASING, "Hooks, Answers and Builds", the ending).
- WIZ-28.9 A verse has a motif of its own and is the chorus's opposite in
  behavior: lower and narrower, busier, starting after the beat or with a
  pickup, ending open. It stays under the hook's top note, and it does not
  use the hook's rhythm. It may borrow one small feature of the hook once,
  late (MELODY, "What Makes a Melody Good"; HOOKS, "The Hook and Its
  Chorus").
- WIZ-28.10 The lines of a section follow its kind: a verse as a long line
  and a tag, or matched pairs in plain styles; a pre-chorus as two lines
  of one rhythm, the second higher, the units shortening, a held last note
  and a beat's gap; a chorus as hook, answer and running line, twice, and
  a tag; a bridge as cells, calls and answers, a question and a lead-in
  (PHRASING, "Line-Length Patterns", "Density and Contrast Between
  Sections").
- WIZ-28.11 How tightly a section holds to the beat and the chords is one
  value a kind of section, set by the subgenre, a verse loose and a chorus
  tight: it moves together the share of early notes, how far the tune may
  rest off the chord, whether its notes take the chord's own tones, and
  how many lines start on the beat. It has no field (PHRASING, "Loose
  Verse, Tight Chorus"; MELODY, "Measured: The Rock Tune Against Its
  Chords").
- WIZ-28.12 In the roots and blues-based subgenres a tune on 1, b3, 4, 5
  and b7 over major chords is drawn by the subgenre's share, and a tune
  centers on 1 or on 5, not both (MELODY, "Measured: The Rock Tune").
- WIZ-28.13 A register plan holds across the song: verse low to middle,
  pre-chorus rising, chorus highest, bridge somewhere unused. The song's
  highest note is in the hook; only a bridge or the last chorus may pass
  it, once. A sung tune stays within about a tenth.
- WIZ-28.14 A bridge has a budget of two or three contrasts, one of
  harmony, one of texture and at most one of melody; tempo, key center,
  the core players and the groove family stay. Its tune takes a rhythm
  from the verse with new pitches, as the thread back. In a loud song it
  drops; in a quiet or level song it rises and may be the peak. The
  subgenre names its kind: a middle eight, a new vamp, a breakdown, the
  solo, or none (ARRANGING_ADVICE, Q8).
- WIZ-28.15 A solo takes the shape the subgenre favors: a climb that ends
  on its peak and hands to the chorus; an arc; the tune decorated; a call
  and its space; one lick varied; a figure over a vamp. It speaks in
  sentences of two bars with rests, lands notes of the chord on strong
  beats, and begins by quoting the hook's rhythm. Its ornaments are notes
  alone: a grace note into a note, a ghost, a fall (ARRANGING_ADVICE, Q9;
  LEADS, "The Core Theory: Target Notes", "The Arc").
- WIZ-28.16 A return differs by recipe, never by chance. A chorus keeps
  its tune exactly and changes by dressing. A later verse keeps its
  contour, its peaks and its line endings and changes pickups and a few
  notes. The last chorus is lifted: an extension, a higher last statement,
  a held last note. A hook's first three or four notes and its rhythm
  never change (MELODY, "The Objects of a Song's Melodies", the ways a
  return differs; ARRANGING_ADVICE, Q14).
- WIZ-28.17 A harmony voice a third or a sixth from the hook joins from
  the second chorus, on the hook alone.
- WIZ-28.18 A riff is rhythm first, written on the drum bar: one or two
  bars, three to five pitches around the root, low, a strong first beat
  and syncopation after it, shaped as a figure three times and a
  turnaround, or a call and its answer. It is exact every time; what
  varies is where it plays and in what form (HOOKS, "The Instrumental
  Riff-Hook"; ARRANGING_ADVICE, Q15).
- WIZ-28.19 A song carries a main idea and at most one more: a riff beside
  a sung hook, or a short chanted tag after the chorus. The second differs
  from the first in rhythm before pitch, stays under its top note, and
  thins while the first sounds. Two catchy figures never sound at once
  (HOOKS, "More Than One Hook", "The Hook and Its Chorus").
- WIZ-28.20 The main idea outside the chorus: an instrument states it in
  the intro where a tune leads, and the riff opens the song where a riff
  leads; it is absent from the verse and the bridge; the ending shortens
  it to its last notes or states it once plainly (ARRANGING_ADVICE, Q14).
- WIZ-28.21 The same writer serves an instrumental: the theme is more
  distinctive in rhythm, ranges wider and runs longer, and may pass
  between players.
- WIZ-28.22 A hook that happens to resemble a known tune is answered by
  making it again; nothing is compared with any existing work.

## WIZ-26 Rhythm and groove: the drummer and the feel

- WIZ-26.1 The drummer's part is written as jobs, not notes: time, the
  backbeat, the kick, color, and punctuation, each piece of the kit on a
  track of its own (MUSICIANSHIP_MAP, "Groove").
- WIZ-26.2 Kick and bass are one instrument. The kick bar is drawn first
  from the subgenre's vocabulary; the bass's main notes land on kicks, and
  kicks under a long bass note are thinned. In dance music the two take
  turns instead (RHYTHM_AND_GROOVE, "Kick and bass"; BASS_LINES, "With the
  kick").
- WIZ-26.3 Where a riff leads, the kick takes the riff's accents and the
  rest of the kit plays as ever.
- WIZ-26.4 Bigger is not busier. As a section grows the time-keeping hand
  plays fewer, heavier notes: closed eighths, then open eighths or the
  ride, then quarters on a crash. The surface changes with the section and
  the groove holds for the whole section (ARRANGING_ADVICE, Q2, drums;
  RHYTHM_AND_GROOVE, "Change the surface, keep the groove").
- WIZ-26.5 Each genre keeps its own way of rising: sixties pop in its
  percussion layer, soul in a companion on the backbeat, funk in accents
  and ghost notes over an unchanged groove, disco in the hats, blues in
  loudness alone (ARRANGING_ADVICE, Q2).
- WIZ-26.6 Fills follow the weight of the join: a marker every four bars,
  a beat or two at eight, half a bar to a bar into a new section, the
  biggest into the last chorus. A fill lasts half a second to two seconds
  by the tempo, lands on the next first beat with crash and kick, and is
  never the same twice running (RHYTHM_AND_GROOVE, "Fills", "Fills and
  Form, at Length"; ARRANGING_ADVICE, Q6).
- WIZ-26.7 A fill may be less: a bar of kick alone, or silence.
- WIZ-26.8 Loudness is the instrument: every part has accents, ordinary
  strokes and ghosts, placed by the beat and the phrase and never at
  random. Ordinary playing is written at 80 to 100, accents above, and the
  top is kept for the last chorus. Ghost notes come by the subgenre's
  share (RHYTHM_AND_GROOVE, "Swing by Subdivision and the Velocity
  Ladder", "Measured: Drum Kits by Style"; ARRANGING_ADVICE, Q24, item 3).
- WIZ-26.9 Swing goes on the busiest subdivision a part is written in, and
  kick, bass and hats share one grid. The song takes the factory groove
  nearest the subgenre's swing; a style written in triplets swings as
  written.
- WIZ-26.10 Timing is tight unless the subgenre has a looser groove. Each
  player keeps to one side of the beat, set on the track's own Rush and
  Drag, which do nothing until set.
- WIZ-26.11 A machine plays exactly on the grid, with accents in place of
  ghost notes, in the electronic subgenres and the subgenres that used
  one (DRUM_MACHINES).
- WIZ-26.12 Each drummer has two or three fills and one marker of the
  player's own, drawn from the song's seed in the subgenre's vocabulary,
  which recur through the song (ARRANGING_ADVICE, Q17, signature cells).
- WIZ-26.13 A drum solo is a theme on the snare, the theme moved round the
  kit, a build, a peak and a bar that plays the band in (RHYTHM_AND_GROOVE,
  "How Drum Solos Are Built").

## WIZ-21 The band: roles, states and how players share space

- WIZ-21.1 A band is roles: the tune, the answer, the chords, the bass and
  the time, with a pad or a color at most. Each player has one job and one
  home register; a role may pass between players from section to section
  (BAND_INTERPLAY, first section, "What to take from all three").
- WIZ-21.2 A player has four or five states, "out", "light", "medium",
  "strong" and "full", and each state is a different thing to play, drawn
  from the subgenre's vocabulary for the instrument, never one figure
  scaled: a bass holds roots, then plays the kick's rhythm with an
  approach note, then pumps eighths; a guitar picks, chugs muted, strums
  open, rings (ARRANGING_ADVICE, Q2, the tables).
- WIZ-21.3 Each player has change points of its own, so the band never
  changes all at once, and a steady player changes only twice in a song
  (ARRANGING_ADVICE, Q1, "Stagger the thresholds").
- WIZ-21.4 A player is a type, which chooses a family of figures and
  bundles the traits that go together: one who anchors, one who is busy,
  one who is melodic, one who leaves most out, one who shows off. With it
  go two or three signature figures from the seed and a profile of
  loudness and placement. The type is the one choice a person makes about
  a player's character (ARRANGING_ADVICE, Q17, Q18).
- WIZ-21.4.1 The types, what each is and what each is called, are
  discussed with the user before any building starts.
- WIZ-21.5 The tune has right of way: while it sounds, nothing else plays
  in its register, and accompaniment is written under it at about four
  fifths of its loudness (ARRANGING_ADVICE, Q19, rule 4).
- WIZ-21.6 One answerer at a time. The first verse has no answers; an
  answer starts after the tune's line has landed and is out before the
  next; the job rotates by section, and answers are written anew at each
  return and grow busier as the song builds (BAND_INTERPLAY, "Call and
  answer"; ARRANGING_ADVICE, Q4, Q19, rule 5).
- WIZ-21.7 One busy chord part at a time: where two chord instruments
  play, the subgenre pairs them, one chopping and one holding. One pad at
  most. A keyboard plays nothing below C3 where there is a bassist.
- WIZ-21.8 One fill at a time: at a phrase's end the drummer fills or the
  bass runs, never both.
- WIZ-21.9 Doubling is on purpose: bass and guitar on a riff in octaves,
  horns in unison on the hook at the top, a second instrument on the tune.
  Two parts a step apart in one register by accident are prevented.
- WIZ-21.10 Who is in follows the section's size: one or two players at
  the bottom, three or four in the middle, five or six high, everyone at
  the top; horns and backing voices are silent for whole sections,
  usually the first verse (ARRANGING_ADVICE, Q19, rule 9; Q2, horns).
- WIZ-21.11 Chord instruments share a budget of note starts a bar, by the
  section's size; over it, the player of least priority is thinned.
- WIZ-21.12 Toward a riff each player has a role: plays it, doubles it an
  octave away, hits its accents, or stays out. Under singing the riff
  simplifies, to fewer notes, muted, or its first half, and it is whole in
  the intro, between sung lines and after the chorus (BAND_INTERPLAY, "A
  Riff Belongs to the Song").
- WIZ-21.13 The bass's way is the subgenre's home way or a neighbor of it,
  and may change by section: held roots under a verse, pumping eighths
  under a chorus. Its last beat before a chord changes leads in, by a half
  step, a scale step or the new chord's fifth (BASS_LINES, "What Every
  Bass Line Decides", "Choosing a Way").
- WIZ-21.14 Genre tells are designed against: in rock, every change on the
  first beat for every player; in sixties pop, a busy beat and a root-bound
  bass; in soul and funk, parts that each sound complete alone; in blues,
  a lead with no space and no answer (ARRANGING_ADVICE, Q23, the tells).
- WIZ-21.15 An instrumental gives the tune to the subgenre's lead
  instrument, moves the answering to another player and drops the backing
  voices. One guitarist both answers between the sung lines and takes the
  solo (BAND_INTERPLAY, "In an instrumental").

## WIZ-47 Energy, with size, busyness and tension inside it

- WIZ-47.1 A section has one visible number, Energy, 1 to 10, and a
  direction: level, rising or falling. No player reads Energy directly
  (ARRANGING_ADVICE, Q1).
- WIZ-47.2 Inside, each subgenre turns Energy into Size (loudness,
  thickness, sustain, width of register, how many play) and Busy (notes a
  bar, subdivision) by a pair of curves: a ballad's Size climbs while its
  Busy hardly moves; punk is flat and high in both; funk grows by adding
  players; a dance track grows by layers and open hats.
- WIZ-47.3 Tension is a third value the chart keeps and nobody sets: it
  rises with harmony held away from home, with syncopation and density,
  and with an odd length. It lets a bridge be quiet and uneasy and a
  chorus loud and settled, and it chooses between a build and a plain
  pickup at a join (SONG_STRUCTURE, "Tension Is Not Energy"). It has no
  field in the first build; one is added only once it is heard to need
  one.
- WIZ-47.4 A song's Energy comes from an arc, the subgenre's by default:
  rising in steps with one drop before the last rise; one long climb;
  starting big and dropping to the verse; loud choruses and quiet verses;
  a player added each section; build and drop, twice; one long breakdown;
  a step higher each chorus of a twelve-bar form; a peak and a quiet
  close; a swell and a fade; and level, for techno and funk, with small
  variation inside it (ARRANGING_ADVICE, Q3).
- WIZ-47.5 Contrast, one value for the song, stretches or squeezes the
  arc about its middle: what is heard is the step between sections, not
  the level.
- WIZ-47.6 There is one peak, at the last chorus unless the arc says
  otherwise, and a drop before it for the rise to come from. A stripped
  first pass of the last chorus is a switch over any arc.
- WIZ-47.7 Energy never rewrites a tune: it changes who plays, each
  player's state, the doubling and the loudness.
- WIZ-47.8 A section is lifted by adding one or two things, never
  everything: of more players, a fuller state, an open cymbal and harder
  strokes, the plan spends at most two at a boundary, so a chorus never
  arrives too loud and nothing is corrected afterwards (SONG_STRUCTURE,
  "What Makes a Chorus Good").
- WIZ-47.9 At each return one or two things are added and last the whole
  section, in this order of notice: a percussion layer, the bass moving
  more, a doubling, a counter-line, a wider register, a new instrument.
  Verse 2 keeps one thing from chorus 1 (ARRANGING_ADVICE, Q4).
- WIZ-47.10 The last two bars of each verse differ, since each leads
  somewhere else.
- WIZ-47.11 In the band genres a chorus may play one or two percent
  faster and the ending may slow; never in the electronic genres
  (ARRANGING_ADVICE, Q24, item 6).

## WIZ-58 Joins, starts, endings, and what the band does together

- WIZ-58.1 Every boundary has a join, chosen from seven things: how far
  and which way the Energy moves; which boundary it is; the join used
  last, never the same twice running; the tempo, since a join is sized in
  seconds; the chord the section ends on; whether the tune has pickup
  notes, which a busy fill would cover; and the subgenre's own list of
  what belongs and what sounds wrong (ARRANGING_ADVICE, Q5, Q6).
- WIZ-58.2 A join is harmony, rhythm and texture at once: the approach
  chord of WIZ-16.5, the fill or the silence, and who drops out or enters.
  A boundary with no change of Energy still gets a small marker.
- WIZ-58.3 The join out of the bridge and into the last chorus is the
  song's largest; the join into the first chorus is modest.
- WIZ-58.4 Rising joins: fill and crash; a build (snare on every beat,
  toms, a rising bass, a swell); a drop-out and crash; a pickup; stop and
  slam; a push; stops; a walk in the bass; and straight in. Falling joins:
  a hard drop; a ring over; a drop to one player; a tail and a breath; a
  re-intro; and straight in (SONG_STRUCTURE, "Verse Into Chorus", "Chorus
  Into Verse", "Out of the Bridge").
- WIZ-58.5 The band does things together, as marks of the chart that
  every player in the section reads in the same bar: a push, the next
  chord an eighth early with bass, chords, kick and crash at once; stops,
  two to four accents together in a last bar; a chord struck once and left
  to ring; stop time, beat one and silence under the tune; and the one
  silence of WIZ-56.10 (RHYTHM_AND_GROOVE, "Pushes Ahead of the Bar";
  ARRANGING_ADVICE, Q24, item 2).
- WIZ-58.6 An intro is a known shape with two or three things adjusted: a
  count or fill and straight in; the riff alone, then the band on the
  riff; the main idea stated by an instrument, then a drop to the verse's
  groove; a vamp with a lick over it; a layered build; a prelude and then
  the hit; the turnaround from the top; chorus first. The subgenre has its
  own (SONG_STRUCTURE, "Intros as Shapes").
- WIZ-58.7 An intro differs from the first verse in at least one of
  density, level, register or material. Holding the bass back for the
  verse is the first device tried.
- WIZ-58.8 An intro's exit follows its shape: a fill and crash after a
  riff, a prelude or a turnaround; a drop to bass and drums after an intro
  at the chorus's level; a stop with a beat of silence; a build on a held
  chord; or carrying on under the verse after a vamp or a layered build,
  the player who stated the main idea stopping for the singer.
- WIZ-58.9 What opened the song returns with no field: a riff or a stated
  main idea comes back as a re-intro of two or four bars after the first
  chorus; a prelude returns only as the ending; a layered build returns
  reversed. Each return is an ordinary section a person edits or deletes.
- WIZ-58.10 An ending is the subgenre's, resolved before its last note: a
  held chord with a crash; a hard stop; a big finish; a tag, the last line
  two or three times, with a turn to vi before the true close; a slowing
  into a held chord; players leaving one at a time; the opening riff
  alone; a turnaround walked down; or a vamp that fades with something
  still changing in it (SONG_STRUCTURE, "How Songs End", "Into the
  Ending").
- WIZ-58.11 An ending mirrors its start: layers in, layers out; riff
  first, riff last.

## WIZ-2 Electronic genres: their own model, on the built-in synths

- WIZ-2.1 An electronic song is not verse and chorus. Its sections are
  intro, build, drop, breakdown and outro, in blocks of 8 and 16 bars; its
  form is the schedule of which layer enters or leaves at which block; its
  joins are a kick taken out, a snare roll doubling its speed, a filter
  opening and a bar without drums, never a tom fill (ELECTRONIC, first
  section; ARRANGING_ADVICE, Q5, the table).
- WIZ-2.2 Repetition is exact and one thing changes at a time; timing is
  on the grid; loudness hardly changes. Variation and loose timing are the
  tell of a machine pretending to be a band (ARRANGING_ADVICE, Q23).
- WIZ-2.3 The main idea is the subgenre's: the rhythm of a chord stab; a
  bass line; a one-bar figure on one or two pitches with a slow change of
  tone; an octave bass under a bright lead; a chord figure whose top notes
  trace a slow tune; a line made by which notes are loud, short or tied.
  A rhythm, an accent pattern or a controller's shape may be the hook
  (ARRANGING_ADVICE, Q16).
- WIZ-2.4 Figures of 3, 5 or 7 steps against 16 are a choice of the
  subgenre, written as patterns of that length.
- WIZ-2.5 The synth-pop kinds are songs and use the song model, with a
  machine drummer.
- WIZ-2.6 The band is made on the built-in synths, each part given an
  engine chosen for its job; General MIDI sounds only where FluidSynth is
  installed and a person asks. A line on the Apply tab says what kind of
  sound each part wants.
- WIZ-2.7 The kick and bass switched on and off as one belong to the dance
  subgenres that have it, each researched before it is given; a subgenre
  with no drums has none.

## WIZ-59 The wizard's pages

- WIZ-59.1 Five tabs, in the order the decisions depend on each other:
  Genre, Form, Band, Composition, Apply, which moves Form ahead of Band
  and Composition; `docs/WIZARD.md` says the new order once the page is
  built. Only Genre must be visited: a
  genre and a subgenre make a whole song, and every other field arrives
  filled with the subgenre's choice, shown with where it came from.
- WIZ-59.2 Genre: Genre; Subgenre; the kind of song, the subgenre's kinds
  with "any" first; Mood (bright, bittersweet, dark, tense), with the
  scale shown as coming from it; Key; Tempo, with the subgenre's range;
  Length (short, single, extended), with the time it makes; Instrumental,
  where the genre has a singer; Name.
- WIZ-59.3 Form: Arc; Contrast; Starts with; The middle (bridge, solo,
  breakdown, bridge and solo, none); Ends with; then a chart of the
  sections, a bar for each section's Energy, in the genre's own words.
- WIZ-59.4 A section of the Form tab's list holds: Kind; Bars; Energy and
  its direction; Enters with, the join, marked as coming from the energy
  until changed; Chords, the song's until given its own; In front; Answered
  by; and a switch for each player. Sections are added, copied, moved and
  removed. No other change of a section is offered.
- WIZ-59.5 Band: the band's size (stripped, full band, wall of sound);
  Performance, from tight to loose; Sounds; then a row for each player: in
  or out, the type of player, what the player plays, and the sound. The
  drums add person or machine and the kit's pieces.
- WIZ-59.6 Composition: Chords, the progression by name with its numerals
  and each section's chords in the key, the subgenre's own first; the main
  idea, with its kind and who carries it; and a panel for each melody the
  form has. No panel holds a gauge of note-to-note motion (MELODY, "How a
  Writer Thinks About a Song's Melodies", last item).
- WIZ-59.7 A melody's panel holds its picture, as the piano roll draws
  notes, a line saying whether the wizard or a person wrote it, and Listen,
  Listen With Band, Another Take and Edit Notes. Listen plays a hook twice
  in a row, and offers it in place, after the verse's last two bars.
- WIZ-59.8 Another take of the main idea asks which: the same rhythm with
  new notes, the same notes with a new rhythm, or something else. The
  main idea alone has five plain choices that steer a take: its shape,
  where it starts against the beat, how many notes, how high it reaches,
  and whether it ends settled or hanging (HOOKS, "What Makes a Hook Good";
  ARRANGING_ADVICE, Q12).
- WIZ-59.9 Edit Notes opens the pattern editor on the melody's pattern.
  Notes a person wrote are never rewritten; what depends on them, the
  intro's statement and the ending's, is written from them.
- WIZ-59.10 Listen is for small parts: a hook, a melody, a section, a
  join (the last two bars of one section and the first two of the next).
  While its sound plays the button reads Stop, at the same width. The
  whole song is heard on Arrange.
- WIZ-59.11 Apply: a summary to read, with the chart of sections and each
  player's sound, then Apply, which is one undo step and shows Arrange.
- WIZ-59.12 Nothing on any tab asks for a chord numeral's function, an
  interval, a share, a swing percentage, a velocity or a register number
  (ARRANGING_ADVICE, Q20, "Never show that person").
- WIZ-59.13 The wizard never warns, notes or refuses when a choice makes
  the main idea rare or absent.
- WIZ-59.14 Each tab is drawn for the user before it is built, and the
  user names what it shows.
- WIZ-59.15 Back and Next are one line under the tab box,
  `PgUp < Back   PgDn Next >`, each its key and then its name, so that the
  panels have 11 rows at 80x24.
- WIZ-59.16 The Form tab's list is the chart: "Song" first, for the
  song's own settings, then a row for each section with its bars and a bar
  for its Energy, then `+ (New)`.
- WIZ-59.17 A melody's panel shows its buttons with their keys: `L`
  Listen, `B` With Band, `T` Another Take, `E` Edit Notes; the main idea's
  panel has the first three.
- WIZ-59.18 The Genre tab's fields stand in two columns: Genre, Subgenre,
  the kind of song, Mood, Scale and Key; then Tempo, Length, Instrumental
  and Name.
- WIZ-59.19 The drawings of every screen, in order, are under WIZ-59 in
  `.claude/features/WIZARD_IDEAS.md`.

## WIZ-40 How a song is written into llamatron's objects

- WIZ-40.1 Tracks, in order: the muted guide tracks `CHORDS` and `MELODY`;
  the chord players; the lead and the backing; the bass; then the drums,
  a track for each piece of the kit.
- WIZ-40.2 A scene is one section as it occurs, named by its kind and its
  count (`verse 1`, `chorus 2`), its Section set to the kind. Returns are
  scenes of their own, since returns differ. An electronic block that
  repeats exactly is one scene with Repeat.
- WIZ-40.3 The schedule is the Arrange grid: a player who sits out has no
  clip in the scene. A Musician's Plays is left on.
- WIZ-40.4 `CHORDS` holds a pattern for each different run of chords, a
  step a chord, the ending's approach chord written in it, at the step the
  shortest chord needs (a bar, half a bar, or an eighth where a push is
  written). Changing a chord there changes it for every player.
- WIZ-40.5 `MELODY` holds, in each scene, a clip that names the same
  pattern as the clip of whoever is in front, never a copy, so that every
  accompanist makes room for the same line and an edit is heard by all.
  That a Musician hears a muted track's clip so is proved first, in step 1.
- WIZ-40.6 An accompanying part is a figure of one to four bars written
  over chord I, a pattern for each state the song uses (`bass verse`,
  `bass chorus`), kept in a pattern group named for the player. One
  pattern serves every section that plays the same thing.
- WIZ-40.7 Each accompanist has one Musician, first in the chains of its
  clips: its Instrument, Chords from `CHORDS`, Tune from `MELODY`, Gives
  way, Accents, Notes and Range from the player's type, and its Sections
  table's Played for how a kind of section treats the part, such as a
  riff "muted" under the verse. The kit shares one drummer Musician.
- WIZ-40.8 A lead-in note, a turnaround and a figure played together are
  written into the bar that holds them, in a pattern as long as the phrase
  or the section; a lead-in is worked out against the chords as written.
  Once a clip can list several patterns, a section is its groove pattern
  repeated and a last-bar pattern.
- WIZ-40.9 A guitar's hand is a Guitarify for each state the song uses,
  its Shape and its bar of strokes the state's (muted eighths, open
  strums, held chords). Chord players that are not guitars take a Chords
  generator in Voicing mode, voice leading on, within the octaves of
  WIZ-16.12. A sequenced line is a held chord and an Arpeggiator.
- WIZ-40.10 Whoever is in front plays the pattern as written, with one
  Phrasing on those clips, its Line the section's line length, and no
  Musician. A second Phrasing serves a chorus that wants another delivery.
- WIZ-40.11 A melody is one pattern for each different thing sung (`tune
  chorus`, `tune verse`, `tune verse 2` only where its notes differ, `tune
  chorus last`), in scale degrees, so that it follows the key. The hook is
  bars of the chorus's pattern, never a pattern beside it; a statement of
  it elsewhere is a pattern of its own with nothing linking the two.
- WIZ-40.12 Size is the scene's Velocity, 80 to 100 percent, with a
  velocity Ramp In for a rising section and a Ramp Out for a fade; a
  slowing is the last scene's tempo Ramp Out; a chorus's small rise of
  tempo is its scene's Tempo; a mode that changes for a section is the
  scene's Scale; a build's thinning and filling is the scene's Density.
- WIZ-40.13 The song takes the subgenre's groove; every track gets a
  Timing generator whose Rush and Drag do nothing until set.
- WIZ-40.14 In the electronic genres no Musician is used: parts follow
  `CHORDS` through a Chords generator where the chords move; a line's
  slides and short notes are a Timing generator's Glide and Shorten; a
  slow change over many bars is a Drift or a Shapes ramp; a filter's
  opening is a controller row of the pattern.
- WIZ-40.15 The wizard writes no draw, no condition and no chance on a
  step; those stay a person's to add.
- WIZ-40.16 The song keeps its choices, its chart and its named sources in
  its own `wizard` setting, as numbers and plain names, and nothing else
  in the set refers to them. Structured data throughout: a bar is a list
  of named things.
- WIZ-40.17 Apply adds the song to the open set, sharing what is the same
  and renaming what clashes; a song with no edits is filled in place.

## WIZ-1 The wizard in Rust: the order of building

- WIZ-1.9 Step 1, a plain song. One chord-led, sung rock subgenre. The
  chart; the frame; one form (intro, verse, chorus, verse, chorus, chorus,
  ending); chords from the family with each section's ending and approach
  chord; the hook and its chorus; the verse under its ceiling; drums,
  bass, one chord player and the tune, each with a verse state and a
  chorus state; kick and bass locked; the tune's right of way; markers,
  section fills and the crash; loudness with headroom; an intro that
  states the hook; a held last chord with the hook on the home note. The
  guide tracks, the Musicians and Phrasing. The Genre and Apply tabs, and
  Composition's Chorus and Verse panels with Listen and Another Take.
- WIZ-1.10 Step 2, the plan. Energy, the arcs and Contrast; Size and Busy;
  every state of every player with staggered change points; who is in;
  what is added at each return; the lifted last chorus; the Form tab with
  its chart and each section's Kind, Bars, Energy and players.
- WIZ-1.11 Step 3, joins and playing together. The join chooser and
  Enters with; the full list of approach chords; the push, stops, the
  struck chord, stop time and the one silence; the fill hierarchy and each
  drummer's own fills; the intro shapes with their exits and returns; the
  endings; Starts with and Ends with.
- WIZ-1.12 Step 4, the whole song form. The pre-chorus, the bridge with
  its budget, the solo by shape, The middle and Length; a second chord
  player, the answering player, the harmony voice and the rules of shared
  space; player types; Instrumental; the Band tab; the remaining melody
  panels and the main idea's choices.
- WIZ-1.13 Step 5, the other ways a song is led. The riff, each player's
  role toward it and the kinds of a riff-led subgenre; the refrain forms
  (twelve bars, a call and its answer in every line, the turnaround) and
  thirty-two bars with a middle; the second idea; the drum solo.
- WIZ-1.14 Step 6, the band genres as presets, one at a time: the rest of
  rock, sixties pop, soul and funk, blues. Each begins with the
  professor's review of its preset (WIZ-38) and ends with its listening
  set, its numbers corrected by ear before the next.
- WIZ-1.15 Step 7, the electronic genres on WIZ-2's model and the built-in
  synths.
- WIZ-1.16 Step 8, a song file read from the command line, which fixes any
  part of the chart (a form, each section's chords and Energy) and leaves
  the rest to the wizard.
- WIZ-1.28 Every step ends with songs that sound right, its fields on the
  page, its checks of WIZ-60, and a listening set for the user before the
  next step begins.

## WIZ-1 The wizard in Rust: what is kept, dropped and left as an idea

- WIZ-1.17 Kept from the retired wizard, as principles: choices apart
  from the song's material; shares and what a value needs; a kind of song
  drawn whole; chord families; the drums split into tracks; the `CHORDS`
  track; a Musician a player; Phrasing on the tune; tunes and riffs as
  patterns; the hook as bars of its chorus; the hook's floor as every
  other line's ceiling; a line before a hook ending open; four loudness
  levels; swing by a factory groove; percussion entering with Energy;
  fills never the same twice; Listen on small parts; Apply as one undo
  step; the seed kept and never shown; every choice changing the song.
- WIZ-1.18 Kept as data to be reviewed, never as code: each style
  template's drum bars, bass and guitar figures, progressions, forms and
  sounds, read as a first vocabulary for each subgenre's states.
- WIZ-1.19 Dropped: the several melody engines and their gauges, since a
  simple second writer is what made genres sound alike in the wrong way;
  the hook's and the body's gauges, since dials of motion are seasoning
  and rules across lines are the craft.
- WIZ-1.20 Dropped: a player as a complexity from 1 to 4 that only
  decorates one fixed part, the Busy gauge, the seven gauges and the cap
  by a section's intensity. Scaling one figure gives the same player
  several times; states of different vocabulary and a type replace them.
- WIZ-1.21 Dropped: the arranger that writes section by section from
  traits, with the song plan as an option on top; the plan is now the
  spine and nothing is written without it.
- WIZ-1.22 Dropped: the pass that lowers loudness after a song is made;
  WIZ-47.8 plans it.
- WIZ-1.23 Dropped: the book of riffs with who knows and who plays each,
  Riff Assign, Section Players and riffs chosen by a Musician; a riff is
  the song's and players have roles toward it.
- WIZ-1.24 Dropped: the input and its composer and decomposer; the hook's
  window slid and resized; Words; the six mood gauges; the modifiers; a
  section taking another genre's band; the template editor; the evolving
  and serial writers and the Experimental genre, which are ways of
  composing a whole piece and return, if wanted, as a mode of their own.
- WIZ-1.25 Dropped: tuning the presets by a search against the checks,
  since it would make songs that pass checks, and the ear sets the
  numbers; a writer that draws, checks and draws again is built
  (WIZ-56.8).
- WIZ-1.27 Stay ideas, untouched by this file: WIZ-5's read head; WIZ-11's
  quoting of a chorus edited by hand; WIZ-14; WIZ-15; WIZ-19; WIZ-20;
  WIZ-46, but for a flatward close and a verse in the relative minor,
  which the families hold; WIZ-49; WIZ-51 to WIZ-54; the rest of WIZ-55
  (a change of key, stages in a solo, trading, a jam, a closing solo that
  jumps the tempo); a pitch bend lane; reopening the wizard on a made song
  to remake one section; and every new genre.

## WIZ-60 Musical checks a program runs, and listening

- WIZ-60.1 The checks run on the chart and on the song as the Realizer
  plays it, over every subgenre, kind and form on several seeds, walked
  from the registry. A check that fails names the song, the section and
  the rule.
- WIZ-60.2 Form: lengths in seconds within WIZ-57.3; the main idea by 30
  seconds; the first chorus by bar 24; one peak, where the arc says; the
  last chorus the fullest section.
- WIZ-60.3 Harmony: each section is heard in its key by where its home
  chord falls, how long chords last and what the tune dwells on, a bridge
  aside; an open ending is followed by the chord it wants; no loop mixes
  the flat side and the sharp side; a report sets each family's chord
  shares beside the measured ones.
- WIZ-60.4 Melody: the twelve checks of PHRASING ("Checks a Program Runs
  on a Written Melody"), with the style's bands.
- WIZ-60.5 Hook: its rules of WIZ-28.5; its rhythm shared by no verse
  line; its top note above every note before it; two takes of one hook
  differing in onset row or contour.
- WIZ-60.6 Returns: every chorus's tune the same but the last one's tail;
  a later verse keeping its line endings and peaks; each return adding one
  or two things and no more.
- WIZ-60.7 Joins: every boundary has one; none twice running; a fill
  lasts half a second to two seconds and lands with crash and kick; at a
  push or a stop every player in the section starts a note together.
- WIZ-60.8 Band: nothing but the bass under C3 and no third there; no
  accompanist in the tune's register while it sounds; one busy chord part;
  the budget of note starts; an answer never across the tune's notes; one
  answerer; the share of bass notes that land with a kick, by subgenre.
- WIZ-60.9 Energy: the measured weight of each section (note starts, their
  loudness, how many play) rises and falls in the planned order; ordinary
  strokes within 80 to 100; the loudest stroke in the last chorus.
- WIZ-60.10 Machine tells: notes a bar by player and section, and the
  share of identical bars, reported for every listening song; outside the
  genres that want exact repetition, each player has at least two states
  in a song and no two sections look alike in the piano roll.
- WIZ-60.11 Sameness: the same choices and sources make the same song;
  making one thing again leaves every other pattern as it was; each choice
  on the page changes the song. Every made song opens, plays and exports.
- WIZ-60.12 Listening, after every step, as WAV files in
  `/tmp/claude/llamatron/demos` beside their sets in
  `output/previews/song_wizard_design/`: each part muted in turn, which
  should leave a hole; each part alone, which should sound like something
  a person plays; the hook bare, twice; each join in place; and the same
  songs beside the step before (ARRANGING_ADVICE, Q24, item 16; HOOKS,
  "Testing a Hook").
- WIZ-60.13 A number in a preset changes only after it is heard; a check's
  threshold changes only with the user's yes.
