# The Song Wizard: Designs Not Yet Built

The design of the song wizard as it is to be built in Rust, from the music
theory notes (`.claude/notes/music_theory/`, cited by file and heading). It
replaces every earlier design of the wizard and its arranger. The retired
program's wizard (`.claude/notes/wizard/RETIRED_WIZARD.md`) is a reference,
never a target. The user's rules are in `.claude/features/SONG_WIZARD.md` and
win over anything here. Each section's heading starts with its idea's ID in
`.claude/features/WIZARD_IDEAS.md`. Every number is a starting value, tuned by
ear. Every name a person would see is a plain description until the user names
it, but for the names the user already gave. No band, artist, maker, product
or work is named anywhere in the wizard or its data.

## WIZ-1 The wizard in Rust: what it is for and what it makes

- WIZ-1.1 The wizard makes one song from a few choices: an ordinary song of
  the set, its tracks, patterns, scenes, clips and generators, every note open
  to the pattern editor and every decision visible on Arrange.
- WIZ-1.2 The song is heard as written and rehearsed, not assembled: one main
  idea heard early and returned to, sections that each do a job and differ
  from each other, joins the harmony sets up, parts that share space and do a
  few things together, one arc, and an ending that ends (MUSICIANSHIP_MAP,
  "What Accompanying and Fixing Need").
- WIZ-1.3 It is a starting point a person enjoys untouched and then changes: a
  part is heard alone, made again alone, or edited by hand, and nothing else
  moves.
- WIZ-1.4 It is one composer with one method, and a genre is a preset of that
  method: its forms, its chords, its vocabulary of rhythms and figures, its
  parts and its habits at the joins. No genre has a simpler writer of its own
  (MELODY, "The Objects of a Song's Melodies").
- WIZ-1.5 Rules give a song that is not bad; only the ear finds a good one. So
  every rule is a cost or a redraw, never a refusal of a person's choice, and
  listening sets decide the numbers (MUSICIANSHIP_MAP, "Four Kinds of
  Statement"; HOOKS, "What Makes a Hook Good").
- WIZ-1.6 It is built new from the notes. No part is ported line for line, no
  answer of the retired wizard is frozen or compared, and where a made song
  differs from the retired wizard's, the notes are the argument.
- WIZ-1.7 Two crates: `music_theory`, which holds what the notes state as
  rules a program runs (functions of chords, approach chords, line kinds, the
  loudness ladder, join choosing, the counterpoint of WIZ-69, the checks of
  WIZ-60) and knows nothing of the wizard; and `wizard`, which holds the
  chart, the writers, the players and the writing of the set. The page is in
  the tracker.
- WIZ-1.8 A genre's presets are data, a folder a genre and a file a subgenre,
  registered once; no writer names a genre.
- WIZ-1.29 Ideas designed under another idea's heading: WIZ-43, WIZ-45 and
  WIZ-55's chord items under WIZ-16; WIZ-31, WIZ-33 to WIZ-36, WIZ-41, WIZ-42,
  WIZ-44 and WIZ-48 under WIZ-28; WIZ-37 under WIZ-67; WIZ-25 and WIZ-50 under
  WIZ-26; WIZ-23, WIZ-24 and WIZ-39 under WIZ-21; WIZ-27 and WIZ-30 under
  WIZ-47; WIZ-10, WIZ-13 and WIZ-17 under WIZ-58; WIZ-4, WIZ-8, WIZ-9, WIZ-12
  and WIZ-18 under WIZ-59; the parts of WIZ-46 that a change of key needs
  under WIZ-55. WIZ-56 to WIZ-60 and WIZ-62 to WIZ-70 are ideas of this
  design: the chart; forms by family; joins and what the band does together;
  the wizard's pages; the musical checks; variety within a subgenre;
  researching and filling a subgenre; moods; the corpus digest; movements; the
  motif ledger; phrases; counterpoint; scoring for an ensemble.
- WIZ-1.30 Three families of music share the one method, each with its own
  words for the same things. A band song has players, sections and joins. A
  layered track (WIZ-2) has layers, blocks and production moves. A movement
  (WIZ-66) has instruments or voices, themes and cadences. The chart, the
  order it is written in, the main idea written first, Energy with a
  direction, the named sources under one seed and the five tabs are the same
  in all three.
- WIZ-1.31 Melody and chord changes carry the music. In every family the main
  idea and the motion of the harmony are what a listener follows, and are
  written before any accompaniment. An accompaniment figure is the subject
  only where the kind of song says a riff or a loop leads; elsewhere it thins
  and gives way while a tune sounds. An instrumental is held to this hardest
  (WIZ-28.40).

## WIZ-56 The chart: one plan of the song that every player reads

- WIZ-56.1 Three things are kept apart. The choices: what a person or the
  subgenre chose, each with where it came from. The chart: the song's own
  material. The performance: what each player makes of the chart, written as
  patterns and generators. A song is made again with other choices without
  losing its chart, and with other players without losing its tune.
- WIZ-56.2 The chart is a band's number chart with the tune written in
  (BAND_INTERPLAY, "House Bands and Session Players", number charts): the
  frame (key, mode, tempo, meter, feel); the form, each section with its kind,
  bars, lines, key and which return it is; each section's chords as degrees,
  with its ending type and its marks (a chord struck once and left to ring, a
  push, a stop); the melodies, named, which sections point at; the main idea
  and the ledger of its statements (WIZ-28.28); the motif ledger where the
  form develops its material (WIZ-67); the register plan; and for each section
  its Energy, its direction, its Tension, who is in front, who answers, who is
  in, and the join into it.
- WIZ-56.3 Every player reads the same chart, which is what lets parts lock,
  leave room and land together; no player is written from another player's
  notes, but as WIZ-56.11 says (JAM, "Playing a Song: A Shared Plan").
- WIZ-56.4 The chart is written in one order, each step reading only the steps
  before it: (1) the frame, the kind of song and the key plan, drawn whole;
  (2) the form; (3) the Energy of each section, planned back from the peak
  (WIZ-47.13); (4) the harmony, section by section, then each section's
  ending; (5) the main idea; (6) the other melodies, the chorus's body first,
  then verse, pre-chorus, bridge; (7) the ledger of the main idea's statements
  and what differs at each return; (8) the intro, the re-intro and the ending,
  which quote what exists; (9) the parts; (10) the joins and the figures
  played together; (11) loudness, timing and phrasing (MELODY, "The Objects of
  a Song's Melodies"; SONG_STRUCTURE, "Intros as Shapes", last item). One
  bounded step back is allowed, between steps 4 and 5 (WIZ-28.26).
- WIZ-56.5 Where a riff leads the song, the riff is written at step 4, before
  the chords it implies, and the singing is written into its gaps
  (ARRANGING_ADVICE, Q15; HOOKS, "What Makes a Hook Good", last item).
- WIZ-56.6 A subgenre holds several kinds of song, each with a share. A song
  is one kind drawn whole, never a blend: riff-led or chord-led, sung or
  instrumental, with its own form family, chord family and band
  (ARRANGING_ADVICE, Q24, item 13; README, "Measuring, and Weighting"). Whole
  stops at the bundle of WIZ-62.3: a kind that fixed more would be one fixed
  song.
- WIZ-56.7 Every draw has a named source of its own under the song's seed (the
  hook's notes, the verse's rhythm, the drummer's fills), so that making one
  thing again never moves another. The seed is never shown.
- WIZ-56.8 Each writer draws, checks its result against the rules of its
  section of this file, and draws again a bounded number of times, keeping the
  best; it never fails to make a song. For the main idea, best is the score
  and the pick of WIZ-28.23 to WIZ-28.27. A section kept as the best of a
  failed set is named by its check, so that a weak section never hides.
- WIZ-56.9 What the wizard writes plays the same notes at every play: no
  generator that draws at play time is used but a Musician's Looseness of
  loudness. A varied answer or fill is written out, not left to chance.
- WIZ-56.10 Something happens once: at most one bar added or dropped, one
  silence of the whole band, and one surprise of form in a song, each placed
  at a moment the form wants an event (PLAYER_STYLE, "When to Break a Rule").
  The harmonic colors of WIZ-16.14 are counted apart, two at most.
- WIZ-56.11 Inside a solo, a trade or a jam, the soloist's line is written
  first and each accompanist reads it one sentence behind, as a listener
  would: it may echo a rhythm it has heard, never one still to come
  (BAND_INTERPLAY, "Trading").
- WIZ-56.12 Every section of the chart holds a key: a distance from the song's
  home on the line of fifths, and a mode. In most songs every section's key is
  the song's. A change of key is a choice of the frame (WIZ-55), and a
  movement's key plan is its form's (WIZ-66.12).

## WIZ-57 Forms, and the job of each kind of section

- WIZ-57.1 A subgenre draws its form from a family, by share: verses in a row
  with a refrain line and a break; verse and chorus; verse, chorus and a
  middle (a bridge, a solo, or both); thirty-two bars with a middle eight;
  chorus first; one vamp with sections made by who plays; the layered track's
  intro, groove, build, drop, breakdown and outro (WIZ-2); and the forms of a
  movement (WIZ-66). Each family uses its own words on the page
  (SONG_STRUCTURE, "Shapes of Whole Songs", "Measured: Structure by Genre";
  ARRANGING_ADVICE, Q24, item 5).
- WIZ-57.2 A kind of section is a role that gives defaults, never the identity
  of a melody (SONG_STRUCTURE, "Long Pieces in Several Parts"). The jobs: a
  verse tells, low, busy and open at its end; a pre-chorus is a ramp that
  returns the same each time; a chorus states the main idea and arrives home;
  a bridge comes once, late, to make the last chorus fresh; a solo puts an
  instrument in the singer's place over a section's chords; an intro sets
  tempo, key and mood and differs from the first verse; a re-intro resets
  after a chorus; an ending resolves.
- WIZ-57.3 Lengths are counted in seconds and in passes of the chord loop: a
  verse 20 to 30 seconds, a chorus 15 to 25, a bridge 12 to 20, each two or
  four passes of its loop. The twelve-bar forms stay twelve at any tempo;
  dance music keeps blocks of 8, 16 and 32; a movement counts in phrases to a
  cadence (ARRANGING_ADVICE, Q22).
- WIZ-57.4 A second verse is half its first where the first is 16 bars, in
  rock, pop and soul alone. A chorus is as long as its verse or half of it,
  never longer the first time; the last may double (SONG_STRUCTURE, "What
  Makes a Chorus Good").
- WIZ-57.5 The main idea is heard within 30 seconds and the first chorus
  starts by bar 16 to 24. A subgenre whose groove is its subject may relax the
  30 seconds, and says so in its data. An intro's length is its shape's
  (WIZ-57.13) (SONG_STRUCTURE, "Intros of a Listening Demo", "Measured: Chart
  Songs by Decade").
- WIZ-57.6 A longer song has more material, never longer repeats: the short
  length is the family's plainest form; the middle length adds the pre-chorus
  and the middle the subgenre favors; the long one adds a full second verse,
  both a bridge and a solo, a doubled last chorus and a play-out.
- WIZ-57.7 A pre-chorus is offered in every song genre and is in the default
  form by the subgenre's share: rare in roots styles, where the verse's last
  line turns around instead (SONG_STRUCTURE, "The Pre-Chorus").
- WIZ-57.8 The first pass may hold something back: the first chorus is modest,
  and the first verse is the sparsest full section of the song
  (SONG_STRUCTURE, "Intro Into the First Verse", headroom).
- WIZ-57.9 A bar added before a chorus, to make a listener wait, is drawn by a
  small share in the subgenres that have it and counts as the song's one
  irregular bar (PHRASING, "Loose Verse, Tight Chorus").
- WIZ-57.10 The layered track has a sixth kind of section beside intro, build,
  drop, breakdown and outro: a full section where the loop runs, the layers
  hold, and at most one sound moves. It is the kind of everything that is none
  of the other five, and the only middle kind the sparest dance subgenres use.
- WIZ-57.11 In the layered track every section is 8, 16 or 32 bars (64 at the
  extended length of the sparest subgenres); a layer enters or leaves only at
  a section's first bar; and inside a section of 16 bars or more one small
  marker falls at each 8 (a missing kick on the last beat, one extra clap, a
  short hat roll, an echo throw). A section that would need a layer to enter
  partway is two sections. How often something must change is the subgenre's,
  and a choice of the song: 8, 16 or 32 bars. It sets the shortest section the
  plan makes.
- WIZ-57.12 Length in the layered track: short starts at the first groove
  after a 4-bar pickup; single has a 16-bar intro that holds the main idea,
  muffled; extended has 32 bars of drums at each end for mixing, the last 16
  with no bass and no harmony, and a second breakdown and drop. Starts with
  and Ends with show what Length chose and are changed alone.
- WIZ-57.13 An intro's length is by its shape: a count or a fill, a bar; a
  statement of the main idea or the riff said once, 4 bars or about 8 seconds;
  a layered intro, the stages of WIZ-58.12; a dance intro, what Length gives
  (WIZ-57.12). All stay under the 30 seconds of WIZ-57.5.
- WIZ-57.14 The spans between changes are uneven on purpose (16, 16, 32, 8,
  32), drawn from the subgenre's shares: one layer added every 8 bars like a
  staircase is itself the tell of a machine.

## WIZ-16 Harmony: families, each section's chords, and the ending of each

- WIZ-16.1 Each subgenre draws its progressions, with shares and a long tail,
  from its own harmonic family, never one list for a genre. Flat-side chords
  (bVII, bIII, bVI) and sharp-side minors (ii, iii, vi) are not mixed in one
  loop. A verse of two chords is normal (HARMONY, "Measured: Chords by Genre",
  "Measured: Rock Harmony, Chord by Chord").
- WIZ-16.2 The mood a person chooses leans the mode and the part of the family
  used, with everything else of WIZ-64, and the scale is shown as coming from
  the mood: major; major with the flat seventh; minor with the raised sixth;
  natural minor; minor with the lowered second; the blues mixture. A mode is
  carried by one or two marker chords (HARMONY, "Modes in Rock and Pop";
  ARRANGING_ADVICE, Q20).
- WIZ-16.3 Sections have harmonic jobs. A verse circles home. A pre-chorus
  leaves the verse's loop, avoids home, changes twice as fast and ends held on
  V or IV. A chorus arrives home on its first bar, or withholds home until the
  main idea lands. A bridge starts off home (IV, vi, bVII or bVI by family),
  uses none of the chorus's progression, keeps home off its strong bars and
  ends on V, held (HARMONY, "Sections and chords"; SONG_STRUCTURE, "What Makes
  a Bridge a Bridge").
- WIZ-16.4 Home is made audible by placement: in a verse and a chorus the home
  chord falls on the first or third bar of a four-bar group and lasts longest.
  A loop that keeps home on weak bars is used only where the family has it,
  and is marked in the chart as meant (HARMONY, "Measured: Rock Harmony", the
  home chord).
- WIZ-16.5 Every section has an ending type: closed (on I), open (on a chord
  that wants to move) or loop (wherever the loop ends). The last bar or half
  bar is then set from the next section's first chord (ARRANGING_ADVICE, Q7).
  This is the largest single gain over the retired wizard.
- WIZ-16.6 The approach chord is drawn by the family's shares: V; V suspended
  and resolved; IV; bVII; bVII then IV; bVI then bVII; I made a dominant
  before IV; the dominant of the dominant; a walk in the bass; a half step
  above. In minor the V is major or bVII is used (ARRANGING_ADVICE, Q7, the
  table; WIZ-43).
- WIZ-16.7 No approach is written in loop music, punk, modal rock or a funk
  vamp: there the loop carries on and texture marks the join. One join is
  excepted: from a breakdown or a build into a drop, in the dance subgenres
  whose breakdown states the chords, the last chord is the one that wants home
  most, held through the build.
- WIZ-16.8 A chorus that shares its verse's loop is allowed and is marked in
  the chart, so that the melody and the band carry the contrast and the checks
  of WIZ-60 expect it there.
- WIZ-16.9 Chords change once a bar or every two bars, and may quicken in a
  section's last two bars. Two chords in a bar and a chord over two bars are
  both written.
- WIZ-16.10 The plagal habits are kept as marks of the chart in the families
  that have them: the band hitting IV on a phrase's fourth bar and stopping
  while the voice runs on; a long IV to I at the close (HARMONY, "Measured:
  Rock Harmony", plagal idioms).
- WIZ-16.11 A song's first key suits the band: E, A, D or G where guitars
  lead; F, B flat or E flat where horns do (ARRANGING_ADVICE, Q24, item 8).
  Among the keys that suit, WIZ-16.17 chooses.
- WIZ-16.12 Chord players are voiced near each other between C3 and C5, under
  the tune; nothing but the bass sounds below C3, and no third sounds below C3
  (ARRANGING_ADVICE, Q19).
- WIZ-16.13 A verse and its chorus differ in harmony on three counts, two of
  which must hold unless the chart marks a shared loop: how fast the chords
  change (one changes twice as often as the other); the first chord (the
  chorus starts on a chord the verse did not start on, where the family has
  one); and a withheld chord (one chord of the chorus, most often IV on a
  strong bar or the V that brings home, sounds on no strong bar of the verse).
- WIZ-16.14 Each mood carries a small budget of harmonic colors, two at most a
  song, never more than one a section, placed where the form wants an event,
  never a chord the subgenre's family lacks, and never mixing the flat side
  with the sharp side in one loop. Bright: bVII before IV or before home; bVI
  then bVII into the last chorus; a suspended V resolved. Playful: the major
  II before V; a chord changed an eighth ahead of the bar. Tender: a bass that
  walks down under a held chord; a major seventh where the style has it.
  Bittersweet: the minor iv after IV; V to vi in place of home; a minor verse
  and its relative major chorus. Dreamy: a suspended chord left hanging; a
  held bass under moving chords. Dark: bVI and bVII to home; a major V once,
  at the bridge's end; a major home chord as the very last chord. Tense: a
  held bass under changing chords; V held a bar longer than expected; the flat
  second, once. Defiant: bVII and IV to home; bVI then bVII up to home. The
  places: the join into a chorus, the hook's second statement, the bridge's
  last bar, the last chorus's first pass, the ending's tag (HARMONY, "Modes in
  Rock and Pop").
- WIZ-16.15 The tune agrees with a borrowed chord. Where the chord changes a
  degree the tune holds in that bar (the minor iv lowers 6; bVII lowers 7; bVI
  lowers 6 and 3), the chord is placed in a bar where the tune sings a note
  both chords share, or it is not used.
- WIZ-16.16 The chord players' top notes make a slow line of their own: across
  a four-bar group the highest note of the voicings moves by step or stays,
  and in a chorus it climbs or holds a note the hook does not use. It costs no
  new player.
- WIZ-16.17 The key is chosen for the peak. Where Key reads as the subgenre's,
  the tunes are written in degrees and the wizard then chooses, among the keys
  that suit the band, the one that puts the hook's top note in its carrier's
  window (a starting window for a voice-like lead: C5 to E5), with the verse's
  center a fifth or more under it; a planned rise of key is counted first
  (WIZ-55.6). A person's own Key is never moved.
- WIZ-16.18 In the layered track the first key is drawn so that the bass's
  home note falls between about E1 and A1, where a low note has weight, with
  room left for a rise where one is chosen.
- WIZ-16.19 The layered track's chords are of four kinds, a choice of the
  Chords panel: one chord; a two-chord vamp; a four-chord loop and its
  rotations; and one chord shape moved in parallel, out of the scale, as the
  Chords generator's AutoChord does with a fixed quality. Under a parallel
  stab the bass holds the root, so that the two never clash by a half step.
- WIZ-16.20 In a groove the harmony is implied, by one bass note a bar and a
  muffled figure; in a breakdown it is stated, the same chords held at half
  the groove's rate of change, with nothing in the way. A third and fourth
  chord kept for the breakdown is a contrast the groove never spent. The drop
  needs no new notes: the roots returning under the tune change what the
  chords mean (ELECTRONIC, first section).
- WIZ-16.21 In loop music a bright mood first picks the rotation of the loop,
  the same chords started from another one, before it picks the mode: a minor
  loop started from its bVI has three major chords in four.
- WIZ-16.22 Harmony's timing carries feeling: some chords change ahead of the
  bar, a suspension resolves, and the one borrowed chord or dodged close comes
  where the song most needs a lift. The writer places tension and its release
  from the arc (WIZ-47.14), never evenly.

## WIZ-28 Melody and hooks: one design for a song

- WIZ-28.1 A song has one main idea, of a kind the song's kind gives: a sung
  hook; a refrain line that closes each verse; a riff; an instrumental theme;
  a looped cell. It is written first and everything else is written to make it
  land (SONG_STRUCTURE, "Long Pieces in Several Parts"; HOOKS, "What Makes a
  Hook Good").
- WIZ-28.2 Rhythm before pitch, in every line. A line starts as a count of
  syllables and a pattern of stresses, written on the beat, the last stress
  the longest note; pitches are found for it afterwards (PHRASING, "Stress
  Without Words"; ARRANGING_ADVICE, Q24, item 1). Nothing of this is shown.
- WIZ-28.3 Early notes are a pass of their own: chosen stresses are pulled an
  eighth early, a sixteenth only under 120 BPM, the pulled note fitting the
  chord of the beat it belongs to. The share is the style's: none in a march
  or a hymn, 5 to 15 percent in a ballad, 15 to 30 in pop and rock, more in
  funk and soul (PHRASING, "Stress Without Words", "Loose Verse, Tight
  Chorus").
- WIZ-28.4 Each line's last note and peak are chosen first and the line is
  written toward them; a motif of three to seven notes comes first, the plan
  second, and steps only fill between planned notes. One rhythm cell is drawn
  for a section and used in most of its lines (MELODY, "What Makes a Melody
  Good").
- WIZ-28.5 A sung hook is two bars, a figure and its answer. The figure has
  three to seven notes on three or four pitches within a sixth, at most one
  leap, something inside it that repeats, and one odd detail, exactly one. Its
  long note is half a bar or more, a note of the chord, on a strong beat or
  just ahead of one. Its highest note is the song's highest before the bridge,
  sounded once a statement, on a stress. In the shapes that climb the two are
  one note; in a falling hook, or one on a note and its neighbor, they are
  not. The answer is lower and ends in a breath (HOOKS, "Building a Sung
  Hook"; ARRANGING_ADVICE, Q13).
- WIZ-28.6 A hook is drawn from a family of shape and a family of rhythm, by
  the subgenre's shares, so that two takes differ in kind: one note and a
  neighbor; up to a peak and down; falling; a leap then steps back; two notes
  rocking; a cell repeated a step higher; short notes into one long note
  (ARRANGING_ADVICE, Q13).
- WIZ-28.7 A chorus is the frame that shows the hook. The hook is at its
  edges, the first line or the last, best both, two to four times, the same
  but for a changed ending; the second statement's answer may rise; the other
  lines are plainer, lower and run, never a second catchy figure. The last
  line comes down home, held, with a bar of space (HOOKS, "The Hook and Its
  Chorus"; PHRASING, "Line Kinds for a Program").
- WIZ-28.8 A chorus ends on a note of the home chord; the last chorus ends on
  the home note, the song's longest note, after one extra line or bar that
  delays it (PHRASING, "Hooks, Answers and Builds", the ending).
- WIZ-28.9 A verse has a motif of its own and is the chorus's opposite in
  behavior: lower and narrower, starting after the beat or with a pickup,
  ending open. It stays under the hook's top note, and it does not use the
  hook's rhythm. Its pace differs from the chorus's in the direction the
  subgenre names: a busy verse under a broad chorus, or a spare verse under a
  driving one. It may borrow one small feature of the hook once, late (MELODY,
  "What Makes a Melody Good"; HOOKS, "The Hook and Its Chorus"; PHRASING,
  "Density and Contrast Between Sections").
- WIZ-28.10 The lines of a section follow its kind: a verse as a long line and
  a tag, or matched pairs in plain styles; a pre-chorus as two lines of one
  rhythm, the second higher, the units shortening, a held last note and a
  beat's gap; a chorus as hook, answer and running line, twice, and a tag; a
  bridge as cells, calls and answers, a question and a lead-in (PHRASING,
  "Line-Length Patterns", "Density and Contrast Between Sections").
- WIZ-28.11 How tightly a section holds to the beat and the chords is one
  value a kind of section, set by the subgenre, a verse loose and a chorus
  tight: it moves together the share of early notes, how far the tune may rest
  off the chord, whether its notes take the chord's own tones, and how many
  lines start on the beat. It has no field (PHRASING, "Loose Verse, Tight
  Chorus"; MELODY, "Measured: The Rock Tune Against Its Chords").
- WIZ-28.12 In the roots and blues-based subgenres a tune on 1, b3, 4, 5 and
  b7 over major chords is drawn by the subgenre's share, and a tune centers on
  1 or on 5, not both (MELODY, "Measured: The Rock Tune").
- WIZ-28.13 A register plan holds across the song: verse low to middle,
  pre-chorus rising, chorus highest, bridge somewhere unused. The song's
  highest note, in degrees, is in the hook; only a bridge or the last chorus
  may pass it, once. A last chorus raised in key sounds higher throughout,
  which is the one way a whole chorus passes it. A sung tune stays within
  about a tenth.
- WIZ-28.14 A bridge has a budget of two or three contrasts, one of harmony,
  one of texture and at most one of melody; tempo, the core players and the
  groove family stay. The key center stays unless the bridge's contrast of
  harmony is a visit to another key (WIZ-55.3), which then takes one of the
  budget. Its tune takes a rhythm from the verse with new pitches, as the
  thread back. In a loud song it drops; in a quiet or level song it rises and
  may be the peak. The subgenre names its kind: a middle eight, a new vamp, a
  breakdown, the solo, or none (ARRANGING_ADVICE, Q8).
- WIZ-28.15 A solo takes the shape the subgenre favors: a climb that ends on
  its peak and hands to the chorus; an arc; the tune decorated; a call and its
  space; one lick varied; a figure over a vamp. It speaks in sentences of two
  bars with rests, lands notes of the chord on strong beats, and begins by
  quoting the hook's rhythm. Its ornaments are notes alone: a grace note into
  a note, a ghost, a fall. It is written in the three layers of WIZ-28.34 to
  WIZ-28.36 at every length (ARRANGING_ADVICE, Q9; LEADS, "The Core Theory:
  Target Notes", "The Arc").
- WIZ-28.16 A return differs by recipe, never by chance. A chorus keeps its
  tune exactly and changes by dressing. A later verse keeps its contour, its
  peaks and its line endings and changes pickups and a few notes. The last
  chorus is lifted: an extension, a higher last statement, a held last note,
  or a rise of key, which counts as two. A hook's first three or four notes
  and its rhythm never change (MELODY, "The Objects of a Song's Melodies", the
  ways a return differs; ARRANGING_ADVICE, Q14).
- WIZ-28.17 A harmony voice a third or a sixth from the hook joins from the
  second chorus, on the hook alone.
- WIZ-28.18 A riff is rhythm first, written on the drum bar: one or two bars,
  three to five pitches around the root, low, a strong first beat and
  syncopation after it, shaped as a figure three times and a turnaround, or a
  call and its answer. It is exact every time; what varies is where it plays
  and in what form (HOOKS, "The Instrumental Riff-Hook"; ARRANGING_ADVICE,
  Q15).
- WIZ-28.19 A song carries a main idea and at most one more: a riff beside a
  sung hook, or a short chanted tag after the chorus. The second differs from
  the first in rhythm before pitch, stays under its top note, and thins while
  the first sounds. Two catchy figures never sound at once (HOOKS, "More Than
  One Hook", "The Hook and Its Chorus").
- WIZ-28.20 The main idea outside the chorus: an instrument states it in the
  intro where a tune leads, and the riff opens the song where a riff leads; it
  is absent from the verse and the bridge; the ending shortens it to its last
  notes or states it once plainly (ARRANGING_ADVICE, Q14).
- WIZ-28.21 The same writer serves an instrumental: the theme is more
  distinctive in rhythm, ranges wider and runs longer, and may pass between
  players (WIZ-28.40).
- WIZ-28.22 A hook that happens to resemble a known tune is answered by making
  it again; nothing is compared with any existing work.
- WIZ-28.23 The main idea is chosen from many candidates, in four steps, when
  the song is made and never while it plays. The pool: about 24 rhythms, then
  about 96 whole candidates (WIZ-28.24). The gates: a candidate that breaks a
  rule of WIZ-28.5 is thrown out, as is one with a note closer than about 100
  ms to the next at the song's tempo. The score: fifteen measures, weighted
  (WIZ-28.25). The pick: never the single highest score (WIZ-28.27). The score
  ranks candidates inside one song and moves no preset number (HOOKS, "What
  Makes a Hook Good", "Building a Sung Hook").
- WIZ-28.24 The pool is built rhythm first. For each of the subgenre's rhythm
  families (on the beat with long notes; pushes before 3 and 1; starts before
  the bar line; starts after beat 1; three, three and two; even eighths with
  one gap) four two-bar rows of onsets are made: 24 rows. The rows are gated
  and scored on the rhythm measures alone, and the best eight are kept, from
  three families at least. Each kept row takes twelve settings of pitch across
  the shape families of WIZ-28.6, each with one odd detail: 96 candidates.
  "The same rhythm, new notes" and "the same notes, a new rhythm" are each one
  stage drawn again.
- WIZ-28.25 The fifteen measures, each 0 to 1, weights summing to 100, most of
  them bands with the best value in the middle. Rhythm, 45: clapped identity,
  the share of onset places not shared with even eighths or quarters, the
  verse's cell and the riff's row, the smallest of the three, best 0.35 to 0.6
  (12); inner repetition, the share of onsets covered by a cell of two to four
  onsets heard twice, best 0.5 to 0.75 (10); short into long, the longest note
  three times the median or more, in the figure's last third (8); anchored
  with a push, 0.7 or more of stresses on beats 1 and 3 or an eighth before,
  early notes inside the style's band (8); breath and pace, two to five notes
  a second, a beat of rest or more after the answer, the figure under about 4
  seconds (7). Pitch, 35: plain contour, one turn of direction or none (7);
  one leap past a fourth, recovered by a step the other way (7); the peak
  once, on a stress, 3 semitones or more over the verse's planned ceiling (6);
  the long note a third or fifth of its chord, on the strongest chord change
  (7); three or four pitches spanning 4 to 9 semitones (4); exactly one note a
  listener would not expect (4). The whole, 20: stresses agree, the notes on
  strong beats also the longer and higher ones (5); stands alone, the
  strong-beat notes spelling the chord with no accompaniment (5); repeats
  well, a fifth or less from the answer's last note to the figure's first,
  half a beat of silence between (5); easily described, distinct pairs of
  interval and length over the count of notes, best 0.4 to 0.7 (5).
- WIZ-28.26 The hook's long note is placed on the bar where the chorus's
  chords make their strongest move, and its short notes run up to it. The pull
  of a change, as a starting table: into home from V, 1.0; into home from IV
  or bVII, 0.9; home to IV on a strong bar, 0.7; into vi from V, 0.6, kept for
  a changed return; any other change, 0.4; no change, 0.2. In a chorus that
  arrives home on its first bar the hook's short notes are a pickup in the bar
  before, and the join is a drop-out and a pickup, never a busy fill. The
  chorus's progression is drawn two or three ways from the family, the pool is
  run on each, and the pair that scores best is kept: the one bounded step
  back of WIZ-56.4.
- WIZ-28.27 The pick. The top band is every candidate within a tenth of the
  best score, or the best eight, whichever is more. Near twins, whose onset
  rows differ in two places or fewer of 32 and whose contours read the same,
  keep only the higher. One is drawn from the top band by the song's seed, the
  subgenre's shares of shape and rhythm families weighting the draw, so that
  the score finds the good region and the shares choose inside it. The three
  to five best from different families are kept with the song as its takes;
  "something else" shows the next kept take at once and draws a new pool only
  when they are used up, and a person can go back to an earlier take.
- WIZ-28.28 A ledger of every statement of the main idea is written at step 7
  of WIZ-56.4. The head (the first three or four notes and the whole rhythm)
  never changes; each statement changes exactly one other thing, from a fixed
  list. Intro: the figure alone, from an instrument. Chorus 1: exact, at both
  edges, the reference. Re-intro: the last three notes, from the answering
  player. Verse 2, last line: the hook's first three onsets as a rhythm, on
  the verse's own notes. Chorus 2: exact, with a harmony voice and an echo of
  its last two notes in the gap. Bridge: absent, or its rhythm alone on the
  lead-in. Solo: its rhythm opens the solo and its head closes it as the cue.
  Last chorus, first pass: exact with the band stripped, or the long note set
  over vi or IV in place of home, once. Last chorus, second pass: the long
  note moved up to the next note of the chord and held longer, after one extra
  line. Ending: the last three notes two or three times, then home. The
  changed chord under the hook is used once a song and never in the same pass
  as a rise of key.
- WIZ-28.29 The statements are counted, never shown: a single-length song
  states the figure 7 to 12 times; under 6 it has not been taught, over 14 it
  is worn (HOOKS, "The Hook and Its Chorus").
- WIZ-28.30 A verse and its chorus are compared on fourteen counts: eight of
  the tune here, three of the harmony (WIZ-16.13) and three of the band
  (WIZ-21.16). A chorus passes eleven of the fourteen: six of the tune's, two
  of the harmony's unless the chart marks a shared loop, when seven of the
  tune's must pass, and all three of the band's. The tune's eight, with the
  least difference: register, the median pitch 4 semitones apart and the
  verse's top 3 or more under the hook's; range, the chorus 3 semitones wider;
  rhythm cell, under 40 percent of onset places shared (always); where lines
  start, a different class of start in three lines of four (always); held
  notes, 15 points more of the chorus's sounding time in notes of two beats or
  more, its longest note twice the verse's; pace, notes a bar differing by 30
  percent in the subgenre's direction; line pattern, a different pattern, and
  a different line length where the section is 16 bars; hold on the beat and
  the chords, 10 points of early notes and 15 points of chord notes. A verse
  that fails is written again; the hook is never rewritten to pass.
- WIZ-28.31 The verse writer, in order: a count of syllables for each line
  (such as 8, 4, 8, 4 for a long line and a tag); a rhythm cell drawn until it
  shares under 40 percent of its places with the hook's row; a reciting note,
  the third or the fifth, with its neighbors, never the degree of the hook's
  long note, which is the verse's withheld note and is never a beat long or
  more in the verse; four lines as A, A, B, A' or A, A', B, C, the third
  reaching the verse's own top about two thirds through, 3 semitones under the
  hook's top; a handoff, the verse's last note a third to a fifth under the
  chorus's first stressed note; and a tag that is the verse's own small hook,
  one rhythm every time on one to three pitches, unlike the chorus's rhythm
  (HOOKS, "Hold something back"; PHRASING, "How a Tag Works").
- WIZ-28.32 Contrast has a ceiling. Between a verse and its chorus the key
  (unless a change is chosen), the tempo within two percent, the core players,
  the groove family and the scale's color stay, and one thread runs: the
  handoff of WIZ-28.31 and, from verse 2, the hook's rhythm once in the
  verse's last line. A verse that keeps none of these is the start of a
  medley.
- WIZ-28.33 The rhythm of a line and of the main idea is made, never picked
  from a list of rows: from a syllable plan, a rhythm family, a start and the
  early-note pass, then checked. A subgenre's data holds the idiom (which
  families and plans are at home, which pushes are not), never the rows.
- WIZ-28.34 A solo's first layer is a line of target notes: one for each
  chord, on the bar the chord arrives, a note of its chord (the third first;
  the seventh where the subgenre uses sevenths; the fifth or root in the plain
  families and at a close), next targets a step apart where the chords allow,
  so that the skeleton alone is a slow tune that rises as the solo rises.
  Every sentence is written toward its target, arriving by a step, a half
  step, or a note above and a note below. Over a vamp the targets are the
  mode's color notes in turn. The mode is the song's (LEADS, "The Core Theory:
  Target Notes").
- WIZ-28.35 A solo's second layer is sentences from a small pool. The pool
  holds two or three motifs of three to six notes: the first from the song
  (the hook's rhythm on new notes, or the verse's motif), the second one of
  the player's signature figures, a third only at the low point of a long
  solo. Every sentence is a pool motif or the sentence before it changed by
  exactly one named operation: say it again on the new chord; change the tail;
  sequence it a step or a third higher, three in a row at most, the third
  broken; displace it by an eighth or a beat; turn it over; fragment it to its
  last notes; shorten its notes; widen its leap; set a three-note cell across
  the bar; stretch it; lift it an octave. Never one operation more than three
  times running; a fresh motif only at a stage's first sentence; seven
  sentences in ten trace to a pool motif; three sentences running never start
  at the same place in the bar; a run of more than five steps one way happens
  once, into the peak. Sentences are two bars with a rest of a beat or more,
  and shrink in a climb (BAND_INTERPLAY, "The chunks often shrink").
- WIZ-28.36 A solo's third layer is its story, a row of stages, each with a
  height, a pace, a share of rest and a loudness the sentences are written
  inside: a statement (the motif from the song, low and sparse, 40 to 50
  percent rest); a conversation (a call, then space the band answers in); a
  development (the motif worked, in the middle of the range); a climb (the
  upper third, six to ten notes a bar, sentences of a bar and then half a
  bar); a peak (the top note once, or the longest held note, the band landing
  with it); and a resolution or a handoff (the hook's head as the cue, the
  last note a note of the next section's first chord on its downbeat). At 8
  bars: statement 2, development 2, climb 3, peak and handoff 1. At 16:
  statement 4, development 4, climb 6, peak and handoff 2. At 32: a small arc
  with a lesser peak near bar 13 at three quarters of the height, then a
  second pass from the middle with the second motif to the real peak near bar
  29. Sixteenths run only under about 130 BPM. Longer solos are WIZ-55.1.
- WIZ-28.37 Every line has a shape of loudness and of joining. It grows to its
  goal note (the longest note on a strong beat in its second half) and falls
  after, the rise slower than the fall, about 8 to 12 louder at the goal, its
  last note the softest, strong beats a little over weak ones. Notes are
  joined inside a line; a repeated pitch is struck again with a gap; a line's
  last note is shortened and softened. Breaths are of three sizes, sized in
  time: a catch breath inside a pair of lines, a fuller one after the pair,
  the fullest at the section's end (MELODY, "Phrasing A Line").
- WIZ-28.38 A line may place one leaning note: a step above a chord note on a
  stress, resolved down by step inside a beat (two beats in a slow song),
  softer than its resolution. The rate is the section's: a ballad's verse one
  a line, a chorus one in two lines, never on the hook's long note unless it
  is the hook's odd detail. In the roots subgenres the tune rests off the
  chord unresolved instead (WIZ-28.11).
- WIZ-28.39 Feeling is built in an order of worth: the loudness shape of each
  line; how notes end and join; silence; harmony that does one unexpected
  thing; tempo by section; and last, small offsets of timing. Nothing is
  shaken at random to seem alive (MELODY, "Phrasing A Line").
- WIZ-28.40 An instrumental is led by a theme, never by its accompaniment. Its
  theme is made as a hook is, with a longer span (four to eight bars), a wider
  range and one odd detail; it is stated plainly inside the first 30 seconds,
  left, and restated, each return by a recipe of WIZ-28.28 or an operation of
  WIZ-67.4. Where a sung song would repeat a verse, an instrumental develops:
  a second theme derived from the first, a passage of the theme's head in
  sequence over moving chords, the theme passed to another player. The harmony
  moves more than under a singer: a middle section with chords of its own, one
  color of WIZ-16.14 at least, and a key plan by the subgenre's share
  (WIZ-55). While the theme sounds, every figure under it is in a lighter
  state and out of its register; a background figure is in front only in an
  intro, a re-intro or a join.

## WIZ-26 Rhythm and groove: the drummer and the feel

- WIZ-26.1 The drummer's part is written as jobs, not notes: time, the
  backbeat, the kick, color, and punctuation, each piece of the kit on a track
  of its own (MUSICIANSHIP_MAP, "Groove").
- WIZ-26.2 Kick and bass are one instrument. The kick bar is drawn first from
  the subgenre's vocabulary; the bass's main notes land on kicks, and kicks
  under a long bass note are thinned. In dance music the two take turns
  instead (RHYTHM_AND_GROOVE, "Kick and bass"; BASS_LINES, "With the kick").
- WIZ-26.3 Where a riff leads, the kick takes the riff's accents and the rest
  of the kit plays as ever.
- WIZ-26.4 Bigger is not busier. As a section grows the time-keeping hand
  plays fewer, heavier notes: closed eighths, then open eighths or the ride,
  then quarters on a crash. The surface changes with the section and the
  groove holds for the whole section (ARRANGING_ADVICE, Q2, drums;
  RHYTHM_AND_GROOVE, "Change the surface, keep the groove").
- WIZ-26.5 Each genre keeps its own way of rising: sixties pop in its
  percussion layer, soul in a companion on the backbeat, funk in accents and
  ghost notes over an unchanged groove, disco in the hats, blues in loudness
  alone (ARRANGING_ADVICE, Q2).
- WIZ-26.6 Fills follow the weight of the join: a marker every four bars, a
  beat or two at eight, half a bar to a bar into a new section, the biggest
  into the last chorus. A fill lasts half a second to two seconds by the
  tempo, lands on the next first beat with crash and kick, and is never the
  same twice running (RHYTHM_AND_GROOVE, "Fills", "Fills and Form, at Length";
  ARRANGING_ADVICE, Q6).
- WIZ-26.7 A fill may be less: a bar of kick alone, or silence.
- WIZ-26.8 Loudness is the instrument: every part has accents, ordinary
  strokes and ghosts, placed by the beat and the phrase and never at random.
  Ordinary playing is written at 80 to 100, accents above, and the top is kept
  for the last chorus. Ghost notes come by the subgenre's share
  (RHYTHM_AND_GROOVE, "Swing by Subdivision and the Velocity Ladder",
  "Measured: Drum Kits by Style"; ARRANGING_ADVICE, Q24, item 3).
- WIZ-26.9 Swing goes on the busiest subdivision a part is written in, and
  kick, bass and hats share one grid. The song takes the factory groove
  nearest the subgenre's swing; a style written in triplets swings as written.
- WIZ-26.10 Timing is tight unless the subgenre has a looser groove. Each
  player keeps to one side of the beat, set on the track's own Rush and Drag,
  which do nothing until set.
- WIZ-26.11 A machine plays exactly on the grid, with accents in place of
  ghost notes, in the four-on-the-floor subgenres and the subgenres that used
  one (DRUM_MACHINES). The subgenres built on a drum break are WIZ-26.14.
- WIZ-26.12 Each drummer has two or three fills and one marker of the player's
  own, drawn from the song's seed in the subgenre's vocabulary, which recur
  through the song (ARRANGING_ADVICE, Q17, signature cells).
- WIZ-26.13 A drum solo is a theme on the snare, the theme moved round the
  kit, a build, a peak and a bar that plays the band in (RHYTHM_AND_GROOVE,
  "How Drum Solos Are Built").
- WIZ-26.14 Drums are played in a third way, beside a person and a machine: a
  person's two bars, looped. The two bars are a drummer's, with ghost notes,
  an uneven kick, hats that lean late and every stroke at its own loudness;
  they are then repeated exactly, as a loop of a recording is. The leaning
  steps are held by a Timing generator's Rush and Drag rows, which repeat each
  pass. Fills are re-cuts of the same hits, never new playing: the bar
  restarted from its third beat; the snare repeated in sixteenths, then
  thirty-seconds; one beat looped four times; a beat of silence where a slice
  is left out. It is the default of the subgenres built on a drum break. Exact
  repetition is the rule of machine music; the grid is one way of having it.
- WIZ-26.15 Where timing moves, it moves for a reason a player would have,
  never by a draw on each note. In order of worth, each off in the machine
  subgenres: the tune's early notes and breaths; tempo by section (a chorus
  one or two percent faster; a slowing over the song's last bar or two; by the
  subgenre's share a slowing of three to six percent over the last bar before
  the last chorus, the chorus back at tempo); each player on one side of the
  beat for the whole song, kick and bass moved together; a line's last note
  and its goal note a little long. All but the tune's phrasing is off unless
  Performance is toward loose.
- WIZ-26.16 A machine's drum bar is written as an A and a B and a marker: B
  differs by one hit and plays as every fourth or eighth bar. Every layer has
  an accent pattern: a row of equal sixteenths is dead, and the same row with
  two loudnesses in a pattern of three against the bar's four is a groove
  (DRUM_MACHINES, "What the Step Sequencer Did to Rhythm").

## WIZ-21 The band: roles, states and how players share space

- WIZ-21.1 A band is roles: the tune, the answer, the chords, the bass and the
  time, with a pad or a color at most. Each player has one job and one home
  register; a role may pass between players from section to section
  (BAND_INTERPLAY, first section, "What to take from all three").
- WIZ-21.2 A player has four or five states, "out", "light", "medium",
  "strong" and "full", and each state is a different thing to play, drawn from
  the subgenre's vocabulary for the instrument, never one figure scaled: a
  bass holds roots, then plays the kick's rhythm with an approach note, then
  pumps eighths; a guitar picks, chugs muted, strums open, rings
  (ARRANGING_ADVICE, Q2, the tables).
- WIZ-21.3 Each player has change points of its own, so the band never changes
  all at once, and a steady player changes only twice in a song
  (ARRANGING_ADVICE, Q1, "Stagger the thresholds").
- WIZ-21.4 A player is a type, which chooses a family of figures and bundles
  the traits that go together: one who anchors, one who is busy, one who is
  melodic, one who leaves most out, one who shows off. With it go two or three
  signature figures from the seed and a profile of loudness and placement. The
  type is the one choice a person makes about a player's character
  (ARRANGING_ADVICE, Q17, Q18).
- WIZ-21.4.1 The types, what each is and what each is called, are discussed
  with the user before any building starts.
- WIZ-21.5 The tune has right of way: while it sounds, nothing else plays in
  its register, and accompaniment is written under it at about four fifths of
  its loudness (ARRANGING_ADVICE, Q19, rule 4).
- WIZ-21.6 One answerer at a time. The first verse has no answers; an answer
  starts after the tune's line has landed and is out before the next; the job
  rotates by section, and answers are written anew at each return and grow
  busier as the song builds (BAND_INTERPLAY, "Call and answer";
  ARRANGING_ADVICE, Q4, Q19, rule 5).
- WIZ-21.7 One busy chord part at a time: where two chord instruments play,
  the subgenre pairs them, one chopping and one holding. One pad at most. A
  keyboard plays nothing below C3 where there is a bassist.
- WIZ-21.8 One fill at a time: at a phrase's end the drummer fills or the bass
  runs, never both.
- WIZ-21.9 Doubling is on purpose: bass and guitar on a riff in octaves, horns
  in unison on the hook at the top, a second instrument on the tune. Two parts
  a step apart in one register by accident are prevented.
- WIZ-21.10 Who is in follows the section's size: one or two players at the
  bottom, three or four in the middle, five or six high, everyone at the top;
  horns and backing voices are silent for whole sections, usually the first
  verse (ARRANGING_ADVICE, Q19, rule 9; Q2, horns).
- WIZ-21.11 Chord instruments share a budget of note starts a bar, by the
  section's size; over it, the player of least priority is thinned.
- WIZ-21.12 Toward a riff each player has a role: plays it, doubles it an
  octave away, hits its accents, or stays out. Under singing the riff
  simplifies, to fewer notes, muted, or its first half, and it is whole in the
  intro, between sung lines and after the chorus (BAND_INTERPLAY, "A Riff
  Belongs to the Song").
- WIZ-21.13 The bass's way is the subgenre's home way or a neighbor of it, and
  may change by section: held roots under a verse, pumping eighths under a
  chorus. Its last beat before a chord changes leads in, by a half step, a
  scale step or the new chord's fifth (BASS_LINES, "What Every Bass Line
  Decides", "Choosing a Way").
- WIZ-21.14 Genre tells are designed against: in rock, every change on the
  first beat for every player; in sixties pop, a busy beat and a root-bound
  bass; in soul and funk, parts that each sound complete alone; in blues, a
  lead with no space and no answer (ARRANGING_ADVICE, Q23, the tells).
- WIZ-21.15 An instrumental gives the tune to the subgenre's lead instrument,
  moves the answering to another player and drops the backing voices. One
  guitarist both answers between the sung lines and takes the solo
  (BAND_INTERPLAY, "In an instrumental").
- WIZ-21.16 The band differs between a verse and its chorus on three counts,
  all of which must hold: the time-keeping surface changes what it strikes
  (WIZ-26.4); the chord players' mean note length in the chorus is twice the
  verse's, or the reverse in a subgenre that chops its choruses; and one or
  two more players are in, with the band's sounding span, lowest note to
  highest, 5 semitones or more wider.
- WIZ-21.17 A solo of 16 bars or more has a slope of its own for the band, one
  step a stage, the players changing at different stages. Statement: drums
  light, on closed hat or cross-stick; bass on held roots; the chord player
  light or out for four bars; no answerer. Conversation: a small marker ends
  each call; short chords in the soloist's rests only; the answerer plays the
  soloist's last notes or rhythm a beat after the call lands. Development:
  full backbeat; the bass moves; steady chords. Climb: ride or open hat, a
  fill every four bars and then every two; the bass pumps, or holds V in the
  last four bars; open, ringing chords with pushes every two bars and then
  every bar. Peak: a crash, stops, or one struck chord left to ring under the
  held note. Handoff: the song's largest fill but one, or silence under a held
  note; the bass walks to the next root. One answerer and one fill at a time
  hold here too (BAND_INTERPLAY, "Trading").
- WIZ-21.18 The types of a band are never all alike: at most one busy player
  among the chord players and the bass, the budget of WIZ-21.11 holding the
  rest.

## WIZ-47 Energy, with size, busyness and tension inside it

- WIZ-47.1 A section has one visible number, Energy, 1 to 10, and a direction:
  level, rising or falling. No player reads Energy directly (ARRANGING_ADVICE,
  Q1).
- WIZ-47.2 Inside, each subgenre turns Energy into Size (loudness, thickness,
  sustain, width of register, how many play) and Busy (notes a bar,
  subdivision) by a pair of curves: a ballad's Size climbs while its Busy
  hardly moves; punk is flat and high in both; funk grows by adding players; a
  dance track grows by layers and open hats.
- WIZ-47.3 Tension is a third value the chart keeps: it rises with harmony
  held away from home, with syncopation and density, and with an odd length.
  It lets a bridge be quiet and uneasy and a chorus loud and settled, and it
  chooses between a build and a plain pickup at a join (SONG_STRUCTURE,
  "Tension Is Not Energy"). In a song nobody sets it. In a layered track it is
  worked out as WIZ-47.16 says, and in a movement the planner sets it from the
  key plan (WIZ-47.17). It has no field until it is heard to need one; the
  layered track's breakdown, the lowest bar of the chart and the center of the
  track, is where that is expected first.
- WIZ-47.4 A song's Energy comes from an arc, the subgenre's by default:
  rising in steps with one drop before the last rise; one long climb; starting
  big and dropping to the verse; loud choruses and quiet verses; a player
  added each section; build and drop, twice; one long breakdown; a step higher
  each chorus of a twelve-bar form; a peak and a quiet close; coming home
  quiet; a swell and a fade; and level, for techno and funk, with small
  variation inside it (ARRANGING_ADVICE, Q3).
- WIZ-47.5 Contrast, one value for the song, stretches or squeezes the arc
  about its middle: what is heard is the step between sections, not the level.
- WIZ-47.6 The peak is the arc's: one, at the last chorus, unless the arc says
  otherwise, with a drop before it for the rise to come from. A level arc has
  no peak and is given none; a form of two drops has two near-equal peaks by
  design. A stripped first pass of the last chorus is a switch over any arc.
- WIZ-47.7 Energy never rewrites a tune: it changes who plays, each player's
  state, the doubling and the loudness.
- WIZ-47.8 A section is lifted by adding one or two things, never everything:
  of more players, a fuller state, an open cymbal and harder strokes, the plan
  spends at most two at a boundary, so a chorus never arrives too loud and
  nothing is corrected afterwards (SONG_STRUCTURE, "What Makes a Chorus
  Good").
- WIZ-47.9 At each return one or two things are added and last the whole
  section, in this order of notice: a percussion layer, the bass moving more,
  a doubling, a counter-line, a wider register, a new instrument. Verse 2
  keeps one thing from chorus 1 (ARRANGING_ADVICE, Q4).
- WIZ-47.10 The last two bars of each verse differ, since each leads somewhere
  else.
- WIZ-47.11 In the band genres a chorus may play one or two percent faster and
  the ending may slow; never in the electronic genres (ARRANGING_ADVICE, Q24,
  item 6).
- WIZ-47.12 Space is planned, as loudness is. In every section under Energy 8
  at least one player of the band is out. The tune is silent for one bar in
  eight at least, outside a chorus's hook lines, and rests 20 to 40 percent of
  a section. One section of the song is played by one or two players alone.
  Before the song's largest join the band is thinner than in the section
  before it, so that the rise comes from below (SONG_STRUCTURE, "Intro Into
  the First Verse").
- WIZ-47.13 The plan is made from the peak back. (1) The peak is fixed at the
  top Energy with what nothing else has: two or three things of the last
  chorus's lift, the top stroke of loudness, every player in. (2) The valley
  before it is at least three steps of Energy under it. (3) The first chorus
  is capped two steps or more under the peak. (4) Every remaining thing the
  band can add is listed in the order of notice of WIZ-47.9 and dealt out from
  the last return back to the first, one or two each; the first verse gets
  what is left. (5) Where the list runs out, the plan makes its rises by
  taking away first: a player out for the four bars before a join, a stripped
  first half of a verse. (6) The intro's stages are placed under the first
  verse, or at the first chorus's level with a drop.
- WIZ-47.14 Three curves are kept side by side for the whole song and shown to
  nobody but the checks: Energy, Tension, and the height of whoever is in
  front. The peak is where two of the three are highest together. Feeling
  comes from the places they part: a quiet, tense bridge; a loud, settled
  chorus; a verse that climbs in pitch while the band stays down.
- WIZ-47.15 In a layered track Busy and loudness hardly move, so Size is two
  things: how many layers play, weighted, and how open the moving sound is. A
  section at one Energy can be more layers with a sound muffled or fewer with
  it open. The subgenre chooses which is spent first: the sparest spend
  openness first and layers last; house spends layers first; trance spends
  both at the drop and little before it. A section's direction is its sweep.
- WIZ-47.16 In a layered track Tension rises with a sound closing or opening
  without arriving, with the floor missing, with a roll doubling, and with
  harmony held off home; release is their meeting on one first beat. A drop
  outweighs the last full section before its breakdown by at least one layer
  and one step of openness, since tension that is not released is the
  commonest fault of a made track. The sparest subgenres hold tension level
  for minutes and are given no build.
- WIZ-47.17 In a movement the planner sets Tension from the key plan: it rises
  with distance from home, with time on a dominant that has not resolved, with
  units getting shorter and with a close put off, and falls at a full close at
  home. It and Energy part ways: a development's end may be soft at the
  highest Tension, a closing section loud and settled.

## WIZ-58 Joins, starts, endings, and what the band does together

- WIZ-58.1 Every boundary has a join, chosen from seven things: how far and
  which way the Energy moves; which boundary it is; the join used last, never
  the same twice running; the tempo, since a join is sized in seconds; the
  chord the section ends on; whether the tune has pickup notes, which a busy
  fill would cover; and the subgenre's own list of what belongs and what
  sounds wrong (ARRANGING_ADVICE, Q5, Q6).
- WIZ-58.2 A join is harmony, rhythm and texture at once: the approach chord
  of WIZ-16.5, the fill or the silence, and who drops out or enters. A
  boundary with no change of Energy still gets a small marker.
- WIZ-58.3 The join out of the bridge and into the last chorus is the song's
  largest; the join into the first chorus is modest.
- WIZ-58.4 Rising joins: fill and crash; a build (snare on every beat, toms, a
  rising bass, a swell); a drop-out and crash; a pickup; stop and slam; a
  push; stops; a walk in the bass; and straight in. Falling joins: a hard
  drop; a ring over; a drop to one player; a tail and a breath; a re-intro;
  and straight in (SONG_STRUCTURE, "Verse Into Chorus", "Chorus Into Verse",
  "Out of the Bridge").
- WIZ-58.5 The band does things together, as marks of the chart that every
  player in the section reads in the same bar: a push, the next chord an
  eighth early with bass, chords, kick and crash at once; stops, two to four
  accents together in a last bar; a chord struck once and left to ring; stop
  time, beat one and silence under the tune; and the one silence of WIZ-56.10
  (RHYTHM_AND_GROOVE, "Pushes Ahead of the Bar"; ARRANGING_ADVICE, Q24, item
  2).
- WIZ-58.6 An intro is a known shape with two or three things adjusted: a
  count or fill and straight in; the riff alone, then the band on the riff;
  the main idea stated by an instrument, then a drop to the verse's groove; a
  vamp with a lick over it; a layered build, in stages (WIZ-58.12); a prelude
  and then the hit; the turnaround from the top; chorus first. The subgenre
  has its own, four shapes at least (SONG_STRUCTURE, "Intros as Shapes").
- WIZ-58.7 An intro differs from the first verse in at least one of density,
  level, register or material. Holding the bass back for the verse is the
  first device tried.
- WIZ-58.8 An intro's exit follows its shape: a fill and crash after a riff, a
  prelude or a turnaround; a drop to bass and drums after an intro at the
  chorus's level; a stop with a beat of silence; a build on a held chord; or
  carrying on under the verse after a vamp or a layered build, the player who
  stated the main idea stopping for the singer.
- WIZ-58.9 What opened the song returns with no field: a riff or a stated main
  idea comes back as a re-intro of two or four bars after the first chorus; a
  prelude returns only as the ending; a layered build returns reversed. Each
  return is an ordinary section a person edits or deletes.
- WIZ-58.10 An ending is the subgenre's, resolved before its last note: a held
  chord with a crash; a hard stop; a big finish; a tag, the last line two or
  three times, with a turn to vi before the true close; a slowing into a held
  chord; players leaving one at a time; the opening riff alone; a turnaround
  walked down; or a vamp that fades with something still changing in it
  (SONG_STRUCTURE, "How Songs End", "Into the Ending").
- WIZ-58.11 An ending mirrors its start: layers in, layers out; riff first,
  riff last.
- WIZ-58.12 A layered intro is two to four stages of one phrase each. A stage
  lasts 4 to 8 seconds: two bars at 120 BPM and under, four above. Each stage
  adds one player, or one pair that enters as one. The whole runs 8 to 16 bars
  and at most about 20 seconds at the single Length, 30 at the long one; its
  last stage is where an instrument states the main idea, or where the riff
  arrives (SONG_STRUCTURE, "Intros as Shapes").
- WIZ-58.13 The order of entry is the subgenre's, as data, two or three orders
  a subgenre: in groove-led band music, the drums, then the bass, then one
  chord player, then the lead's statement or a lick; in riff-led rock, the
  riff alone, then a fill, then drums and bass together on the riff; in a
  ballad, one instrument alone, the rest held back into the verse and the
  first chorus. Starts with names the shape, and a person may start from
  another player.
- WIZ-58.14 Every stage is worth hearing alone. Stage 1, the drums: the song's
  own kick bar with the time-keeping hand, the backbeat held back or on a
  cross-stick, so that the listener learns the song's rhythm before any pitch.
  Stage 2, the bass: in by a slide or a pickup note, on the verse's or the
  riff's figure, telling the key and the chords before any chord sounds. Stage
  3, one chord player in its light state, where the full backbeat arrives.
  Stage 4, the lead or everyone: the main idea's figure once, with the intro's
  only crash on the stage's first beat, or the riff with the whole band. Each
  entering player comes in with a small marker of its own, never cold on the
  beat, and a small drum marker ends each stage.
- WIZ-58.15 A layered intro leaves the verse something to change. Its exit is
  one of three, by the shape's Energy: the lead that stated the main idea
  stops and one more player thins as the singer enters; or the intro builds on
  the chorus's chords and level and drops to bass and drums for the verse; or
  the build stops for a beat and the verse starts small. Its last stage is
  never louder than chorus 1 will be.
- WIZ-58.16 A prelude (one instrument or a held sound, 2 to 4 bars, no beat)
  may stand in front of stage 1 in the subgenres that have it. The layers
  leave in the reverse order at the ending, and the same plan serves a
  stripped third verse or a breakdown in the middle: down to drums and bass,
  then the players back one at a time into the last chorus (SONG_STRUCTURE,
  "Layered rebuild").
- WIZ-58.17 The layered track's joins are production moves. Rising: a layer
  in; the kick out for the last bar; a roll that doubles; a riser; the sound
  opening; a bar without drums; a beat of silence; straight in. Falling: drums
  and bass cut; the sound slammed shut; a layer out; an echo left ringing;
  straight in. What sounds wrong is the subgenre's list: a roll and a riser in
  the sparest techno; a long build in big beat; a tom fill or a slowing
  anywhere.

## WIZ-2 Electronic genres: their own model, on the built-in synths

- WIZ-2.1 An electronic track is not verse and chorus. Its sections are intro,
  groove, build, drop, breakdown and outro, in blocks of 8, 16 and 32 bars;
  its form is the schedule of which layer enters or leaves at which block; its
  joins are a kick taken out, a snare roll doubling its speed, a filter
  opening and a bar without drums, never a tom fill (ELECTRONIC, first
  section; ARRANGING_ADVICE, Q5, the table).
- WIZ-2.2 Repetition is exact and one thing changes at a time. Variation at
  random and timing loosened to seem alive are the tell of a machine
  pretending to be a band (ARRANGING_ADVICE, Q23). On the grid with loudness
  in two or three levels is the way of the four-on-the-floor subgenres; a
  looped break (WIZ-26.14) is loose inside its two bars and exact in its
  repeats.
- WIZ-2.3 The main idea is the subgenre's: the rhythm of a chord stab; a bass
  line; a one-bar figure on one or two pitches with a slow change of tone; an
  octave bass under a bright lead; a chord figure whose top notes trace a slow
  tune; a line made by which notes are loud, short or tied. A rhythm, an
  accent pattern or a controller's shape may be the hook (ARRANGING_ADVICE,
  Q16).
- WIZ-2.4 Figures of 3, 5 or 7 steps against 16 are a choice of the subgenre,
  written as patterns of that length. Such a figure restarts at every
  section's first bar, so that it lands where the section does.
- WIZ-2.5 The synth-pop kinds and the tune-led chip kinds are songs and use
  the song model, with a machine drummer.
- WIZ-2.6 The parts are made on the built-in synths, each given an engine
  chosen for its job; General MIDI sounds only where FluidSynth is installed
  and a person asks. A line on the Apply tab says what kind of sound each part
  wants.
- WIZ-2.7 The kick and bass switched on and off as one belong to the dance
  subgenres that have it, each researched before it is given; where a subgenre
  has it the two leave and return in the same bar, and where it has not they
  are scheduled apart; a subgenre with no drums has none.
- WIZ-2.8 A part is a layer: one sound with one job (the pulse, the backbeat,
  the top, the low line, the figure, the bed, an event), on one track. Its
  states are out, muffled, half open and open; a drum's are out, plain,
  accented, and with its open or ride partner. Each state that differs in
  notes is a pattern; the rest is the position of a filter. A layer has no
  type of player. From the subgenre it has an entry rank, a weight (the kick
  and the bass weigh most, a hat least), what moves its sound (brightness,
  note length, echo, octave, nothing), and at most two layers of a track carry
  the mark "kept for the drop". Each drum is a layer of its own, since each
  enters alone; a looped break is one layer.
- WIZ-2.9 The schedule is written by rule, each step reading only choices and
  the chart, so that a person's change to one section moves nothing else. (1)
  The arc gives each section an Energy, and the subgenre's curves turn it into
  a weight of layers to reach and an openness of the moving sound. (2)
  Sections are walked in order: to rise, the next layer by rank enters, then
  another if the weight is still short, never more than two at a boundary;
  what is missing is spent as openness or as the hats' next state; marked
  layers wait for a drop. (3) The main idea's layer is in, muffled, by the
  section that holds second 30, whatever its rank, unless the subgenre relaxes
  it; where a tune is being saved, a figure that hides it takes its place. (4)
  A breakdown does not walk: it sets the layers the subgenre's breakdown
  keeps. (5) A build keeps the breakdown's layers and adds only event layers
  and the hats. (6) A drop restores every layer of the last full section
  before the breakdown and adds a marked layer, one at each drop. (7) The
  outro is the intro walked backward, harmony and bass leaving first. (8) A
  reserve is kept: before the last drop, one layer and the moving sound's last
  step of openness are unspent.
- WIZ-2.10 A build is a section whose only job is its direction: 8 bars, 16 at
  the extended length of the subgenres that have long builds. It is written
  from a kit of moves, of which the subgenre picks two or three: a roll on the
  snare or clap that doubles (quarters for 4 bars, eighths for 2, sixteenths
  for 1, thirty-seconds for the last half bar); a riser; the kick taken out
  for the last 1, 2 or 4 bars; the main idea shortened (8 bars, then its last
  2, then its last half bar, repeated); the moving sound opening. Its last
  beat or bar is empty or nearly so.
- WIZ-2.11 A breakdown removes the floor: the kick always, the bass nearly
  always. What remains is what the subgenre wants heard: the chords held; the
  stab and a voice-like figure; the riff alone; or everything but the kick,
  for 8 bars. Every track takes the floor away at least once, and the one
  silence of WIZ-56.10 belongs in the last beat before the biggest drop.
- WIZ-2.12 A drop is the first bar after a build: everything returns at once.
  Its first beat carries the kick, the bass's root and a burst of noise
  standing for a crash. Nothing else enters for 8 bars, or the arrival is
  blurred. A second drop is not the first: the same main idea with one or two
  things added and kept (an octave doubling, the open hat, a counter-line).
  Loudness is planned back from the fullest drop, so that the limiter never
  makes the drop smaller than the breakdown before it.
- WIZ-2.13 A sweep is a controller moving one sound's brightness across a
  whole section, never reset inside it and never both opening and closing
  within 8 bars. A riser is an event layer of its own: one long note, its
  filter or pitch climbing, cut dead at the drop. One sound is moving slowly
  in almost every section.
- WIZ-2.14 The main idea is withheld and revealed. It is heard early and
  incomplete (muffled, or without its bass, or as a rhythm with no chords, or
  as the top notes of a figure) and whole only once the track has earned it;
  the reveal is the event a listener remembers. A muffled and an open state,
  or a hidden and a plain one, are two faces of one idea, never a second idea.
  Where a tune is the main idea it is not heard alone before the breakdown,
  only its outline.
- WIZ-2.15 What keeps a loop from being forgotten, beside the reveal: at each
  block one thing a listener can name changes, two at a drop; the parts
  interlock, each leaving the steps the others use (the bass between the
  kicks, the stab off the beat, the hats' accents where the stab is silent),
  so that the composite rhythm is the hook as much as any part; and the loop
  has one odd detail, exactly one (one hit early, one note outside the chord,
  one step that slides).
- WIZ-2.16 Minimal techno, as the sparest case. Tempo 125 to 135; something
  changes every 16 or 32 bars; Contrast low. The main idea is a one-bar figure
  on one chord or one or two pitches, every note the same for the whole track,
  changed only in brightness, note length and echo. Entry: kick, hats, bass,
  the figure muffled, clap, percussion. No build, no riser; the middle is the
  kick and clap out for 8 bars, the bass staying, and the kick's return on a
  first beat is the event. The arc is a terrace that never falls far. The
  figure may wait a minute. Its main idea has no shape, reach or ending to
  choose, and nothing says so.
- WIZ-2.17 House. Tempo 118 to 128, a light swing on the sixteenths by the
  kind; something changes every 8 bars; Contrast in the middle. The main idea
  is the rhythm of a chord stab over two bars, off the beat with an early last
  hit, or the bass line; heard muffled from bar 1 and open at the drop. Entry:
  kick and hats with the stab muffled, then bass and clap, then the open hat,
  then the pad. The breakdown is 16 bars of held chords, a voice-like chop and
  the stab muffled; an 8-bar build with a roll and the sound opening; a long
  drop. Its kinds differ by who leads: bright stabs and a voice-like hook;
  soft chords and a moving bass; one squelching line; a swung, hollow bass;
  drums and a one-bar figure.
- WIZ-2.18 Trance. Tempo 132 to 142, on the grid; something changes every 8
  bars; Contrast the highest, prepared. The main idea is an 8-bar tune in long
  notes, and a sixteenth-note chord figure whose top notes trace it. The tune
  keeps the rules of a sung hook (WIZ-28.5, WIZ-28.13) at four times the
  length: notes of half a bar and more, each bar starting on a note of its
  chord; one rhythm cell in nearly every bar; bars 5 and 6 repeating bars 1
  and 2; one leap, upward, into a late peak that is the track's highest note;
  an ending that hangs a step under the note it began on. Entry: kick and hats
  with the figure muffled, bass and clap, pad. The breakdown is 16 to 32 bars
  with no drums, the chords held and then the tune alone; a build with a roll
  and a riser and a beat of nothing; the drop under the tune is the peak.
- WIZ-2.19 Big beat. Tempo 110 to 140; something changes every 8 bars,
  sometimes 4; Contrast high and sudden, a saw of hard cuts and slams. The
  main idea is a low riff of one or two bars on three to five pitches, driven
  hard, and beside it a short shouted figure of two or three notes, rhythm
  before pitch, placed as speech would stress it. Entry: the riff alone and
  muffled, then the looped break and the bass together, then the stab. Kept
  for the drops: a squelching line, the riff's octave doubling. The breakdown
  is 8 bars, the riff muffled with the chop, or the drums alone; the drop
  returns after a beat of silence with no long build. A figure played lower is
  written as the whole figure moved in parallel with longer notes; grit, a
  drive and a bit reduction on the break and the riff, is part of the sound
  each part wants. It is the most song-like of the four, a rock record made of
  loops.
- WIZ-2.20 The pump, where a subgenre has it, is the pad and bass dipping
  under each kick, written as a modulator in time with the beat moving the
  layer's level, never as shortened notes.
- WIZ-2.21 Every dance subgenre holds these draws, four members each at least,
  so that two tracks differ in kind: the kick bar or the kick's variants; the
  hats' accent pattern; the bass's way; the stab's or figure's rhythm family;
  the order of entry (two or three); the breakdown's kind; the build's kit of
  moves; the intro's shape; which sound moves and by what; what the second
  drop adds; and the one thing that changes at each block, drawn without
  repeating (BASS_LINES, "Dance Music Ways").

## WIZ-62 Variety: two songs of one subgenre are two songs

- WIZ-62.1 Two songs of one subgenre, made from the same choices and different
  seeds, differ in class in at least two of melody, harmony, form and groove.
  A class is coarse: for melody, the main idea's shape family and rhythm
  family; for harmony, the mode and the verse's loop; for form, the whole
  shape; for groove, the feel, the tempo band and the kick family. A system in
  which only fills, voicings and pickups differ has failed.
- WIZ-62.2 Draws are spent in the order a listener notices: within two seconds
  the tempo, the feel and the sound; within ten, who opened the song and with
  what; within thirty, the main idea, by rhythm first and shape second; within
  a minute, the harmony's color and how the chorus differs from the verse;
  over the song, the form and the arc; last and least, fills, voicings and a
  changed pickup.
- WIZ-62.3 A song's draws, in that order: (1) the kind of song; (2) the mood;
  (3) the tempo band and feel; (4) the groove: kick bar, backbeat variant,
  time-keeping ladder, percussion layer; (5) the opening and the sound: intro
  shape, sound palette; (6) the main idea: shape family, rhythm family, start,
  odd detail, ending, carrier; (7) the line layouts and the syllable plan; (8)
  the harmony: verse loop, how the chorus relates to it, bridge opening, rate
  of change, approach chords; (9) the form: whole shape, length, the middle, a
  pre-chorus or not; (10) the arc and Contrast; (11) the key and the key plan;
  (12) the players: type, each state's figures, signature figures; (13) the
  things done together and the one surprise. Each has a named source
  (WIZ-56.7).
- WIZ-62.4 What fights when mixed is bundled; everything else is drawn freely.
  Four bundles: flat-side chords with flat-side chords; a feel with its bass
  way and its tune's rhythm; who leads with a form that has a place for it; a
  band with the states it has. The kind of song fixes only who leads, the main
  idea's kind, the form family, the line-up, the part of the harmonic family
  and the tempo bands and grooves allowed. Every subgenre has four kinds at
  least, each differing from every other in three or more of: who leads, form
  family, groove family, the part of the harmonic family, the band, the tempo
  band.
- WIZ-62.5 A list's variety is its effective number, one divided by the sum of
  its squared shares: shares of 35, 25, 20 and 20 give 3.8, and twenty entries
  with one at 60 percent give 2.7. Every list of a subgenre has a floor in
  entries and in effective number, checked by a program (WIZ-60.25).
- WIZ-62.6 The floors, as entries and effective number, for one kind and one
  mood. Frame and groove: kinds of song 4 and 3.5, no share above 40 percent;
  moods with a mapping of their own 5 of the 8 and 3; tempo bands 3 and 2.5;
  kick bars or the dance kick's variants 8 and 4, none above 30 percent;
  backbeat variants 4 and 2; time-keeping ladders 4 and 2.5; percussion layers
  4 and 2.5; fills 6 markers, 6 medium and 5 big, 4 each; intro shapes 4 and
  3; endings 4 and 3; sound palettes 3 and 2.5.
- WIZ-62.7 The floors, continued. Harmony: verse loops a mode 8 and 6, none
  above 25 percent; chorus loops a mode 6 and 4; ways the chorus relates to
  the verse 4 and 2.5; bridge openings 4 and 3; rates of change 3 and 2. Main
  idea: shape families in use 5 of 7 and 4, none above 35 percent; rhythm
  families 4 of 6 and 3.5; odd details 6 of 12 and 4; line layouts 3 each for
  verse and chorus and 2.5; syllable plans 6 and 4. Form and players: whole
  forms a kind and a length 3 and 2.5; arcs 3 and 2.5; bass ways 4 and 2.5;
  figures for each state of each player 3 and 2.5; things done together 4 and
  3; the one surprise 6 and 4.
- WIZ-62.8 Where a style is narrow by nature its floor is lowered in the open,
  with the reason in the data, and moves to where the style varies. A
  twelve-bar blues has one form family: its floors move to feel, turnaround,
  ending, stops, the answering partner and the lead's manner, and it gains the
  eight- and sixteen-bar forms and the one-chord kind as kinds of song.
  Four-on-the-floor has one kick: its floors move to the stab's rhythm, the
  bass's way and the layer schedule.
- WIZ-62.9 At the floors, two songs drawn independently differ in at least two
  of the four in about 98 pairs in 100, and in three or more in about 84. A
  set of ten songs still expects one near-twin pair, which WIZ-62.10 removes.
- WIZ-62.10 A draw left to the subgenre avoids what the set's other
  wizard-made songs of that subgenre already drew, in the first-noticed draws
  alone: kind, groove, the main idea's shape and rhythm families, the verse's
  loop. It reads only the choices the songs keep (WIZ-40.16), gives the same
  answer for the same set, and is a switch a person sees and turns off on the
  Genre tab. It avoids a match in class; nothing ever draws to be far from
  another song, since distance rewards the odd.
- WIZ-62.11 The opening and the sound are first-noticed draws: an intro shape
  and a sound palette are drawn with the kind and the mood, and one palette a
  subgenre is too few.
- WIZ-62.12 In the electronic subgenres variety lives between tracks and never
  inside one: repetition is exact inside a block, and tracks differ by the
  draws of WIZ-2.21.
- WIZ-62.13 Variety never leaves the style: a subgenre's songs stay inside its
  style bands (WIZ-60.23), and each subgenre's data holds a "not this" list of
  the neighbor's habits that stay out.

## WIZ-63 Researching and filling each subgenre

- WIZ-63.1 Each subgenre has a dossier under the same fourteen headings, so
  that two are laid side by side and a missing heading is seen at once: (1)
  what it is, and its tells; (2) kinds of song; (3) moods it has; (4) forms;
  (5) harmony; (6) tempo and feel; (7) groove; (8) the bass; (9) chord
  players; (10) the main idea and the tune; (11) answers, colors and voices;
  (12) joins and things done together; (13) the arc and how it grows; (14)
  sound and production habits, with what notes alone can carry of them.
- WIZ-63.2 Each statement of a dossier carries its certainty: measured,
  practice or judgment; each list its source. A dossier ends with its kinds of
  song and its "not this" list. A dossier is a note, in its genre's file of
  `.claude/notes/music_theory/genres/`, a section a subgenre; it is never a
  design.
- WIZ-63.3 The sources, each with its limit: the theory notes (principles and
  the measures already recorded; thin for electronic styles); clean research
  on a style, paraphrased as principles in Claude's own words, with no name,
  melody, riff, bass line or lyric written down; the chord and section
  transcriptions and the tagged chord dataset on the computer (forms, loops
  and their effective numbers by tag; crowd-made, at low trust); the drummers'
  recordings (kick, snare and hat occupancy, ghosts, fills, how much a kick
  moves from bar to bar; no electronic styles); and the public-domain corpus
  (everything melodic that may be measured, and the baseline of how far apart
  two human tunes of one narrow type lie). Melodic figures come from the
  public-domain corpus alone.
- WIZ-63.4 A principle stays in the notes; a list with shares becomes data in
  the subgenre's file, and the note shrinks to a line pointing at it. Every
  list in the data says where it came from: measured, from how many pieces of
  which source, or a recipe.
- WIZ-63.5 What real subgenres vary by is measured and used as the target: the
  effective number of loops and of whole shapes by tag, of kick bars from the
  drummers' recordings, and the melody distance within one tune type of the
  public-domain collections, each recorded with its source and trust.
- WIZ-63.6 A subgenre's research is enough when five things hold: every list
  meets its floor; each kind of song is a kind (WIZ-62.4); two further sources
  add no habit the dossier lacks; the population tests pass on thirty songs
  (WIZ-60.23); and the listening reel passes, twelve songs told apart and all
  twelve taken for the subgenre (WIZ-60.26).
- WIZ-63.7 A subgenre is full or leaning. A full subgenre meets every floor
  with lists of its own. A leaning subgenre meets the floors by inheriting its
  genre's or its harmonic family's pools with shares of its own, and owns only
  its kinds, its grooves and its states. The page does not say which is which;
  the report does.
- WIZ-63.8 A subgenre is filled in eight steps: (1) the dossier; (2) the
  measures the datasets can give for it, each with source and count, and a
  plain statement where nothing can be measured; (3) the professor's review of
  the dossier (WIZ-38): are the kinds kinds, is anything a neighbor's habit,
  what is the tell; (4) the vocabulary written as data, list by list in the
  order of WIZ-62.3, inheriting pools where the subgenre has nothing of its
  own to say; (5) the floor check; (6) thirty songs through the population
  tests and the style bands; (7) the listening set for the user; (8)
  corrections by ear, recorded in the note, before the next subgenre starts.
- WIZ-63.9 The style data is rebuilt, not extended from the retired templates,
  in this order: the shape of a subgenre's file with every list of WIZ-62.3,
  its floors and the floor check, before any data is moved; then the shared
  pools (the harmonic families, the rhythm idioms by feel, fills by feel and
  size, joins and things done together, the hook's families, the mood table);
  then the first subgenre in full, so that the steps of WIZ-63.8 are
  themselves proved; then the rest, genre by genre.
- WIZ-63.10 Inside a subgenre the lists are written in this order: kinds;
  grooves and the bass; harmony; the main idea's shares and the line layouts;
  the states and figures of each player; joins, endings and surprises. A
  retired template's row is read at the start of each as one entry of a list,
  never as the list, and its tune rhythm rows and single hook shape are not
  carried over (WIZ-28.33). A label of the retired data that does not match
  its data is corrected, never copied.
- WIZ-63.11 Before a genre's data is written its subgenres are settled: one
  too broad for one vocabulary is split or given kinds; ones that differ only
  in feel or meter are merged with that as a choice; a song form filed under a
  dance genre moves onto the song model (WIZ-2.5). Which are kinds and which
  are subgenres is the user's, since both are names a person sees
  (ARRANGING_ADVICE, Q23).
- WIZ-63.12 For the electronic subgenres almost nothing is measured; their
  vocabulary is practice and judgment, and their listening sets carry more of
  the weight than their numbers.

## WIZ-64 Moods: a lean on everything, never the scale alone

- WIZ-64.1 A mood is a lean, never an absolute: it moves each of mode and
  marker chords, tempo, rate of chord change, register and shape of the tune,
  density, articulation, rhythm, arc and ending a third of the way along the
  kind's own window. Every mood works in every subgenre and none is walled
  off. Mode alone is not mood: a fast minor dance track is not sad, and in
  several subgenres minor is the baseline.
- WIZ-64.2 Eight moods, each a plain description until named. Bright: the
  brightest mode the subgenre has; upper middle tempo; a chord a bar with home
  on bar one; a high chorus and a rising shape; ringing, open playing; rising
  in steps to a closed, held ending.
- WIZ-64.3 Playful: major with one borrowed turn; upper tempo; quick chords,
  two a bar at the ends of sections; leaps and rocking shapes; busy with
  rests, short and detached; the top of the style's syncopation; a hard stop.
- WIZ-64.4 Tender: major on its soft side (ii, vi, IV); the lower third of the
  tempo; two bars a chord; a low, narrow, falling tune; sparse, connected and
  soft; few early notes; one long climb or coming home quiet, into a slowing
  and a held chord.
- WIZ-64.5 Bittersweet: major leaning on vi, or a loop that starts there;
  middle tempo; a bright tune over sad chords, ending on 2 or 6; steps with a
  drop, and a turn to vi before the true close.
- WIZ-64.6 Dreamy: major with the major II and no IV, or minor with a major
  IV, with added and suspended notes; lower middle tempo; very slow chords, a
  held bass under them; few long high notes and a pad; almost no syncopation;
  a swell and a fade, left hanging.
- WIZ-64.7 Dark: natural minor with bVI and bVII; lower middle tempo; slow or
  still harmony; a low, narrow tune centered on the home note; Size up and
  Busy down; heavy and sustained, on the beat; one long climb, closed on the
  minor home chord.
- WIZ-64.8 Tense: minor with the flat second or a borrowed major V, home kept
  off strong bars; upper tempo; either fast chords or one held; repeated notes
  and half-step neighbors; busy, short, muted; an odd-length figure and the
  one irregular bar likelier; build and release, left open.
- WIZ-64.9 Defiant: minor or major with flat-side major chords; upper middle
  tempo; a chord a bar, or a riff; high long notes on the beat; Size high,
  accented and ringing, with pushes; loud choruses and quiet verses, to a big
  finish.
- WIZ-64.10 Each subgenre says which moods are common for it, lists them
  first, names its brightest and darkest mode, and may override a lean with
  its reason in the data.
- WIZ-64.11 Mood stays one simple choice. What it moved is shown where it
  lives, marked as coming from the mood: Scale and Tempo on the Genre tab, Arc
  and Ends with on the Form tab. A person changes any of them and the mood
  still holds the rest; `Bksp` gives a field back to the mood. A mood is never
  refused and never warned about.
- WIZ-64.12 A mood carries its budget of harmonic colors (WIZ-16.14) and
  weights the kinds of key change (WIZ-55.5).

## WIZ-55 Key changes, long solos and trading

- WIZ-55.1 A long solo is waves, never one slope. No climb lasts more than
  about 24 bars or 45 seconds. At 64 bars and beyond the solo is three or four
  waves, each the 16- or 32-bar story of WIZ-28.36 in small, each wave's peak
  higher than the last (about 70, 85 and 100 percent of the way up the range).
  Between waves the band falls two steps of Energy and the soloist starts
  again low, with a new motif, the old motif turned over, or long notes after
  fast ones. One wave of the middle is given away: to the conversation with
  the band, to a second player, or to trading. The last wave's peak is the
  solo's only use of its top note and its longest held note, and its
  resolution quotes the hook's head to call the band back.
- WIZ-55.2 Trading fills the form exactly: 4, 4, 2, 2 in twelve bars; 4, 4, 2,
  2, 1, 1, 1, 1 in sixteen. Each answer is the phrase before it changed by one
  operation of WIZ-28.35, or starts on the note the other player ended on; the
  two players sit an octave apart or in different sounds; the chunks shrink;
  the last two bars are played together, in unison or in thirds. It is offered
  only in the subgenres that trade (ARRANGING_ADVICE, Q11).
- WIZ-55.3 A change of key is one of seven kinds. (A) The last chorus rises:
  the last chorus, or its second pass, a half step or a whole step up, entered
  by the new key's V or a beat of silence, never coming back. (B) A brighter
  chorus on the same notes: a verse in the minor and a chorus in its relative
  major, or the reverse; no chord is needed. (C) A brighter chorus on the same
  home: minor verse and major chorus on one home note, or a major verse and a
  chorus with the flat seventh, joined by the V both share. (D) The bridge
  goes away: to a related key (up a fourth; down a third to the flat sixth; to
  the relative minor; up a minor third), entered by a cut, by home made a
  dominant, or by a held note of the tune, and ending on the home key's V,
  held. (E) A step down: one section a whole step lower (a breakdown, a last
  quiet verse, an ending that sinks), entered by a cut after a ring-over. (F)
  A new key by a shared chord: the pre-chorus turns on a chord both keys have
  and the chorus arrives a third or a fourth away, turning back the same way.
  (G) A jam's move: on a vamp, another home on the same notes, or up a fourth,
  returning by the home key's V, held, and then the hook.
- WIZ-55.4 Rules common to every kind. Home first: A and E need two choruses
  at home, D needs one, B and C are the home's own two faces and may start
  with the song. The new key is confirmed: inside the first two bars after any
  change but B, the new key's V and home both sound and the tune sings the one
  note that differs. The hook comes first in the new key, exact in degrees.
  One key event a song, two at the long Length. A change in a bridge takes one
  of the bridge's budget (WIZ-28.14) and is never combined with half time and
  new instruments. A rise of key counts as one of the two things a boundary
  may add (WIZ-47.8).
- WIZ-55.5 The wizard decides at step 1 of WIZ-56.4, with the frame. Gates: A
  needs three choruses or a doubled last chorus, and room at the top of the
  carrier's range; B and C need a family that holds both modes; D needs a
  bridge of 8 bars or more; E needs a breakdown, a third verse or a staged
  ending; F needs a pre-chorus and a subgenre that lists it; G needs a jam;
  Length short gates out all but B and C. Need: A's share rises when the plan
  has run out of things to add, and falls to nothing when two additions are
  still unspent for the last chorus. Mood: bright favors A; bittersweet favors
  B, C and D to the flat sixth; dark favors B, E and D to the relative minor;
  tense favors D up a minor third and F. Then the subgenre's shares, "none"
  the largest in most, and a draw with a named source. The result is a choice
  like any other: shown with where it came from, changed by a person, never
  refused.
- WIZ-55.6 How the tune and the parts handle it. The tune follows by itself:
  it is a pattern in degrees, and the section's scene holds the new key. The
  first key is planned from the last: for kind A it is set one or two
  semitones under the key that puts the hook's top in its window (WIZ-16.17),
  and the pair of keys is chosen to end in one that suits the band. A whole
  step where guitars lead and the lift should feel plain; a half step where
  keyboards or horns lead and it should feel dramatic. For a move of a fourth
  or more the tune is written in the octave that keeps the register plan. No
  pickup crosses the join: the first note after a change is on the downbeat or
  later, and the join is a stop, a held V or a fill. The approach chord is the
  new key's V, in the old section's last bar or half bar, the bass walking to
  it by half steps. The voicing limits of WIZ-16.12 are checked again in the
  new key. A riff-led song takes kind A only by a whole step into another key
  that suits its open strings, or not at all.
- WIZ-55.7 In the layered track a change of key is rarer and simpler. Trance
  and the chord-led kinds of house may raise the last drop a half step or a
  whole step, by small share, at the extended length, only at a join that has
  a build and a gap in the drums; or seat the breakdown on the relative
  major's side of the loop. The rise is the track's one surprise; the bass's
  home note stays in the range of WIZ-16.18, the first key drawn lower to make
  room, never the bass dropped an octave; and the outro then has no harmony
  and no bass for its last 16 bars. Big beat and the sparest techno take none:
  the field holds "none" alone there. A figure moved up a fourth for a phrase
  and back is a variation of the main idea, never a change of key.
- WIZ-55.8 A song does not change key when it is a loop, a twelve-bar form,
  punk, or short; when its home was never made clear; or to cover a chorus
  that did not land. "None" is the resolved choice of most subgenres, on
  purpose.
- WIZ-55.9 A person may set any section to any key. The wizard then writes the
  approach into it and, where a section follows in the old key, the way back;
  the change shows on the section it changes, with its way out there too.
- WIZ-55.10 Two homes heard at once (a minor verse and its relative major
  chorus over a loop that fits both) are marked in the chart as meant, and the
  tune decides each by dwelling on that key's own home note.

## WIZ-54 A jam inside a song

- WIZ-54.1 A jam inside the song is the long solo of WIZ-55.1 on a vamp of one
  or two chords, with three differences. The player in front changes from wave
  to wave. At each low point somebody other than the last leader offers the
  new idea (a bass figure, a change of the chord player's way), the others
  take it up one sentence later, first as an imitation, then an answer, then a
  lead, and it joins the pool, which holds five or six motifs at most. And the
  peak is sustained: four to eight bars of the whole band on full chords under
  one long or repeated high note. The return is written: the hook's head,
  plainly, from the player who carries the next section, then the last chorus.
  A jam outside the song adds one move of key or mode at a low point
  (WIZ-55.3, kind G). It is a written jam, the fixed version of something
  first improvised, and plays the same every time (JAM; LEADS, "Improvise,
  then fix it").

## WIZ-59 The wizard's pages

- WIZ-59.1 Five tabs, in the order the decisions depend on each other: Genre,
  Form, Band, Composition, Apply, which moves Form ahead of Band and
  Composition; `docs/WIZARD.md` says the new order once the page is built.
  Only Genre must be visited: a genre and a subgenre make a whole song, and
  every other field arrives filled with the subgenre's choice, shown with
  where it came from.
- WIZ-59.2 Genre: Genre; Subgenre; the kind of song, the subgenre's kinds with
  "any" first; Mood, the eight of WIZ-64 with the subgenre's commonest first,
  and the scale shown as coming from it; Key; Tempo; Length (short, single,
  extended), with the time it makes; Instrumental, where the genre has a
  singer; the switch of WIZ-62.10; Name. A movement adds Meter and the
  ensemble (WIZ-66.15).
- WIZ-59.3 Form: Arc; Contrast; Starts with; The middle (bridge, solo,
  breakdown, bridge and solo, none; in a layered track none, the kick out for
  8 bars, one breakdown, two breakdowns, a long breakdown); Ends with; the key
  changes (WIZ-59.28); in a layered track how often something changes
  (WIZ-57.11); then a chart of the sections, a bar for each section's Energy,
  in the family's own words.
- WIZ-59.4 A section of the Form tab's list holds: Kind; Bars; Energy and its
  direction; Enters with, the join, marked as coming from the energy until
  changed; Chords, the song's until given its own; Key (WIZ-59.29); In front;
  Answered by, or in a layered track which sound is moving (WIZ-59.23); and a
  switch for each player. Sections are added, copied, moved and removed. No
  other change of a section is offered.
- WIZ-59.5 Band: the band's size (stripped, full band, wall of sound);
  Performance, from tight to loose; Sounds; then a row for each player: in or
  out, the type of player, what the player plays, and the sound. The drums add
  who plays them (a person, a machine, a person looped) and the kit's pieces.
  In a layered track the tab lists layers (WIZ-59.24); in a movement,
  instruments.
- WIZ-59.6 Composition: Chords, the progression by name with its numerals and
  each section's chords in that section's key, the subgenre's own first; the
  main idea, with its kind and who carries it; and a panel for each melody the
  form has. No panel holds a gauge of note-to-note motion (MELODY, "How a
  Writer Thinks About a Song's Melodies", last item).
- WIZ-59.7 A melody's panel holds its picture, as the piano roll draws notes,
  a line saying whether the wizard or a person wrote it, and Listen, Listen
  With Band, Another Take and Edit Notes. Listen plays a hook twice in a row,
  and offers it in place, after the verse's last two bars.
- WIZ-59.8 Another take of the main idea asks which: the same rhythm with new
  notes, the same notes with a new rhythm, or something else. The main idea
  alone has five plain choices that steer a take: its shape, where it starts
  against the beat, how many notes, how high it reaches, and whether it ends
  settled or hanging (HOOKS, "What Makes a Hook Good"; ARRANGING_ADVICE, Q12).
  A loop's choices are WIZ-59.25.
- WIZ-59.9 Edit Notes opens the pattern editor on the melody's pattern. Notes
  a person wrote are never rewritten; what depends on them, the intro's
  statement and the ending's, is written from them.
- WIZ-59.10 Listen is for small parts: a hook, a melody, a section, a join
  (the last two bars of one section and the first two of the next), which is
  how a change of key is heard before Apply. While its sound plays the button
  reads Stop, at the same width. The whole song is heard on Arrange.
- WIZ-59.11 Apply: a summary to read, with the chart of sections and each
  player's sound, then Apply, which is one undo step and shows Arrange.
- WIZ-59.12 Nothing on any tab asks for a chord numeral's function, an
  interval, a share, a swing percentage, a velocity, a register number, a
  cadence type or the word for a change of key (ARRANGING_ADVICE, Q20, "Never
  show that person").
- WIZ-59.13 The wizard never warns, notes or refuses when a choice makes the
  main idea rare or absent.
- WIZ-59.14 Each tab is drawn for the user before it is built, and the user
  names what it shows.
- WIZ-59.15 Back and Next are one line under the tab box, `PgUp < Back   PgDn
  Next >`, each its key and then its name, so that the panels have 11 rows at
  80x24.
- WIZ-59.16 The Form tab's list is the chart: "Song" first, for the song's own
  settings, then a row for each section with its bars and a bar for its
  Energy, then `+ (New)`. A row holds a name of 11 cells, bars of 3 and an
  Energy bar of 5 cells, each cell two steps of Energy with a half cell for an
  odd value, so that 1 to 10 are each drawn exactly. A song of more sections
  than the list has rows scrolls.
- WIZ-59.17 A melody's panel shows its buttons with their keys: `L` Listen,
  `B` With Band, `T` Another Take, `E` Edit Notes; the main idea's panel has
  the first three.
- WIZ-59.18 The Genre tab's fields stand in two columns: Genre, Subgenre, the
  kind of song, Mood, Scale and Key; then Tempo, Length, Instrumental and
  Name. Labels take 14 cells, the left column's values 29 and the right
  column's 15, so that the longest mood with its origin fits. Tempo shows its
  number and where it came from; its range in the subgenre is said in the tab
  box's bottom edge while the cursor is on it.
- WIZ-59.19 The drawings of every screen, in order, are under WIZ-59 in
  `.claude/features/WIZARD_IDEAS.md`.
- WIZ-59.20 A value shown with its origin fits its panel's 33 cells: a value
  that may come from the subgenre has a name of at most 15 cells, since `
  (from subgenre) ▾` follows it, and one that comes from the energy, the arc
  or the mood at most 17 to 19. A longer description is cut to its plainest
  words before it is proposed, and the picker shows the same words as the
  field.
- WIZ-59.21 What a mood moved is shown where it lives, marked `(from mood)`:
  Tempo, Arc and Ends with, as Scale is.
- WIZ-59.22 Where the intro is in stages, the Form tab's Song panel holds the
  first player of WIZ-58.13.
- WIZ-59.23 In a layered track a section's Answered by row gives its place to
  which sound is moving and which way: opening, closing, held muffled, held
  open, or none, marked as coming from the Energy until changed. Answered by
  stays in the subgenres that have answers.
- WIZ-59.24 In a layered track the middle tab lists layers, the whole first,
  then a row each. A layer's panel holds Plays, Job, Pattern (the part's way,
  from the subgenre's vocabulary), Sound, its place in the order of entry,
  with "kept for the drop" as a value, and what moves its sound. The whole's
  panel holds the size, Performance (at "tight"), Sounds and who plays the
  drums. The list follows the track order of WIZ-40.1; the order of entry is
  the field's.
- WIZ-59.25 A main idea that is a loop is steered by five choices of its own:
  how long it runs (a bar, two, or 3, 5, 7 or 12 steps against 16); where it
  starts against the beat; how many hits; how many pitches (one chord never
  moved, one or two, the chords' own); and what moves it over the track. Its
  panel shows the loop as a row of steps, a tune's as a piano roll. A main
  idea with a second face says where else it is heard.
- WIZ-59.26 In a layered track the Apply tab's summary is the schedule: a row
  a layer, a cell 8 bars, drawn with block characters that only report (open,
  half open, muffled, out), and after each row the kind of sound the layer
  wants. It is a new widget, nearest the step grid, proposed with its drawing
  before it is built; the page works without it.
- WIZ-59.27 The main idea's panel holds the kept takes as a field, such as `2
  of 4`, stepped with `[` and `]` as any value is; Another Take adds a take
  and shows it.
- WIZ-59.28 The Form tab's Song panel holds one field for a change of key, a
  picker: the subgenre's choice first, shown resolved, such as `none (from
  subgenre)`; then none and each kind of WIZ-55.3 that the subgenre lists. A
  kind whose gates fail for the song as it stands is left out of the picker.
  Under a rise, only what a person hears as a choice: by a half step or a
  whole step, each shown with the key it makes.
- WIZ-59.29 A section's panel holds a Key field, shown as the key it makes and
  where it came from, such as `E (the song's)` or `F# (from key changes)`.
  `Bksp` gives it back. The Song panel's summary names the keys a song visits
  where there is more than one.
- WIZ-59.30 A layered intro and a solo in stages are a row a stage on the
  chart, each an ordinary section a person edits or deletes.

## WIZ-40 How a song is written into llamatron's objects

- WIZ-40.1 Tracks, in order: the muted guide tracks `CHORDS` and `MELODY`; the
  chord players; the lead and the backing; the bass; then the drums, a track
  for each piece of the kit. An ensemble of WIZ-70 keeps the same order by
  job: the guide tracks, the instruments that hold the harmony, those that
  carry tunes, the bass instruments, then the timpani.
- WIZ-40.2 A scene is one section as it occurs, named by its kind and its
  count (`verse 1`, `chorus 2`), its Section set to the kind. Returns are
  scenes of their own, since returns differ. An electronic block that repeats
  exactly is one scene with Repeat. A stage of an intro, and a stage of a solo
  of 8 bars or more, is a scene of its own.
- WIZ-40.3 The schedule is the Arrange grid: a player who sits out has no clip
  in the scene. A Musician's Plays is left on.
- WIZ-40.4 `CHORDS` holds a pattern for each different run of chords, a step a
  chord, the ending's approach chord written in it, at the step the shortest
  chord needs (a bar, half a bar, or an eighth where a push is written).
  Changing a chord there changes it for every player.
- WIZ-40.5 `MELODY` holds, in each scene, a clip that names the same pattern
  as the clip of whoever is in front, never a copy, so that every accompanist
  makes room for the same line and an edit is heard by all. That a Musician
  hears a muted track's clip so is proved first, in step 1.
- WIZ-40.6 An accompanying part is a figure of one to four bars written over
  chord I, a pattern for each state the song uses (`bass verse`, `bass
  chorus`), kept in a pattern group named for the player. One pattern serves
  every section that plays the same thing.
- WIZ-40.7 Each accompanist has one Musician, first in the chains of its
  clips: its Instrument, Chords from `CHORDS`, Tune from `MELODY`, Gives way,
  Accents, Notes and Range from the player's type, and its Sections table's
  Played for how a kind of section treats the part, such as a riff "muted"
  under the verse. The kit shares one drummer Musician.
- WIZ-40.8 A lead-in note, a turnaround and a figure played together are
  written into the bar that holds them, in a pattern as long as the phrase or
  the section; a lead-in is worked out against the chords as written. A
  section's clip lists its groove pattern repeated, then a last-bar pattern.
- WIZ-40.9 A guitar's hand is a Guitarify for each state the song uses, its
  Shape and its bar of strokes the state's (muted eighths, open strums, held
  chords). Chord players that are not guitars take a Chords generator in
  Voicing mode, voice leading on, within the octaves of WIZ-16.12. A sequenced
  line is a held chord and an Arpeggiator.
- WIZ-40.10 Whoever is in front plays the pattern as written, with one
  Phrasing on those clips, its Line the section's line length, and no
  Musician. A second Phrasing serves a chorus that wants another delivery.
- WIZ-40.11 A melody is one pattern for each different thing sung (`tune
  chorus`, `tune verse`, `tune verse 2` only where its notes differ, `tune
  chorus last`), in scale degrees, so that it follows the key. The hook is
  bars of the chorus's pattern, never a pattern beside it; a statement of it
  elsewhere is a pattern of its own with nothing linking the two.
- WIZ-40.12 Size is the scene's Velocity, 80 to 100 percent, with a velocity
  Ramp In for a rising section and a Ramp Out for a fade; a slowing is the
  last scene's tempo Ramp Out; a chorus's small rise of tempo is its scene's
  Tempo; a mode or a key that changes for a section is the scene's Scale; a
  build's thinning and filling is the scene's Density.
- WIZ-40.13 The song takes the subgenre's groove; every track gets a Timing
  generator whose Rush and Drag do nothing until set.
- WIZ-40.14 In the electronic genres no Musician is used: parts follow
  `CHORDS` through a Chords generator where the chords move; a line's slides
  and short notes are a Timing generator's Glide and Shorten; a slow change
  over many bars is a Shapes ramp or the sweep of WIZ-40.18. A Drift is used
  only if it is proved to draw nothing at play time (WIZ-56.9).
- WIZ-40.15 The wizard writes no draw, no condition and no chance on a step;
  those stay a person's to add.
- WIZ-40.16 The song keeps its choices, its chart and its named sources in its
  own `wizard` setting, as numbers and plain names, and nothing else in the
  set refers to them. Structured data throughout: a bar is a list of named
  things.
- WIZ-40.17 Apply adds the song to the open set, sharing what is the same and
  renaming what clashes; a song with no edits is filled in place.
- WIZ-40.18 A sweep of 16 or 32 bars cannot be a row of a one-bar pattern that
  loops. Its home is proved before the first electronic subgenre is filled,
  the candidates tried in this order: a second track for each moving layer,
  playing the same instrument, whose pattern holds only rests with a
  controller row and Slide at a long step size, one pattern a section; the
  section's clip listing a pattern as long as the section; a ramp on the
  scene. The first keeps the looped figure one bar long and open to editing,
  which matters most (WIZ-1.3). A riser is a clip on a track of its own.
- WIZ-40.19 A change of key is written with what exists: the new section's
  scene holds its Scale; the approach chord stands in `CHORDS` in the old
  section's last bar; every accompanist follows `CHORDS` and the scene's Scale
  through its Musician. In a movement the transition's scene is in the new
  key, with the old key's last chords written as altered notes. That a pattern
  in degrees plays so across two scenes is proved by a play in the first step
  that changes key.
- WIZ-40.20 A movement's objects: a track for each instrument or desk, pairs
  of winds sharing a track as two notes unless they divide; accompaniment
  figures written over chord I and following `CHORDS`; contrapuntal voices and
  tunes written out in degrees and following nothing; a theme as a clip's list
  of its phrase patterns, a return reusing them with a new last pattern;
  Phrasing on every track that carries a tune, its Line the phrase length; a
  Shapes swell for a crescendo across a scene; no Density, which would cut
  holes in counterpoint; a Musician only on the accompaniment tracks of a
  tune-led texture; an exposition's repeat as its scenes played twice or
  copied, whichever Arrange offers.
- WIZ-40.21 A held note that swells is an expression controller row of its
  pattern, used once the sounds are proved to answer it.

## WIZ-65 The corpus digest: tables measured once

- WIZ-65.1 The public-domain corpus is measured once, by a development tool in
  `development/python/` that is run by hand, never by the check or a test, and fetches
  nothing. It writes, through a template, readable tables of named constants
  into the data of the style they describe. Nothing of the corpus is
  committed: no score, no list of pieces, no record of one piece. Nothing
  learned is a model; a trained network of any kind is out.
- WIZ-65.2 Each movement is labeled, in a record kept beside the corpus:
  source, period, genre, meter, key signature, tempo class, and form, found in
  this order of trust: repeat signs and double bars; the track of local keys;
  thematic return, from a table of how alike each bar is to every other;
  titles in the file. A label carries its confidence, and "unknown" is a
  label.
- WIZ-65.3 What is measured, each with its method written beside it: the local
  key, bar by bar, smoothed so that one stray bar is no change of key; chords,
  as degrees with inversion and quality, unclear spans left out; cadences by
  kind, from the outer voices; phrase types and lengths; transitions between
  chord functions by place in the phrase, order one, order two for the
  approach to a cadence alone; chords a bar by place in the phrase; pedal
  points; outer-voice skeletons of phrases, with their shares and what follows
  what; sequences, by type, unit and number of legs; key plans by form and
  mode; statistics of motifs and of the changes made to them, inside one piece
  and never across pieces, no figure itself stored; voice-leading habits, from
  true voices alone; textures by section and how long each lasts; forms as
  layouts with each section's share of the length; and fugue technique.
- WIZ-65.4 A rule against memorizing: a melodic table entry is kept only when
  it is of order three or less and occurs in at least five different pieces by
  at least two composers. No table can replay a passage. A test of the tool
  holds both.
- WIZ-65.5 Every table carries where it came from, how many pieces it stands
  on and what share of the material was read with confidence, or says it is a
  recipe. A table on fewer than about 30 pieces is pooled upward or replaced
  by a recipe marked as one. Each period style has tables of its own, since
  pooling periods gives neither.
- WIZ-65.6 Trust follows the material: encoded scores with separate voices
  most; keyboard scores, whose inner voices are estimated, at low weight for
  anything inside the texture; typeset scores as MIDI at low weight; recorded
  performances for loudness and tempo habits alone, and only after their terms
  are checked. Articulation is not measured; it comes from rules of practice.
- WIZ-65.7 An analysis is trusted only after its per-piece report (keys,
  cadences, form) has been checked by eye and ear against twenty scores. The
  report is a private output in `/tmp/claude/llamatron/`.
- WIZ-65.8 The composer never asks a table what note comes next. It asks four
  things: which plan (a layout, a key plan, a phrase type, a skeleton, a
  cadence, a texture, drawn by measured share); how much (budgets of motifs,
  sequences, statements, texture lengths); whether a written line is idiomatic
  (a cost among the costs of WIZ-56.8); and whether the result is in range
  (WIZ-60.28). Rules do the composing; a rule the corpus contradicts is
  corrected.
- WIZ-65.9 The corpus lives in one folder, which the fetch script, the notes
  and the tool all name. Further public-domain scores (keyboard fugues in many
  keys, two-part inventions, trio sonatas, more quartets, and the four-voice
  chorales the tools already use) are each proposed to the user with site,
  size and terms before they are fetched, and fugue is not built on one
  subject's worth of fugues.
- WIZ-65.10 The same tool gives WIZ-63.5 its baselines: how far apart two
  tunes of one dance type lie in the traditional tune collections.
- WIZ-65.11 The tool reads scores through an open-source score-reading
  library, proposed to the user by name, maintainer and license before it is
  added to the tools' environment.

## WIZ-66 Movements: classical as a genre of the one wizard

- WIZ-66.1 Classical is a genre of the same wizard, on the same five tabs: the
  period style is the subgenre and the form is the kind of piece. It is not a
  wizard or a page of its own. Its forms with a tune and an accompaniment use
  the chart as it stands, with a key for each section (WIZ-56.12), the motif
  ledger (WIZ-67) and a planned Tension (WIZ-47.17); its contrapuntal forms
  add one writer, of voices (WIZ-69), inside the same chart. It has no
  drummer, no kick and bass, no groove and no early notes, and its lengths are
  phrases to a cadence.
- WIZ-66.2 What keeps a movement from sameness, in order: few ideas and much
  derived (one or two motifs a theme, five or six a movement); rhythm as the
  memory, a motif known by its rhythm first and holding one odd detail; never
  three times the same, a sequence of three legs at most; key as the long
  pull, the arc first a key plan; cadences rationed, the strongest close kept
  for the ends of large sections; returns varied by recipe; texture changing
  on a schedule of its own, every 4 to 16 bars in a fast movement; and one
  peak, late in the development or in the coda (SONG_STRUCTURE, "Long Pieces
  in Several Parts").
- WIZ-66.3 A movement is written in the order of WIZ-56.4, in its own words:
  (1) the frame: form, period style, mode and key, meter, tempo, ensemble; (2)
  the form plan, each section with its job, bars, key, the cadence it aims at,
  Energy, Tension and texture; (3) the motif ledger; (4) each theme: phrase
  type, skeleton, cadence, then the melody as the motif decorating the
  skeleton, then the bass; (5) the connecting sections, each a list of
  operations on the ledger over a harmonic plan; (6) returns, each with its
  recipe; (7) a slow introduction if the frame has one, and the coda; (8) the
  voices or the accompaniment, as a keyboard sketch of two to four parts; (9)
  the scoring (WIZ-70); (10) loudness, articulation and slowings.
- WIZ-66.4 Binary and rounded binary: two repeated halves, the first 8 to 16
  bars from home to a full close in the dominant (in minor, the relative
  major), the second through a nearby key and home, its closing bars rhyming
  with the first half's; rounded, the second half ends by bringing back the
  opening at home with its ending rewritten to stay.
- WIZ-66.5 Ternary, and minuet and trio: a closed first part at home, a
  contrast (the opposite mode, the subdominant or the relative; a new texture;
  softer), the first part again, varied, and a short coda. A minuet is a
  rounded binary in three, its trio another in thinner scoring and smoother
  rhythm, then the minuet without repeats.
- WIZ-66.6 Rondo: a refrain that always returns at home, between episodes, in
  five parts or seven; the refrain a closed, tuneful period, shortened or
  decorated at later returns, each return prepared by a held dominant and a
  tease on its first notes; the long middle episode a contrast or a
  development.
- WIZ-66.7 Theme and variations: a plain theme of 16 to 24 bars in two halves
  with a clear bass and harmony; each variation keeps its length, bass and
  harmony and changes one or two things, in an order of growing motion, then a
  contrast, then a finish: decoration in eighths; faster decoration; the bass
  moving; a changed texture; the opposite mode; a changed character; a slow,
  richly ornamented one; a fast finish and a coda that recalls the plain
  theme.
- WIZ-66.8 Sonata form: an exposition (a first theme at home; a transition
  that gains energy, leaves and ends on the new key's dominant, then a breath
  of silence; a second theme in the new key, contrasting in character and
  derived, its close put off once or twice; closing figures), played twice; a
  development (a known idea in an unexpected key; a core in which a model is
  stated, moved and broken into halves and quarters; a long held dominant that
  makes the return wanted; no new closed theme and no full close); a
  recapitulation (the first theme with something added; the transition
  rewritten so that it stays; the second theme and closing figures at home);
  and a coda that confirms home and holds the peak or the dying away.
- WIZ-66.9 Passacaglia and the slow three-part movement: a bass of four or
  eight bars in a slow three, repeating without a break, each pass a variation
  above it, in groups that build, with a thin or major middle group and the
  fullest last; and a slow first part, a contrast and a varied return with a
  coda.
- WIZ-66.10 About nine minutes is natural for sonata form, a seven-part rondo,
  a theme with eight variations, a passacaglia and a slow three-part movement.
  As starting layouts: sonata form in 4/4 at 126, 284 bars (an exposition of
  70 played twice, a development of 55, a recapitulation of 75, a coda of 14);
  a rondo in 6/8 of 432 bars; a theme of 16 bars with both halves repeated and
  eight variations of 32; a passacaglia of 21 passes of an 8-bar bass and a
  coda. The repeat of an exposition makes the length without stretching any
  section, and is how a listener learns the themes before they are developed.
- WIZ-66.11 A minuet, an invention, a chorale prelude or one fugue is offered
  at its own length, two to four minutes, and never stretched. For a longer
  piece they are paired or grouped as Parts (WIZ-14): a free prelude and a
  fugue; a suite of dances in one key. Length offers each form's natural range
  first: more material, never longer repeats.
- WIZ-66.12 The key plan drives the arc. A major movement is a journey of
  three stations: home, stable; the dominant, bright, an open question until
  the return; the flat side or the minor keys in the middle, dark and
  unstable; and home again, with a lean to the subdominant near the end that
  balances the dominant and makes the last close final. A modulation is
  written, never switched: a chord that belongs to both keys, then the new
  key's dominant, then a close in the new key. In a development keys change by
  sequence, each leg's last chord the dominant of the next.
- WIZ-66.13 The honest target is a good student's exercise in the style:
  pleasant, shaped, sometimes charming. The page and the documents never say
  more. The development is the hardest part and gets the most listening; theme
  and variations is the safest long form and sonata form the riskiest.
- WIZ-66.14 A theme replayed in the opposite mode (a second theme returning in
  a minor home key) is checked on its own, and takes a pattern of its own
  where a leap lands badly on an altered note.
- WIZ-66.15 The page, in the family's words. Genre: the period style as
  Subgenre (contrapuntal baroque; baroque concerto and dance; classical era;
  early romantic); the form as the kind, "any" first; Mood; Key, the keys that
  suit the ensemble first; Tempo, as a class with its beats a minute; Meter;
  Length, the form's short, usual and long layouts with the time each makes;
  the ensemble (keyboard; string quartet; baroque strings with harpsichord;
  classical-era orchestra; organ; on synthesizers). Form: the chart of
  sections in the form's own words, each row with its key where it is not
  home. The middle tab: the instruments, in or out, each with its sound; no
  types of player. Composition: a panel for the main motif and each theme, a
  fugue's subject being its main idea. Apply as designed.
- WIZ-66.16 The period styles are presets, one at a time, each begun with a
  review of its tables and ended with its listening set; the classical era on
  a keyboard is first, then the string quartet, since the corpus is richest
  there and those sounds flatter the writing.

## WIZ-67 The motif ledger, and development by named operations

- WIZ-67.1 The main motif is made rhythm first: a rhythm cell of half a bar to
  two bars with exactly one odd detail and its longest note at or near its
  end; a contour family (rising through the chord and stepping back; a turn
  around one note; a leap and its recovery; repeated notes then a fall; a fall
  through the scale; a rise by step to a peak); then pitches, the strong notes
  from the home chord, three to seven notes within an octave, at most one leap
  larger than a fifth. It is then tested for use: it must survive being moved
  along the scale, split into a head and a tail that are each known alone,
  and, in a contrapuntal form, mirrored. A motif that fails is drawn again.
  This is the hook in classical (WIZ-37).
- WIZ-67.2 A second theme's motif is derived from the first (its rhythm with
  the contour mirrored; its contour in notes twice as long; its tail made a
  head) and contrasts in character: where the first is chordal, loud and
  detached, the second is stepwise, soft and smooth.
- WIZ-67.3 The ledger is a list in the chart: each motif with its notes as
  scale steps and lengths and how it was derived. Every thematic bar records
  which entry it states and by what change, which is what lets the checks
  count recurrence and Another Take remake one thing alone.
- WIZ-67.4 The operations, each a function from a ledger entry to notes:
  restate; move along the scale; move exactly, to another key; mirror;
  lengthen or shorten; head or tail alone; new pitches on the same rhythm; a
  new rhythm on the same contour; decorate; reduce to its strong notes;
  imitate, one voice after another at a fixed delay; overlap, an imitation
  before the first statement ends; change mode.
- WIZ-67.5 A development is written as a plan before any note: rows of bars,
  material, operation, key and texture. No operation comes twice running on
  the same material; the units shorten as it goes; the far key comes about two
  thirds through; the texture changes every eight bars at least; the measured
  shares set how often each operation is drawn.
- WIZ-67.6 The ledger serves songs too: an instrumental's theme and its
  developing sections (WIZ-28.40), a solo's pool (WIZ-28.35) and a jam's
  (WIZ-54.1) are entries and operations of the same kind, under one
  vocabulary.

## WIZ-68 Phrases: a skeleton and a cadence, then the motif

- WIZ-68.1 A theme is a phrase of a type: a sentence (an idea of two bars, the
  idea again, then four bars that break it into smaller pieces, quicken the
  harmony and close); a period (four bars to a half close, the same four begun
  again and turned to a full close); a hybrid; and longer or shorter forms
  with bars added (an echo, a close put off) or cut (an overlap). A movement
  of nothing but four-bar phrases fails.
- WIZ-68.2 A phrase is written in eight steps: the type and the rate of chords
  (a chord a bar, quickening before the close); a skeleton for each half, one
  bass note and one melody note for each chord, ending in the cadence the form
  plan asks for; the motif written into bars 1 and 2 so that its strong-beat
  notes are the skeleton's; bars 3 and 4 the motif again, fitted to their own
  skeleton notes; bars 5 and 6 the motif's head or tail alone, twice as often;
  bars 7 and 8 a plain cadence figure; the notes between filled with chord
  notes and passing and neighbor notes in the motif's values; the bass as the
  skeleton's, decorated only where the melody is still. Then the checks, a
  bounded redraw, and the best kept.
- WIZ-68.3 Every note so written has a destination and the harmony is built
  in, and two themes from different skeletons differ in kind. The skeleton
  list keeps its long tail, so that an opening is never one of five.
- WIZ-68.4 Cadences are of seven kinds (the strongest full close; a weaker
  full close; a half close; a deceptive one; an evaded one; a plagal one; the
  minor's half close) and their strength is rationed across the movement by
  the form plan.

## WIZ-69 Counterpoint: a checker, a writer of voices, and the imitative forms

- WIZ-69.1 `music_theory` gains a checker and a writer of counterpoint for two
  to four voices, both knowing nothing of the wizard. Rules that are nearly
  never broken are refusals; preferences a style turns up or down are costs.
- WIZ-69.2 The refusals: no two voices move from a fifth to a fifth, an octave
  to an octave or a unison to a unison in the same direction; the outer voices
  do not leap the same way onto a fifth or an octave unless the top moves by
  step; a note off the chord is one of the named kinds (passing, neighbor,
  suspension, a leaning note that resolves by step, an early arrival before a
  close); the leading tone in an outer voice rises to the home note at a close
  and a chord's seventh falls by step, neither doubled; no voice leaps an
  augmented interval or a seventh; voices stay in range and do not cross.
- WIZ-69.3 The costs: contrary and oblique motion between the outer voices
  preferred; more than three or four parallel thirds or sixths; a leap larger
  than a fourth not followed by a step back; upper voices more than an octave
  apart; rhythms that do not complement, since when one voice runs another
  holds; a voice without a peak of its own or a rest before its entry; a chord
  incomplete on a strong beat.
- WIZ-69.4 Voices are written one at a time against what exists: the
  skeleton's bass and top; a voice that carries a motif entry where the plan
  says; then the rest. For one voice the span is cut into slots at its
  smallest note value, each slot lists its candidate pitches, and the best
  path is found exactly, the refusals removing moves and the costs ranking the
  rest. Where no path exists the chord's inversion or the voice before is
  drawn again, a bounded number of times, and the best path is kept: it never
  fails to make a piece.
- WIZ-69.5 A subject's companion line works both above and below it, written
  under a stricter list. A subject fit for overlap is found by drawing many at
  a time, laying each against itself at each delay through the checker, and
  keeping one that passes at one delay at least, has a companion that passes
  and has a head and a tail that differ. The answer is the subject a fifth
  higher, adjusted so that the pair stays in the home key.
- WIZ-69.6 Fugue: an exposition, each voice entering in turn with the subject
  or its answer; then entries and episodes in turn, the episodes sequences
  made from a piece of the subject or its companion, each moving to the key of
  the next entry; late, entries that overlap, a held dominant in the bass, a
  last entry at home in an outer voice, and a close.
- WIZ-69.7 Invention: two voices; a motif of one or two bars imitated at once
  at the octave; a sequence to the dominant or the relative; the motif there
  with the voices exchanged; sequences through two nearby keys; a return and a
  close; 20 to 40 bars.
- WIZ-69.8 Chorale prelude: a slow tune in long notes in one voice, a line at
  a time with rests between, the other voices weaving shorter notes from one
  figure and imitating each line's opening before it. The wizard writes the
  tune itself, four to six lines of seven to nine notes, mostly by step; no
  hymn tune is taken from anywhere.
- WIZ-69.9 The checker is run first on the corpus's four-voice chorales and
  quartets; what it reports there is its own error and the rare liberties, and
  that rate is its allowance.

## WIZ-70 Scoring: from a keyboard sketch to an ensemble

- WIZ-70.1 The composer ends with a keyboard sketch: a melody, a bass, and one
  or two middle parts, with each section's texture named. The scoring pass
  turns the sketch into instrument parts and changes none of its notes, as
  Energy never rewrites a tune. It reads four things for each section: the
  texture, the Energy, the Tension and which return it is. The piece makes
  sense on a keyboard and on strings alone before anything is added.
- WIZ-70.2 Each instrument has a whole range and a best range, and the wizard
  writes inside the best unless a peak asks for more. As sounding pitch: flute
  D5 to A6; oboe D4 to D6; clarinet E3 to C6; bassoon B flat 1 to G4; horn C3
  to C5; trumpet G3 to G5; timpani F2 to F3, two drums on the home note and
  the dominant; violin G3 to B6; viola C3 to C5; cello C2 to G4; double bass
  E1 to G3.
- WIZ-70.3 Each section has a role. Strings are the body: first violins the
  tune, seconds the tune an octave or a third below or a figure, violas the
  middle, cellos the bass or a tenor tune, basses the cellos' line an octave
  lower and silent in soft passages. Woodwinds are color and a second choir:
  long notes while the strings move, a doubling of the tune, a tune alone for
  second themes and quiet middles, answers phrase by phrase. Horns hold the
  middle and bind. Trumpets and timpani mark loud arrivals and cadences and
  are silent for whole sections. In a baroque group the harpsichord with the
  bass line plays throughout.
- WIZ-70.4 Doubling is on purpose, from a short list of recipes, each with a
  sound and a use: first violins alone for a first statement; violins in
  octaves for a loud return; a flute an octave above the violins for a return
  made fresher; an oboe at the violins' pitch for emphasis; clarinet and
  bassoon an octave apart for a second theme; flute and oboe in thirds or
  sixths for a quiet middle; violas and cellos together for a slow theme;
  everything in octaves with no harmony for an opening or a development's end;
  one wind alone over soft strings for the plainest contrast.
- WIZ-70.5 A full chord is spaced wide at the bottom and close at the top, an
  octave or a fifth at the very bottom, no third below C3, the root doubled
  most and the leading tone never, pairs of winds interlocked, every chord
  complete within the strings alone.
- WIZ-70.6 Color follows the form. In sonata form: the first theme on strings;
  the transition for everyone; the second theme soft, a wind over light
  strings without basses; the development in fragments passed between
  sections, a section added at each leg of the core's sequence; a return with
  one or two things added; the second theme's return on another wind; the coda
  in the widest register. A trio for winds alone; each variation a scoring of
  its own; each voice of a fugue one section's color, brass for the last
  entries alone.
- WIZ-70.7 Size for an ensemble is a ladder of ten rungs: one line alone; two
  lines; upper strings, soft; strings with cellos and no basses; full strings;
  strings and one wind color; strings, winds and horns; the same with octave
  doublings; all, with trumpets and timpani; all, in the widest register at
  the top of loudness. Busy is the smallest note value of the accompaniment
  and how many parts move. A lift spends at most two things at a boundary, and
  each instrument has its own rung to enter at, so that the group never
  changes all at once.
- WIZ-70.8 An ensemble is a preset: keyboard alone, two tracks; a string
  quartet, four; a baroque group; a classical-era orchestra of about fifteen
  tracks; an organ; and "on synthesizers", each part given a built-in engine
  by its job (a plucked sound for the harpsichord's role, a slow sustained
  sound for held strings, a reed-like sound for winds).
- WIZ-70.9 An orchestra needs sampled instruments. Where FluidSynth is
  installed an ensemble's tracks take their General MIDI sounds by default;
  without it the ensemble is the one on synthesizers.
- WIZ-70.10 Scoring is written for the sounds at hand: fast lines go to winds,
  harpsichord or plucked strings, since sampled strings start slowly and blur;
  held notes take the swell of WIZ-40.21.

## WIZ-1 The wizard in Rust: the order of building

- WIZ-1.9 Step 1, a plain song. One chord-led, sung rock subgenre, its file in
  the shape of WIZ-63.9 and filled through the eight steps of WIZ-63.8. The
  chart; the frame; one form (intro, verse, chorus, verse, chorus, chorus,
  ending); chords from the family with each section's ending and approach
  chord; the main idea from its pool, score and pick, with its kept takes; the
  chorus as its frame; the verse from its own writer, held to the fourteen
  counts; the shape of loudness and breath of every line; the key chosen for
  the peak; drums, bass, one chord player and the tune, each with a verse
  state and a chorus state; kick and bass locked; the tune's right of way;
  markers, section fills and the crash; loudness with headroom; an intro that
  states the hook; a held last chord with the hook on the home note. The guide
  tracks, the Musicians and Phrasing. The floor check and the population
  tests. The Genre and Apply tabs, and Composition's Chorus and Verse panels
  with Listen and Another Take.
- WIZ-1.10 Step 2, the plan. Energy, the arcs and Contrast, planned back from
  the peak; Size and Busy; planned space; every state of every player with
  staggered change points; who is in; the ledger of the main idea's statements
  and what is added at each return; the lifted last chorus, with the rise of
  key and the brighter chorus (kinds A, B and C of WIZ-55.3); the moods and
  what each leans; the Form tab with its chart and each section's Kind, Bars,
  Energy, Key and players.
- WIZ-1.11 Step 3, joins and playing together. The join chooser and Enters
  with; the full list of approach chords; the push, stops, the struck chord,
  stop time and the one silence; the fill hierarchy and each drummer's own
  fills; the intro shapes with their exits and returns, the layered intro in
  stages among them; the endings, and the step down of key (kind E); Starts
  with and Ends with.
- WIZ-1.12 Step 4, the whole song form. The pre-chorus, the bridge with its
  budget and its visit to another key (kind D), the solo in three layers at 8,
  16 and 32 bars with the band's slope under it, The middle and Length; a
  second chord player, the answering player, the harmony voice and the rules
  of shared space; player types; leaning notes, the colors of each mood and
  the chord players' top line; Instrumental, held to WIZ-28.40; the Band tab;
  the remaining melody panels and the main idea's choices.
- WIZ-1.13 Step 5, the other ways a song is led. The riff, each player's role
  toward it and the kinds of a riff-led subgenre; the refrain forms (twelve
  bars, a call and its answer in every line, the turnaround) and thirty-two
  bars with a middle; the second idea; the drum solo.
- WIZ-1.14 Step 6, the band genres as presets, one at a time: the rest of
  rock, sixties pop, soul and funk, blues. Each subgenre goes through the
  eight steps of WIZ-63.8, its numbers corrected by ear before the next.
- WIZ-1.15 Step 7, the electronic genres on WIZ-2's model and the built-in
  synths. The home of a long sweep is proved first (WIZ-40.18). Then house
  with its kinds; techno, with its sparest kind; big beat with the looped
  break; trance last, since it is the most exposed by the sounds at hand. The
  song-form subgenres go onto the song model.
- WIZ-1.16 Step 8, a song file read from the command line, which fixes any
  part of the chart (a form, each section's chords and Energy) and leaves the
  rest to the wizard.
- WIZ-1.28 Every step ends with songs that sound right, its fields on the
  page, its checks of WIZ-60, and a listening set for the user before the next
  step begins.
- WIZ-1.32 Step 9, long playing. The solo in waves, trading, the jam inside a
  song, the jam's move of key (kind G) and the new key by a shared chord (kind
  F), each only in the subgenres reviewed for it.
- WIZ-1.33 Step 10, movements, in twelve parts, each ending in music a person
  hears: (1) the phrase writer on a keyboard of two parts, with a skeleton
  list written by hand and marked a recipe; (2) the digest's first pass (keys,
  chords, cadences, phrase types, skeletons, step and rhythm tables), checked
  against twenty scores, its tables replacing the recipes; (3) written
  modulation, binary and rounded binary; (4) the motif ledger and its
  operations, ternary, minuet and trio, and the string quartet as the first
  scoring; (5) theme and variations, the first nine-minute movement, chosen
  first because its form is fixed and it uses every operation; (6) the
  counterpoint checker, calibrated, the writer for two voices, and invention;
  (7) rondo, with a derived second theme; (8) sonata form, the exposition
  first, then the development plan, the rewritten transition and the coda; (9)
  the orchestra; (10) three and four voices, subjects fit for overlap, fugue,
  then prelude and fugue as two Parts; (11) chorale prelude, passacaglia and
  the slow three-part movement; (12) the period styles as presets, one at a
  time.
- WIZ-1.34 What several families need is built once, with the first that needs
  it, in a shape the others can use: a key for each section in step 2; the
  vocabulary of operations on a motif in step 4; Tension as a planned value in
  step 7.

## WIZ-1 The wizard in Rust: what is kept, dropped and left as an idea

- WIZ-1.17 Kept from the retired wizard, as principles: choices apart from the
  song's material; shares and what a value needs; a kind of song drawn whole;
  chord families; the drums split into tracks; the `CHORDS` track; a Musician
  a player; Phrasing on the tune; tunes and riffs as patterns; the hook as
  bars of its chorus; the hook's floor as every other line's ceiling; a line
  before a hook ending open; four loudness levels; swing by a factory groove;
  percussion entering with Energy; fills never the same twice; Listen on small
  parts; Apply as one undo step; the seed kept and never shown; every choice
  changing the song.
- WIZ-1.18 Kept as data to be reviewed, never as code and never as a
  subgenre's vocabulary: each style template's drum bars, bass and guitar
  figures, forms and sounds, each read as one entry of a new list (WIZ-63.10).
  Worth the most: the forms lists; the forms of the twelve bars; the one
  subgenre that already holds four kinds of song, as the pattern for every
  subgenre; the idea of harmonic families; each subgenre's swings, lengths and
  tails.
- WIZ-1.19 Dropped: the several melody engines and their gauges, since a
  simple second writer is what made genres sound alike in the wrong way; the
  hook's and the body's gauges, since dials of motion are seasoning and rules
  across lines are the craft; the lists of tune rhythm rows and the one hook
  shape a genre, since a listener learns five rows in an afternoon.
- WIZ-1.20 Dropped: a player as a complexity from 1 to 4 that only decorates
  one fixed part, the Busy gauge, the seven gauges and the cap by a section's
  intensity. Scaling one figure gives the same player several times; states of
  different vocabulary and a type replace them.
- WIZ-1.21 Dropped: the arranger that writes section by section from traits,
  with the song plan as an option on top; the plan is now the spine and
  nothing is written without it.
- WIZ-1.22 Dropped: the pass that lowers loudness after a song is made;
  WIZ-47.8 and WIZ-47.13 plan it.
- WIZ-1.23 Dropped: the book of riffs with who knows and who plays each, Riff
  Assign, Section Players and riffs chosen by a Musician; a riff is the song's
  and players have roles toward it.
- WIZ-1.24 Dropped: the input and its composer and decomposer; the hook's
  window slid and resized; Words; the six mood gauges; the modifiers; a
  section taking another genre's band; the template editor; the evolving and
  serial writers and the Experimental genre, which are ways of composing a
  whole piece and return, if wanted, as a mode of their own.
- WIZ-1.25 Dropped: tuning the presets by a search against the checks, since
  it would make songs that pass checks, and the ear sets the numbers; a writer
  that draws, checks and draws again is built (WIZ-56.8), and the population
  tests report and never tune.
- WIZ-1.27 Stay ideas, untouched by this file: WIZ-5's read head; WIZ-11's
  quoting of a chorus edited by hand; WIZ-14, which the paired pieces of
  WIZ-66.11 wait for; WIZ-15; WIZ-19; WIZ-20; the rest of WIZ-46; WIZ-49;
  WIZ-51 to WIZ-53; the rest of WIZ-54 and WIZ-55 (the drum solo's named
  stages, a closing solo that jumps the tempo); a pitch bend lane, without
  which a long blues or rock lead loses most of its voice; WIZ-61; and every
  new genre but the movements of WIZ-66.

## WIZ-60 Musical checks a program runs, and listening

- WIZ-60.1 The checks run on the chart and on the song as the Realizer plays
  it, over every subgenre, kind and form on several seeds, walked from the
  registry. A check that fails names the song, the section and the rule. Each
  check reads the song's form family: a rule written for a song is not asked
  of a layered track or a movement.
- WIZ-60.2 Form: lengths in seconds within WIZ-57.3; the main idea by 30
  seconds where the subgenre asks it; the first chorus by bar 24; the peak
  where the arc says, one, two or none; the last chorus the fullest section of
  a song.
- WIZ-60.3 Harmony: each section is heard in its own key by where its home
  chord falls, how long chords last and what the tune dwells on, a bridge
  aside; an open ending is followed by the chord it wants; no loop mixes the
  flat side and the sharp side; a report sets each family's chord shares
  beside the measured ones.
- WIZ-60.4 Melody: the twelve checks of PHRASING ("Checks a Program Runs on a
  Written Melody"), with the style's bands, its fifth, of a chorus against its
  verse, replaced by WIZ-60.15.
- WIZ-60.5 Hook: its rules of WIZ-28.5; its rhythm shared by no verse line;
  its top note above every note before it; two takes offered together
  differing by the melody distance of WIZ-60.22, 0.25 at least, and "something
  else" drawing another shape family or rhythm family.
- WIZ-60.6 Returns: every chorus's tune the same but the last one's tail; a
  later verse keeping its line endings and peaks; each return adding one or
  two things and no more.
- WIZ-60.7 Joins: every boundary has one; none twice running; a fill lasts
  half a second to two seconds and lands with crash and kick; at a push or a
  stop every player in the section starts a note together.
- WIZ-60.8 Band: nothing but the bass under C3 and no third there; no
  accompanist in the tune's register while it sounds; one busy chord part; the
  budget of note starts; an answer never across the tune's notes; one
  answerer; the share of bass notes that land with a kick, by subgenre.
- WIZ-60.9 Energy: the measured weight of each section (note starts, their
  loudness, how many play) rises and falls in the planned order; ordinary
  strokes within 80 to 100; the loudest stroke in the last chorus.
- WIZ-60.10 Machine tells: notes a bar by player and section, and the share of
  identical bars, reported for every listening song; outside the genres that
  want exact repetition, each player has at least two states in a song and no
  two sections look alike in the piano roll.
- WIZ-60.11 One set of choices, one song: the same choices and sources make
  the same song; making one thing again leaves every other pattern as it was;
  each choice on the page changes the song. Every made song opens, plays and
  exports.
- WIZ-60.12 Listening, after every step, as WAV files in
  `/tmp/claude/llamatron/demos` beside their sets in
  `output/previews/song_wizard_design/`: each part muted in turn, which should
  leave a hole; each part alone, which should sound like something a person
  plays; the hook bare, twice; each join in place; and the same songs beside
  the step before (ARRANGING_ADVICE, Q24, item 16; HOOKS, "Testing a Hook").
- WIZ-60.13 A number in a preset changes only after it is heard; a check's
  threshold changes only with the user's yes.
- WIZ-60.14 The main idea is stated 7 to 12 times at the single Length; every
  statement keeps the head and the rhythm; each differs from the reference in
  at most one listed way.
- WIZ-60.15 A chorus against its verse passes eleven of the fourteen counts
  (WIZ-28.30, WIZ-16.13, WIZ-21.16), the always-counts among them; the report
  gives every count for every listening song.
- WIZ-60.16 The tells that have numbers: no line at one loudness (a spread of
  8 or more inside a line); breaths of two sizes at least in a section; the
  tune's share of rest inside the style's band; at least one player out under
  Energy 8.
- WIZ-60.17 After a change of key, the new key's V and home sound within two
  bars and the tune sings the changed note; no tune note of the first two bars
  is outside the new scale; the hook is the first line after a rise; the
  voicing limits hold in the new key.
- WIZ-60.18 Over forty seeds of one subgenre, no two main ideas share an onset
  row and a contour, and the families drawn stand near the preset's shares.
- WIZ-60.19 A solo: seven sentences in ten trace to a pool motif by one
  operation; eight chord arrivals in ten carry a chord note; the top note
  sounds in one wave only; no run without a rest of a beat passes two bars
  outside a climb; each wave's peak is over the last; the band's weight rises
  stage by stage.
- WIZ-60.20 A layered intro: each stage adds a player; note starts rise stage
  by stage; the last stage is not heavier than chorus 1; the main idea is
  heard by 30 seconds; the first verse differs from the last stage in one of
  density, level, register or material.
- WIZ-60.21 A layered track: every section's bars a multiple of 8; no layer
  entering or leaving inside a section; at most two entries at a boundary that
  is not a drop; a drop heavier by one layer and one step of openness than the
  last full section before its breakdown; the main idea's layer sounding by
  second 30 where the subgenre asks it; the kick absent for 8 bars at least
  somewhere; no bass note on a kick's step where the two take turns; one sound
  moving in half the sections at least; identical bars expected inside a
  block, above 80 percent, and too few of them a failure; a muffled and an
  open state of one figure counted as one idea.
- WIZ-60.22 Four distances between two songs, each 0 to 1. Melody: the main
  idea moved to one key, 0.5 of the share of grid places where one has an
  onset and the other has not, 0.3 of the edit distance between contours, 0.2
  of the same on degrees; then the verse's first line at half weight. Harmony:
  0.2 if the modes differ, 0.5 of the edit distance between loops, verse and
  chorus averaged, 0.3 of the difference in chords a bar. Form: 0.6 of the
  edit distance between the rows of section kinds, 0.4 from how unlike the two
  Energy curves are. Groove: the share of grid places that differ, kick 0.4,
  backbeat 0.2, time-keeping 0.2, bass 0.2, plus 0.15 for another feel and 0.1
  for another tempo band. Two songs are the same in a thing under 0.25, a
  starting value held against the measured spread of human tunes of one type
  (WIZ-63.5).
- WIZ-60.23 The population tests: thirty songs of one subgenre from thirty
  sources, every choice left to the subgenre. They fail when: more than 5
  percent of pairs are the same in three or more of the four; fewer than 90
  percent differ in two; more than 10 percent are the same in melody, or one
  shape or rhythm family holds more than 40 percent; one pair of verse and
  chorus loops is in more than 15 percent, or the effective number of verse
  loops drawn is under 6; one whole form is in more than 35 percent; more than
  30 percent of pairs are the same in groove; one intro shape opens more than
  45 percent; with fills, markers and loudness set aside, a player's bars in
  one song are found note for note in another in more than 10 percent of bars
  for the bass and the chord players, 25 for the drums, or any whole line of a
  tune at all; the largest group of songs alike in three of four holds more
  than 20 percent; a choice changed alone fails to move the thing it is for
  (the kind, who leads or the form family; the mood, three at least of mode,
  tempo band, rate of change, register, density and articulation; the arc, the
  Energy curve); or the thirty fall outside the subgenre's style bands, its
  measured shares where there are any. In the electronic subgenres the kick is
  left out of the groove distance and of the shared bars, and the stab's and
  the bass's rows carry the weight.
- WIZ-60.24 The population tests report and never tune. The report is one
  table a subgenre: for each of the four things, the effective number drawn,
  the share of same pairs, the commonest value and its share; the nearest and
  the farthest pair, named by their sources so that they can be heard; and the
  lists under their floors. A small run of six songs for two or three
  subgenres belongs with the everyday check; the full population runs with the
  push's tests, its time measured before it is placed there.
- WIZ-60.25 The floor check counts the entries and the effective number of
  every list of every subgenre and names each list under its floor (WIZ-62.6,
  WIZ-62.7), a lowered floor passing only with its reason in the data.
- WIZ-60.26 Listening sets for variety, at each genre's step: the reel, twelve
  songs of one subgenre, twenty seconds each from the main idea's first
  statement, a line written for each, two lines that read alike being twins;
  the openings reel, the first ten seconds of the same twelve; twins and
  strangers, the three nearest and three farthest pairs by the numbers; the
  twelve main ideas bare, each twice; the rhythm sections alone, then the
  `CHORDS` guides on one plain sound; the mood ladder, one song in each mood
  and then the moods named blind, a mood named right less than about six times
  in ten being reworked; and one song from each subgenre of a genre, shuffled,
  to be told apart.
- WIZ-60.27 Listening sets for the writers: the top-scored hook beside a
  middle-scored one from the same pool, unlabeled, a measure whose worth
  cannot be heard being dropped; a verse and chorus pair; each kind of key
  change at its join; a solo of 16, 32 and 64 bars with each part alone; a
  layered intro beside a four-bar one.
- WIZ-60.28 A movement is set against the corpus's tables, each measure held
  to the middle nine tenths of the corpus's pieces of that form and period:
  shares of cadence kinds and bars between cadences; chords a bar by place in
  the phrase; shares of degrees and chord kinds; shares of small melodic
  moves, note values and notes off the chord; phrase lengths, the odd ones
  among them; the key plan; textures; how often the main motif sounds by
  section and by what change. A measure outside its band is reported with its
  section as a prompt to listen, never a failure, unless a rule of this file
  is plainly broken.
- WIZ-60.29 Voice leading: the checker of WIZ-69 runs on every pair of voices
  of the sketch and again on the scored parts, octave doublings counted as one
  voice, within the allowance of WIZ-69.9.
- WIZ-60.30 Sameness inside a movement: the share of bars that copy an earlier
  bar outside a written repeat or a return, within the corpus's band; no
  figure three times running unchanged and no sequence past three legs; the
  table of how alike each bar is to every other showing the form and nowhere a
  solid block; the largest steps of novelty at the form's boundaries; the
  planned and the measured Energy agreeing in order.
- WIZ-60.31 Sameness between movements, over twenty seeds of one set of
  choices: no two main motifs nearer than the floor of WIZ-60.22; the form
  layouts differing in bars and in one choice at least.
- WIZ-60.32 Listening sets for a movement: the main motif bare, twice; each
  theme alone, with its bass, then in full; the sketch on a keyboard beside
  the scored version, which should add and never confuse; each voice of a
  contrapuntal piece alone, each a tune, and each muted in turn; each join in
  place; the development alone, which should sound like it is going somewhere;
  the piece once and then five bare motifs, one of them its own, to be picked
  out; the piece stopped at the end of the held dominant, the theme wanted and
  known when it comes; five seeds in a row; and the same pieces beside the
  step before.
- WIZ-60.33 An instrumental: its theme sounds within 30 seconds and in at
  least four sections; while it sounds no other part has more note starts in
  its register; a figure of the accompaniment is in front for no more than the
  intro, the re-intros and the joins; the harmony of the middle differs from
  the theme's; and over twenty seeds the themes are held to WIZ-60.18.
