# Classical Movements in the Song Wizard: A Research Report

A proposal for how llamatron could digest a body of public-domain classical
scores and compose instrumental movements of about nine minutes that sound
passable, are not samey, and have clear arcs and memorable motifs.

Nothing in the repository was changed. This file is the only thing written.

## How Each Statement Here Is Known

- **Read**: `.claude/planning/WIZARD_DESIGNS.md` (whole),
  `.claude/features/SONG_WIZARD.md`, `.claude/features/GENRES.md`, the ideas
  file's later sections, the music theory notes (`MUSICIANSHIP_MAP.md`,
  `SONG_STRUCTURE.md` "Long Pieces in Several Parts" and "Tension Is Not
  Energy", `genres/SOUNDTRACK.md`, the README, and the headings of the rest),
  the documents of the Chords, Arpeggiator, Phrasing, Shapes, Musician and
  Hocket generators, Draws, Clips, Scenes, Scales, and
  `user_scripts/fetch_corpus.sh` with `development/python/src/llamatron_tools/fetch_corpus.py`,
  `docs/CREDITS.md` and `docs/USER_SCRIPTS.md`.
- **Counted**: the files of the corpus folder on this computer.
- **Not run**: no part of llamatron was run. Every statement of what a
  generator does is from its document, not from a play. Every number below is
  a starting value to be tuned by ear, as WIZ-1.5 says.
- **From my own knowledge of theory and orchestration**: everything else,
  marked "(practice)" or "(judgment)" where it matters.

Composers long dead are named here only to describe the corpus. Nothing with
a name should be copied into `.claude/notes/music_theory/`, whose rules allow
no composer; a note made from this report says "the contrapuntal baroque
style", "the classical-era sonata style", and so on.

Suggested idea IDs start at WIZ-62, the next after the highest the ideas file
holds (WIZ-61). They are suggestions; the user decides whether each becomes an
idea. Names a person would see are plain descriptions here, for the user to
name.

## The Short Version

1. The corpus is better than "MIDI": most of it is encoded scores in the
   kern format, with separate voices, bar lines, repeat signs, spelled
   pitches and key signatures. That makes form, counterpoint and harmony
   measurable. It is small for some forms (20 fugues on one subject), and more
   public-domain scores should be proposed before fugue is built.
2. The digest produces small readable tables, not a model: shares of cadence
   types, harmonic transitions by place in the phrase, outer-voice skeletons
   of phrases, modulation plans by form, motif-transformation shares, and
   texture shares. Tables are low order on purpose, so that no tune of the
   corpus can be rebuilt from them.
3. The composer stays rule based. Its central method is old and teachable: a
   phrase is first a skeleton of bass and melody over a cadence plan, then the
   skeleton is decorated with the movement's own motif. Development is a
   written plan of named operations on a small ledger of motifs.
4. Classical fits the wizard's chart, Energy and page for the forms with a
   tune and an accompaniment, if the chart gains three things: a key for each
   section, a ledger of motifs with their derivations, and a planned Tension.
   The contrapuntal forms need one new writer, a writer of voices, inside the
   same chart. It is not a second, simpler composer.
5. Nine minutes is natural for sonata form, a rondo, a theme with variations,
   a passacaglia and a slow three-part movement. It is not natural for a
   minuet, an invention or a single fugue; those are offered at their own
   lengths or as paired pieces.
6. The build order starts with an eight-bar phrase a person can hear, and
   reaches a nine-minute theme with variations before it reaches sonata form
   or fugue.

## 1. Digesting the Corpus

### 1.1 What Is There

`user_scripts/fetch_corpus.sh` fetches eight score collections and two
others into `output/corpus/`. On this computer the same collections sit in
`output/library/`, the folder `GENRES.md` names, with some that the script
does not fetch. Counted there:

| Folder | Files | Format | Use for classical |
| --- | --- | --- | --- |
| `bach-art-of-fugue` | 20 | kern | fugue technique: entries, stretto, inversion, augmentation; one subject family, D minor |
| `bach-chorales` (not in the script) | 370 | kern | four-voice harmony, cadences, voice leading, the baseline for every voice-leading check |
| `vivaldi-op6` | 18 | kern | baroque concerto movements: ritornello form, sequences, string textures |
| `haydn-piano-sonatas` | 25 | kern | classical-era forms, phrase structure, keyboard textures |
| `mozart-piano-sonatas` | 69 | kern | the same; the richest source for sonata form, rondo, variations, slow movements |
| `beethoven-piano-sonatas` | 103 | kern | the same, with longer developments and codas |
| `beethoven-string-quartets` | 71 | kern | four independent voices: scoring, textures, dialog between instruments |
| `chopin-mazurkas` | 52 | kern | early romantic harmony, ternary dance forms |
| `mutopia` (not in the script) | 136 | MIDI | mixed composers, typeset scores turned to MIDI; low weight |
| a folder of recorded piano performances (not in the script) | 1,276 | MIDI | tempo and loudness habits only, at low weight; its terms need checking before any use |
| `essen` (not in the script) | 8,473 | kern | single-line folk tunes; phrase and contour baselines, not classical |

The script's documents and the folder disagree (`output/corpus` against
`output/library`, and three folders the script does not fetch). That is worth
settling before a digest tool is written, since a tool must know one place.

### 1.2 The Limits, Stated Plainly

- **Kern scores are the trustworthy part.** They carry voices on separate
  spines, bar lines, repeat signs, meter, key signatures, spelled pitches (a
  G sharp is not an A flat), ties, and often slurs, dynamics and tempo words.
  They are editions typed by people, so they hold errors: a wrong accidental,
  a missing tie, a voice that jumps staves in keyboard music.
- **Keyboard scores do not label voices.** A piano sonata has two staves, not
  four voices. The melody is usually the top line and the bass the bottom,
  but inner parts appear and vanish. Voice separation must be estimated
  (nearest-pitch streaming), and the estimate is wrong often enough that
  inner-voice statistics from keyboard music get low weight. Quartets, the
  chorales and the fugues have true voices.
- **MIDI from typeset scores** keeps pitch and rhythm but loses spelling,
  slurs, repeats (often played out, sometimes not), voice labels inside a
  staff, and all words. Key and bar lines are present only if the file's
  maker kept them.
- **MIDI from performances** has no bar lines at all: time is in seconds,
  rubato bends every beat, the pedal smears note lengths, and wrong notes are
  in it. It can say how loud and how fast people play a kind of movement. It
  cannot say anything reliable about meter, phrase or harmony without a
  score aligned to it.
- **No articulation.** Staccato, accents, bowing, pizzicato and tremolo are
  absent from MIDI and patchy in kern. The digest measures nothing about
  articulation; articulation in the composer comes from rules of practice.
- **Small counts.** A table split by form, period and meter soon stands on
  ten pieces. Each table records its count, and a table under about 30
  pieces is pooled upward (all classical-era sonata allegros, not "Haydn in
  3/4") or replaced by a recipe marked as a recipe, as `GENRES.md` requires.
- **The fugue sample is one subject.** The twenty fugues share a subject, a
  key and a composer. They teach technique shares (how far apart entries
  are, how often the subject is inverted). They teach nothing about what
  makes subjects differ. More fugues are needed (proposal 11).
- **Analysis is uncertain.** Key, chord and phrase finding give answers with
  confidence, never truths (`MUSICIANSHIP_MAP.md`, "Reading a Song, in
  Order"). Every stored share is taken from confident answers only, and its
  record says what share of the material was confident.

### 1.3 Labeling Each Piece

One record a movement, kept beside the corpus and never committed:

- **From the file and its folder**: source, composer identity, period
  (baroque, classical era, early romantic, by composer and date), genre
  (keyboard sonata, quartet, concerto, chorale, fugue, dance), movement
  number, meter, key signature, tempo word where present.
- **Tempo class**: from the tempo word (slow, moderate, fast, very fast);
  where absent, from the movement's number and the density of notes.
- **Form**, in this order of trust:
  1. Repeat signs and double bars. A movement of two repeated halves is a
     binary form; where the opening returns in the home key inside the second
     half it is rounded binary or, at length, sonata form.
  2. The key-area track (below): a first half ending in the dominant or the
     relative major; a return of the home key about two thirds through.
  3. Thematic return, from a self-similarity table: each bar is a fingerprint
     (its rhythm as onsets on a sixteenth grid, and its melody as steps along
     the scale); two bars are alike when the fingerprints nearly match under
     transposition. Returns show as diagonal stripes. A refrain returning
     three times or more in the home key is a rondo; equal blocks that each
     keep the bass and harmony of the first are variations; a bass of four
     or eight bars repeating throughout is a ground (passacaglia).
  4. Titles in the file (Menuetto, Trio, Rondo, Fuga, Tema), which the
     encodings often carry.
  The label carries its confidence, and "unknown" is a label.

### 1.4 What Is Extracted, and How

Each item says the algorithm, since "extract cadences" alone means nothing.

**Local key.** Slide a window of four bars; weigh each pitch class by its
sounding time and compare with the 24 major and minor key profiles by
correlation; smooth the path with a penalty for changing key, by dynamic
programming, so that one stray bar does not count as a modulation. The result
is a track of keys with the bar each begins. Relative major and minor are
often a coin toss; the bass at cadences breaks the tie.

**Chords.** Cut each bar at every point any voice moves (thin vertical
slices). Merge slices into spans at the likely harmonic rhythm (the bar, the
half bar or the beat, whichever makes the bass change most regularly). Name
each span by matching its weighted pitch classes against chord templates,
the bass counted double, notes shorter than the span's smallest beat counted
as decoration. Write the name as a degree in the local key, with inversion
(from the bass) and quality. A span that matches nothing well is "unclear"
and is left out of the tables.

**Cadences.** At each candidate (a chord of the dominant followed by tonic or
by another arrival, near a rest, a long note or a bar that ends a group of
four), classify by the outer voices:

| Kind | Bass | Top voice | Meaning |
| --- | --- | --- | --- |
| full close, strongest | 5 to 1 | 2 to 1 or 7 to 1 | ends a theme |
| full close, weaker | 5 to 1 or inverted | ends on 3 or 5 | ends a phrase, keeps moving |
| half close | arrives on 5 | any | a question |
| deceptive | 5 to 6 | 7 to 1 | the close dodged |
| evaded | 5 to an inversion of 1 | leaps away | the close put off, common before the real one |
| plagal | 4 to 1 | holds 1 | after the close, a coda |
| half close of the minor | flat 6 to 5 | 4 to 5 | baroque slow movements |

Stored: the share of each kind by form section and period, bars between
cadences, and what the two chords before a cadence are.

**Phrase structure.** Phrases end at cadences; where no cadence is found,
at rests and long notes in the top voice that fall on group boundaries.
Each theme-sized span is typed by its inner repetition:

- a **sentence**: an idea of two bars, the idea again (same or moved), then
  four bars that break the idea into smaller pieces, quicken the harmony and
  close;
- a **period**: four bars ending in a half close, the same four begun again
  and ending in a full close;
- a **hybrid** of the two; and **longer or shorter** forms with the bars
  added (an echo, a put-off close) or cut (an overlap, where the last bar of
  one phrase is the first of the next).

Stored: shares of each type by section and period; shares of phrase lengths
(4, 8, 6, 10, 5, 7 bars) and of how the odd ones come about.

**Harmonic progressions and their rhythm.** A transition table of chord to
chord is the usual first thought and is too weak alone: it has no memory of
where the phrase is. Stored instead:

- transitions between chord functions conditional on the place in the phrase
  (opening, middle, before the cadence, cadence): order one, with order two
  kept only for the cadence approach;
- chords a bar by place in the phrase, which shows the quickening before a
  close;
- the share of time on each degree, of inversions, of sevenths, of chords
  borrowed from the other mode, of dominants of other degrees, by period;
- pedal points: where the bass holds 1 or 5 under changing chords, and for
  how long (openings, the end of a development, codas).

**Outer-voice skeletons.** The most useful table of all. For each phrase,
reduce the bass and the top voice to one note for each chord span (the note
on the span's strong beat), as degrees. Phrase openings and middles then fall
into a small number of recurring shapes, which the teaching of the period
itself named and taught: the bass rising or falling by step through the
octave with a fixed chord on each degree; an opening that answers 1-7 in the
melody with 7-1 or 2-1; a fall of 6-5-4-3 in the melody over 4-3-2-1 in the
bass as a reply; a pair of bars repeated a step higher, or a step lower from
minor to major; the bass falling by fifths under a chain of suspensions; the
falling line from 1 to 5 in the minor. Stored: each skeleton as a short list
of (bass degree, top degree, chord) with its share by phrase place and
period, and what follows what. A skeleton is theory, not a tune: thousands of
pieces share each one.

**Sequences.** A sequence is a unit repeated at a steady interval. Found from
the skeleton track: the same pattern of bass motion and chord kind two or
more times in a row, moved by the same step. Stored: shares of sequence types
(falling fifths, rising by step, falling by thirds, rising fifths), unit
length in bars, number of legs (two and a half is the commonest count: the
third leg breaks off), and where in a form they sit (transitions,
developments, fugue episodes).

**Modulation plans.** From the key track, each movement becomes a list of
(key as a distance from home, share of the movement's length, section).
Stored by form and mode: for a major-key sonata exposition, the share that
go to the dominant; for minor, to the relative major or the minor dominant;
which keys a development visits, in what order, how long each lasts, how far
from home the farthest is, and how long the dominant is held before the
return.

**Motifs and their transformations.** Inside one piece (never across
pieces), find recurring figures of three to eight notes in the top voice and
in every true voice: describe each note by its step from the note before
along the scale and its length relative to the note before; collect every
figure that recurs under one of these changes: same pitch; moved along the
scale; moved exactly; mirrored (rises become falls); doubled or halved in
length; reversed; head only; tail only; same rhythm with new pitches; same
contour with new rhythm. Stored are only the statistics: how many distinct
motifs a movement has; how often the main one sounds, by section; the share
of each change by section and period; how far apart statements are; how
entries of one motif overlap between voices. No figure itself is stored.

**Voice-leading habits.** From true voices only (chorales, quartets, fugues):
shares of contrary, oblique, similar and parallel motion between the outer
voices; how often perfect fifths and octaves move in parallel (near zero, and
the measured rate is the allowance for the checker's own mistakes); spacing
between neighbors; how leaps are followed; which chord note is doubled; and
each note off the chord classified by how it is approached and left (passing,
neighbor, suspension, leaning note, early arrival, escape), by beat strength.

**Textures.** Each bar is classed from how its voices behave: one line alone;
a tune over broken chords; a tune over repeated chords; a tune over a held
harmony; all voices in one rhythm; two or more independent lines; imitation
(one line's figure answered in another within two bars); unison or octaves.
Stored: shares by section of a form and period, how long a texture lasts
before changing (in fast classical-era movements, often four to eight bars),
and which textures follow which.

**Forms as templates.** For each form: the shares of each layout, each
section's share of the whole length, where the key changes, where the
strongest cadences fall, and the texture and loudness that go with each
section. Section 2 gives the plans; the digest corrects their numbers.

**Fugue technique**, from the fugue files and any more that are added: the
subject's length in beats, its range, its first and last degree; whether the
answer is exact or adjusted; the order of entries by voice; bars between
entries; whether a fixed companion line returns with the subject; episode
lengths and their sequence types; keys of middle entries; overlaps of the
subject with itself, at what distances; where the long held bass notes fall.

### 1.5 Which Models Suit, and Which Do Not

| Model | Suits? | Why |
| --- | --- | --- |
| Shares and histograms by section, period and meter | yes | readable, small, each with its count |
| Transition tables of order one or two over chord functions, conditional on place in phrase | yes | the place in the phrase carries what high order would otherwise have to memorize |
| Short sequences of steps and of note lengths (order two or three) pooled over many pieces | yes, as a cost only | says which small moves are idiomatic; never used to write a line alone, since a walk through such a table wanders and never arrives |
| The skeleton library with shares and followers | yes | the main carrier of style |
| Motif-change shares | yes | sets the budgets of the development plan |
| Form templates with length shares | yes | |
| Hidden-state models, used inside the analysis tool to smooth keys and chords | in the tool only | an instrument of development; nothing of it ships |
| Sequences of high order, or any table that can replay a passage | no | it would hold melodies of the corpus, which the user's rules forbid, and it copies rather than composes |
| A trained network of any kind | no | `GENRES.md`: nothing ships that a person cannot read |

**A rule against memorizing** (proposal, judgment): a melodic table entry is
kept only when it is of order three or less and occurs in at least five
different pieces by at least two composers. Anything rarer is dropped. A test
of the tool checks that no stored entry is longer than that.

### 1.6 Computed Once, Stored as Data

- The digest is a development tool in `development/python/`, using the score-reading
  library the retired corpus tools already used (music21, open source), held
  to the program's standards (`STYLE.md`). It is run by hand, never by the
  check or a test, and it fetches nothing.
- It writes, through a template, one data file a period style in the wizard's
  genre folder ("a folder a genre and a file a subgenre", WIZ-1.8): tables of
  named constants. I estimate 30 to 60 kilobytes a period style.
- Every table carries where it came from: "measured from 61 movements of 3
  collections, 72 percent of spans confident", or "a recipe". Licenses travel
  with it (`GENRES.md`, "Licenses Travel With Knowledge").
- Nothing of the corpus is committed: no score, no list of pieces, no
  per-piece record.
- A second, private output is the per-piece report (keys, cadences, form
  guess) in `/tmp/claude/llamatron/`, for checking the analysis by eye and
  ear against a score. An analysis nobody checked against twenty scores by
  hand is not trusted.

### 1.7 How the Tables Feed Rules Instead of Replacing Them

The composer never asks a table "what note comes next". It asks four kinds
of question:

1. **Which plan?** The form layout, the key plan, the phrase type, the
   skeleton, the cadence, the texture: drawn by measured share from a short
   list, as the wizard already draws a progression from a family (WIZ-16.1).
2. **How much?** Budgets: how many motifs, how many sequences, how often the
   main motif sounds in each section, how long a texture lasts.
3. **Is this idiomatic?** A written candidate line is scored: its small moves
   against the pooled step table, its notes off the chord against the
   measured kinds. This is a cost among the other costs of WIZ-56.8's draw,
   check and redraw.
4. **Is the result in range?** The checks of section 5.

Rules do the composing: counterpoint, the resolution of dissonance, the
derivation of everything from the motif ledger, the arc. A rule the corpus
contradicts is corrected; a number with no measure stays a recipe and says
so.

## 2. A Composer for Movements

### 2.1 What Makes a Movement Not Samey

Before forms, the principles the whole design serves (practice, with my
judgment of their order):

1. **Few ideas, much derived.** One or two motifs for a theme, five or six in
   a whole movement (`SONG_STRUCTURE.md`, "Long Pieces"). Everything else is
   made from them by a named change. Unity comes from derivation, interest
   from the changes.
2. **Rhythm is the memory.** A motif is known first by its rhythm, then its
   contour, then its exact pitches. A motif has one odd detail: a leap, a
   dotted note, a rest on a strong beat, a repeated note (the same finding as
   WIZ-28.5 for hooks).
3. **Never three times the same.** A figure may come twice alike; the third
   time it changes or breaks off. A sequence has at most three legs.
4. **Key is the long-range pull.** Leaving the home key makes a need that
   only the return answers. The arc of a movement is first its key plan.
5. **Cadences are the punctuation, and their strength is rationed.** The
   strongest close is saved for the ends of large sections; in between,
   closes are weak, dodged or put off. A movement that closes fully every
   eight bars sounds like a row of small pieces.
6. **Returns are varied by recipe**, as WIZ-28.16 says of choruses: a
   returning theme keeps its first notes and rhythm and changes its dress
   (scoring, register, ornament, a counter-line, a new continuation).
7. **Texture changes on a schedule of its own**, every four to sixteen bars
   in fast movements.
8. **One peak.** Usually late in the development or in the coda.

### 2.2 The Order of Writing

An extension of WIZ-56.4, each step reading only the steps before:

1. The frame: form, period style, mode and key, meter, tempo, ensemble.
2. The form plan: sections, each with its job, bars, key, the cadence it
   aims at, its Energy and direction, its Tension and its texture.
3. The motif ledger: the main motif, then the others, each either new or
   derived from an earlier one by a named change.
4. Each theme: phrase type, skeleton, cadence, then the melody as the motif
   decorating the skeleton, then the bass.
5. The connecting sections (transitions, episodes, the development), each a
   list of operations on ledger entries over a harmonic plan.
6. Returns, each with its recipe of difference.
7. Opening and ending: a slow introduction if the frame has one; the coda.
8. The voices or the accompaniment, as a keyboard sketch of two to four
   parts.
9. The scoring (section 3).
10. Loudness, articulation, and slowings.

### 2.3 Phrases: Skeleton First, Then the Motif

The algorithm for one eight-bar theme (a sentence, in a fast movement):

1. Draw the phrase type and the harmonic rhythm (one chord a bar, quickening
   to two in bars 5 and 6 and to a beat each in bar 7).
2. Draw a skeleton for bars 1 to 4 from the opening skeletons, and one for
   bars 5 to 8 from the continuing and closing skeletons, so that the last
   pair ends in the cadence the form plan asks for. The skeleton fixes one
   bass note and one melody note for each chord, on its strong beat.
3. Write the motif (2.5) into bars 1 and 2 so that its strong-beat notes are
   the skeleton's. Bars 3 and 4 are the motif again, fitted to their own
   skeleton notes: the same rhythm, the contour kept, the pitches moved.
4. Bars 5 and 6 take the motif's head or tail alone, twice as often (a bar
   each, then half a bar each). This breaking-up is what gives a sentence its
   drive.
5. Bars 7 and 8 are a cadence figure: plain, mostly stepwise, the melody
   falling to the skeleton's last note, with the measured share of a trill or
   a leaning note before the close.
6. Between skeleton notes, fill with notes of the chord and with passing and
   neighbor notes, in the motif's note values, scored by the step table.
7. The bass plays the skeleton's bass, decorated only where the melody is
   still.
8. Check (line peak once, in the second half; no leap unrecovered; no strong
   note off the chord that does not resolve by step); redraw up to a bound;
   keep the best.

A period is the same with bars 1 to 4 ending in a half close and bars 5 to 8
starting as 1 to 4 and turning to a full close.

Why this and not a note-by-note walk: every note has a destination, the
harmony is built in, and two themes from different skeletons differ in kind.

### 2.4 The Forms, as Plans

Keys are written for a major home key, with the minor in parentheses. "V" is
the dominant key, "rel." the relative. Lengths are in bars of the form's
usual meter and are starting values.

**Binary** (a dance). Two repeated halves. First half 8 to 16 bars, home to a
full close in V (minor: in the relative major). Second half 8 to 24 bars: the
opening motif in V, a sequence through a nearby key (ii or vi), a return to
home, and the first half's closing bars transposed home, so that the two
halves rhyme at their ends. One texture throughout.

**Rounded binary.** As binary, but the second half ends by bringing back the
opening of the first half in the home key, with its ending rewritten to stay
home. First half 8, second half 8 of digression on V plus 8 of return.

**Ternary.** A (closed, home), B (a contrast: the opposite mode, the
subdominant or the relative; a new texture; often softer), A again, varied or
exact, then a short coda. Each part may itself be a rounded binary.

**Minuet and trio.** Minuet: rounded binary with repeats, 3/4, 8 + 16 bars
(or 12 + 24). Trio: another rounded binary, 8 + 16, in the same key, the
opposite mode or the subdominant, thinner scoring (the name remembers three
players), smoother rhythm. Then the minuet again without repeats. A faster,
rougher kind in one beat to the bar, with accents off the beat, is the later
form of the same plan.

**Rondo.** A refrain that always returns in the home key, between episodes.
Five-part: A B A C A, coda. Seven-part: A B A C A B A, where B is in V the
first time and home the second, and C is a long contrast (the opposite mode
or the subdominant) or a development. The refrain is a closed, tuneful
period, shortened or decorated at its later returns; each return is prepared
by a held dominant and often a tease on the refrain's first notes.

**Theme and variations.** The theme is a small binary or rounded binary of
16 to 24 bars, plain, with a clear bass and harmony. Each variation keeps the
theme's length, bass and harmony and changes one or two things, in a
traditional order of growing motion, then a contrast, then a finish:

| Order | Variation | What changes |
| --- | --- | --- |
| 1 | decoration | the tune in eighths, turning around its notes |
| 2 | faster decoration | the tune in triplets or sixteenths |
| 3 | the bass moves | running notes in the bass, the tune plain above |
| 4 | changed texture | the tune in an inner part, or in dialog between two parts |
| 5 | the opposite mode | slower harmony, sighing figures, soft |
| 6 | changed character | a march, a dance in another meter, or off-beat accents |
| 7 | slow | the tune richly ornamented, an adagio |
| 8 | fast finish | a quick meter, the tune reduced to its skeleton, then a coda that recalls the plain theme |

**Sonata form.** Three large parts and a coda.

- Exposition: a first theme at home (a sentence or period, ending in a
  close); a transition that gains energy, leaves the home key and ends on
  the new key's dominant, followed by a breath of silence; a second theme in
  V (minor: relative major), contrasting in character but derived (2.5),
  longer and looser, its close put off once or twice; closing figures that
  confirm the new key over its tonic. The exposition is repeated.
- Development: opens with a known idea in an unexpected key; a core in which
  a model of four to eight bars, built from ledger motifs, is stated, moved
  down by fifths or up by steps, then broken into halves and quarters;
  then a long held dominant of the home key, thinning out, that makes the
  return wanted. No new closed theme, no full close in any key.
- Recapitulation: the first theme at home, with something added; the
  transition rewritten so that it does not leave (it leans to the
  subdominant side instead and arrives on the home dominant); the second
  theme and closing figures at home (in minor, at home in minor or major).
- Coda: confirms home; may start like a second development for a few bars
  and holds the movement's peak or its dying away.

**Fugue.** Three or four voices. An exposition: the subject alone in one
voice at home; the answer in a second voice in the dominant while the first
continues with a companion line; a short link; the subject in the third
voice; the answer in the fourth. Then entries and episodes alternate:
episodes are sequences made from a piece of the subject or its companion,
two to four bars, each moving to the key of the next entry; middle entries
come in the relative, the dominant, the subdominant and their relatives.
Late: entries that overlap (stretto), a held dominant in the bass, a last
entry at home in an outer voice, a held tonic, and a close, in minor often
with a major last chord.

**Invention.** Two voices (or three). A motif of one or two bars in the
upper voice, imitated at once in the lower at the octave; a sequence to V
(minor: relative); the motif there with the voices exchanged; sequences
through two nearby keys, often with the motif mirrored; a return home with a
final statement and a close. 20 to 40 bars.

**Chorale prelude.** A slow hymn-like tune in long notes in one voice (the
top, or the tenor), one line at a time with rests between; the other two or
three voices weave shorter notes made from one figure, and before each line
of the tune they imitate that line's opening notes at four times the speed.
Since no hymn tune may be taken from anywhere, the wizard writes its own:
four to six lines of seven to nine notes, mostly by step, each ending in a
close of planned kind.

**Passacaglia.** A bass of four or eight bars in triple time, slow, usually
minor, falling by step from the tonic to the dominant or outlining tonic,
subdominant, dominant. It repeats without a break; each pass is a variation
above it. Variations come in groups that build (quarters, eighths, triplets,
sixteenths), with a middle group that is thin and soft or in the major, the
bass moved once or twice into an upper voice, and a last group that is the
fullest.

### 2.5 Nine Minutes, Laid Out

A bar of 4/4 at 126 beats a minute lasts 1.905 seconds, so nine minutes is
about 284 bars.

**Sonata form, 4/4, 126 BPM, 284 bars, 9:01.**

| Part | Section | Bars | Key (major home) | Cadence aimed at | Energy | Tension |
| --- | --- | --- | --- | --- | --- | --- |
| Exposition (70, played twice) | first theme | 16 | I | full close, or overlap into the next | 6 | low |
| | transition | 14 | I, turning to V of V | half close in V, then silence | 6 rising to 8 | rising |
| | second theme | 24 | V | put off once, then the strongest close so far | 4 rising to 6 | middle |
| | closing figures | 16 | V | repeated closes over a held tonic of V | 7 | falling |
| Development (55) | opening | 12 | V, its minor, or vi | none | 4 | rising |
| | core | 28 | by falling fifths through vi, ii and one far key | none; half closes only | 5 rising to 8 | highest |
| | held dominant | 15 | on V of I | arrives at the return | 8 falling to 5 | high, held |
| Recapitulation (75) | first theme | 16 | I | as before, with an added counter-line | 7 | low |
| | transition | 16 | I, touching IV | half close in I, then silence | 6 rising to 8 | rising |
| | second theme | 24 | I | the strongest close of the movement | 5 rising to 7 | middle |
| | closing figures | 19 | I | closes over a held tonic | 8 | falling |
| Coda (14) | | 14 | I, one lean to IV | plagal coloring, final close | 9 to 10 | low |

70 + 70 + 55 + 75 + 14 = 284. The repeat of the exposition is what makes the
length without stretching any section, and it is how the listener learns the
themes before they are developed. The peak is in the coda; the second
highest point is the end of the core.

**Other forms at their natural lengths:**

| Form | Meter and tempo | Layout in bars | Time |
| --- | --- | --- | --- |
| Seven-part rondo | 6/8, dotted quarter 96 (1.25 s a bar) | A 48, B 64, A 40, C 96, A 40, B 64, A 32, coda 48 = 432 | 9:00 |
| Theme and variations | 2/4, quarter 72 (1.67 s a bar) | theme 16 with both halves repeated (32 played), eight variations of 32, the slow one at about 60 percent tempo, coda 16 | about 9:00 |
| Passacaglia | 3/4, quarter 60 (3 s a bar) | an 8-bar bass 21 times (168), coda 12 = 180 | 9:00 |
| Slow three-part movement | 4/4, quarter 54 (4.44 s a bar) | A 40, B 36, A varied 34, coda 12 = 122 | 9:02 |
| Minuet and trio | 3/4, quarter 132 (1.36 s a bar) | minuet 12 + 24 repeated (72), trio 72, minuet 36 = 180 | 4:05 |
| Fugue, four voices | 4/4, quarter 76 (3.16 s a bar) | exposition 14, alternating entries and episodes 40, stretto and close 14 = 68 | 3:35 |
| Invention | 4/4, quarter 88 | 32 | 1:27 |
| Chorale prelude | 4/4, quarter 60 | 5 lines of 8 bars with 2-bar preludes, coda = 54 | 3:36 |

Honest advice: a minuet, an invention, a chorale prelude or one fugue
stretched to nine minutes will sound padded. For nine minutes the wizard
should offer those as paired or grouped pieces with seams, which the notes
already describe as Parts (`SONG_STRUCTURE.md`, "What Long Pieces Ask"; idea
WIZ-14): a free prelude and a fugue; a slow introduction and a fugue with two
subjects; a suite of four dances in one key. Length should offer each form's
natural range first, as WIZ-57.6 says: more material, never longer repeats.

### 2.6 Motifs: Making Them and Developing Them

**Making the main motif.** Rhythm first, as WIZ-28.2:

1. Draw a rhythm cell of half a bar to two bars from the period's rhythm
   shares, with exactly one odd detail and a longest note at or near its end.
2. Draw a contour family (as WIZ-28.6): rising through the chord then
   stepping back; a turn around one note; a leap and its recovery; repeated
   notes then a fall; a fall through the scale; a rise by step to a peak.
3. Fit pitches: strong notes from the tonic chord (baroque and classical-era
   openings mostly outline the tonic chord or run 1 to 5), three to seven
   notes, within an octave, at most one leap larger than a fifth.
4. Test it for use: it must survive being moved along the scale, split into a
   head and a tail that are each recognizable (each has two notes or more and
   a distinct rhythm), and, where the form is contrapuntal, mirrored. A motif
   that fails is drawn again.

**The second theme's motif** is derived, so that a movement hangs together:
the main motif's rhythm with the contour mirrored; or its contour in notes
twice as long; or its tail made a head. It contrasts in character: where the
first is chordal, loud and detached, the second is stepwise, soft and smooth.

**The ledger.** A list in the chart: each motif with its name (kept inside,
never shown), its notes as scale steps and lengths, and how it was derived.
Every thematic bar of the movement records which entry it states and by what
change. This is what lets the checks count recurrence and what lets Another
Take remake one thing alone (WIZ-56.7).

**The operations**, each a function from a ledger entry to notes:

| Operation | What it does | Where used most |
| --- | --- | --- |
| restate | the same notes | theme, returns |
| move along the scale | the same shape on another degree | sequences, answers |
| move exactly | the same shape in another key | second key area, middle entries |
| mirror | rises become falls, about a chosen note | developments, later fugue entries |
| lengthen, shorten | every note twice or half as long | codas and late fugue entries; variations |
| head, tail | the first or last few notes alone | continuations, developments, episodes |
| new pitches, same rhythm | the most audible link after a restatement | second themes, developments |
| new rhythm, same contour | a disguise | variations |
| decorate | notes added around the motif's notes | returns, variations |
| reduce | only its strong notes | finishes, codas |
| imitate | one voice states it, another follows after a fixed delay | developments, contrapuntal forms |
| overlap | imitation before the first statement ends | climaxes |
| change mode | the same degrees in the opposite mode | developments, minor variations |

**The development plan.** The core of a development is written as a table
before any note:

| Bars | Material | Operation | Key | Texture |
| --- | --- | --- | --- | --- |
| 1-8 | model: head of motif 1 in the bass, tail of motif 2 above | imitate at one bar | vi | two lines over held chords |
| 9-16 | the model | move down a fifth | ii | the same, voices exchanged |
| 17-20 | first half of the model | move down a fifth | V of home | fuller |
| 21-24 | the same half, twice, a bar each | head only | over a rising bass | fullest, loud |
| 25-28 | head of motif 1 alone | lengthen | onto the home dominant | unison, then thinning |

Rules of the plan: no operation twice running on the same material; the
units shorten as it goes; the far key comes about two thirds through; the
texture changes at least every eight bars; the measured shares set how often
each operation is drawn.

### 2.7 Counterpoint for Two to Four Voices

A checker and a writer, both in `music_theory`, both knowing nothing of the
wizard. The retired tree has a measuring file for counterpoint
(`development/py_legacy/internal_tools/analysis_and_generation/measuring/hearing/counterpoint.py`),
which may be read for what it measured.

**Rules as refusals** (the few that are nearly never broken in the styles at
hand):

1. No two voices move from a perfect fifth to a perfect fifth, an octave to
   an octave or a unison to a unison in the same direction.
2. The outer voices do not leap in the same direction onto a fifth or an
   octave unless the top voice moves by step.
3. A note off the chord is one of the named kinds: passing (by step through,
   on a weak part of the beat), neighbor (step away and back), suspension
   (held over from a note of the chord, sounding on the strong beat,
   resolving down by step), a leaning note on the beat that resolves by
   step, or an early arrival before a close. A fourth above the bass counts
   as off the chord.
4. The leading tone in an outer voice rises to the tonic at a close; a
   chord's seventh falls by step; neither is doubled.
5. No voice leaps an augmented interval or a seventh; in minor the sixth and
   seventh degrees are raised going up to the tonic and lowered coming down.
6. Voices stay in their ranges and do not cross; a voice does not pass the
   note its neighbor has just left.

**Rules as costs** (preferences a style turns up or down,
`MUSICIANSHIP_MAP.md`, "Four Kinds of Statement"):

7. Contrary and oblique motion between the outer voices is preferred; long
   runs of parallel thirds or sixths (more than three or four) cost.
8. A leap larger than a fourth is followed by a step back.
9. Upper neighbors stay within an octave of each other; the bass may lie up
   to a twelfth below the tenor.
10. Rhythms complement: when one voice runs, another holds or moves slowly,
    so that the voices together make an even flow of the smallest value, and
    no two voices share a rhythm for more than a bar unless the texture says
    so.
11. Each voice has a line of its own: one peak, a balance of steps and leaps,
    a rest before an entry of the motif.
12. Full chords on strong beats in three and four voices; the root or fifth
    doubled before the third.
13. In two voices, strong beats are thirds, sixths and, at openings and
    closes, octaves and fifths.

**The writer.** Voices are written one at a time against what exists, in this
order: the skeleton's bass and top voice; a voice that carries a motif entry
where the plan says; then the remaining voices. For one voice:

1. Cut the span into slots at the voice's smallest note value.
2. At each slot list the candidate pitches: notes of the chord in range, and
   the notes between them where a passing or neighbor note is allowed.
3. Find the best path by dynamic programming over (slot, pitch, whether the
   note is held or struck): the refusals remove moves; the costs, plus the
   step table's score and the wanted rhythm, rank the rest. Since the rules
   look at one move at a time against voices already written, the search is
   exact and small: about slots times candidates squared.
4. Where no path exists, the span's chord inversion or the voice written
   just before is drawn again, a bounded number of times; at the bound the
   best path with the fewest broken costs is kept, as WIZ-56.8 says: it never
   fails to make a piece.

**Exchangeable lines.** A subject's companion line must work both above and
below it. It is written under a stricter list: against the subject, strong
beats are thirds, sixths and octaves only, since a fifth turned upside down
is a fourth; suspensions are of the kinds that survive the exchange.

**A subject fit for overlap.** Overlapping entries cannot be forced onto a
subject that does not allow them. So subjects are drawn many at a time
(say 200), and each is tested by laying it against itself at each delay of a
half bar, a bar, and so on, at the octave and the fifth, through the checker.
A subject is kept when it passes at one delay at least, has a companion line
that passes, and has a head and a tail that differ. The test is cheap, and it
is done once when the piece is made.

**The answer.** The answer is the subject a fifth higher, with one
adjustment: where the subject's first notes stress the fifth degree, the
answer answers with the tonic, not the second degree, so that the pair
stays in the home key; the rest follows exactly.

### 2.8 The Key Plan Drives the Arc

- Each section of the chart holds a key, as a distance from home on the line
  of fifths plus a mode. The designs keep key changes as an unfinished idea
  (WIZ-55, WIZ-46); classical cannot be built without it.
- **Tension is planned from the key plan**, with the other sources WIZ-47.3
  names: Tension rises with distance from home, with time spent on a dominant
  that has not resolved, with units getting shorter, with a close put off;
  it falls at a full close at home. In the song wizard Tension has no field
  and nobody sets it. In a classical movement the planner must set it, since
  it and Energy part ways: a development's end can be soft and at the highest
  Tension; a closing section is loud and settled.
- The plan of a major-key movement is a journey with three stations: home
  (stable), the dominant (bright, an open question lasting until the
  recapitulation), the flat side or the minor keys in the middle (dark,
  unstable), and home again, with a lean to the subdominant near the end,
  which balances the earlier dominant and makes the last close feel final.
- A modulation is written, never switched: a pivot chord that belongs to
  both keys, then the new key's dominant, then a close in the new key. In a
  development, keys change by sequence instead, each leg's last chord the
  dominant of the next.
- In llamatron's objects, a key area is a scene with its own Scale, and the
  patterns hold scale degrees, so a theme written once plays in whatever key
  its scene has. The second theme of a recapitulation is the exposition's
  pattern in a scene whose Scale is home. A scene boundary falls at each
  pivot; the transition's scene is in the new key, with the old key's last
  chords written as altered notes. (Read in `docs/SCALES.md` and
  `docs/SCENES.md`; to be proved by a play in the first step that modulates.)

## 3. Orchestration

### 3.1 From a Keyboard Sketch

The composer of section 2 ends with a sketch: a melody, a bass, and one or
two middle parts or a harmony, with the texture of each section named. The
scoring pass turns the sketch into instrument parts and changes none of its
notes, in the same way that Energy never rewrites a tune (WIZ-47.7). It
reads four things for each section: the texture, Energy (how big), Tension,
and which return it is.

### 3.2 Ranges

Sounding pitch, middle C as C4. "Best" is where the instrument sounds like
itself and speaks easily; the wizard writes inside "best" unless a peak asks
for more.

| Instrument | Whole range | Best | Notes |
| --- | --- | --- | --- |
| flute | C4 to C7 | D5 to A6 | weak and breathy below G4; bright on top |
| oboe | B flat 3 to G6 | D4 to D6 | cuts through; coarse at the bottom |
| clarinet | D3 to B flat 6 | E3 to C6 | the most even of the winds; soft low register is dark |
| bassoon | B flat 1 to E flat 5 | B flat 1 to G4 | bass of the winds; a singing tenor |
| horn | B1 to F5 | C3 to C5 | the glue of the middle; classical-era parts stay near the notes of the home chord |
| trumpet | E3 to C6 | G3 to G5 | classical-era parts are fanfares on tonic and dominant |
| trombone | E2 to B flat 4 | A2 to F4 | later styles only |
| timpani | D2 to A3 | F2 to F3 | two drums, tonic and dominant, never retuned inside a movement |
| violin | G3 to A7 | G3 to B6 | first violins higher than seconds |
| viola | C3 to E6 | C3 to C5 | the middle |
| cello | C2 to A5 | C2 to G4 | bass and tenor tunes |
| double bass | E1 to C4 | E1 to G3 | sounds an octave below the cello's written line |
| harpsichord (baroque) | F1 to F6 | | plays the bass and fills the chords above it |

### 3.3 The Role of Each Section

- **Strings** are the body. They can play anything, at any loudness, without
  tiring the ear, and the piece must make sense on strings alone. First
  violins: the tune. Second violins: the tune an octave or a third below, or
  a figure of accompaniment. Violas: the middle of the harmony, repeated
  notes or broken chords. Cellos: the bass, or a tune in the tenor. Basses:
  the cellos' line an octave lower; silent in soft passages, which lightens
  them at once.
- **Woodwinds** are color and a second choir. They hold the harmony as long
  notes while the strings move (which blends a busy texture); they double
  the tune for color; they take a tune alone, above all second themes and
  quiet middles; they answer the strings phrase by phrase.
- **Horns** hold long notes in the middle at every loudness, usually the
  tonic or dominant, and bind strings and winds.
- **Trumpets and timpani** mark: loud arrivals, cadences, the rhythm of the
  full ensemble, a roll on the dominant before a return. They are silent for
  whole sections, as WIZ-21.10 says of horns in a band.
- **Continuo** (baroque): the harpsichord with cello and bass plays
  throughout; the full group alternates with a small group of soloists.

### 3.4 Doublings and Spacing

Doubling is on purpose (WIZ-21.9). A short list of recipes, each with what
it sounds like:

| Tune given to | Sound | Used for |
| --- | --- | --- |
| first violins alone | plain, flexible | first statements |
| first and second violins in octaves | broad, strong | loud returns |
| violins with a flute an octave above | bright, shining | a return made fresher |
| violins with an oboe at the same pitch | a harder edge | emphasis |
| clarinet and bassoon an octave apart | warm, hollow | second themes |
| flute and oboe in thirds or sixths | pastoral | trios, quiet middles |
| violas and cellos together | rich tenor | slow themes |
| everything in octaves, no harmony | stark | openings, the end of a development |
| one wind alone over soft strings | intimate | the plainest contrast available |

Spacing a full chord: wide at the bottom, close at the top, as the natural
overtones lie; an octave or a fifth at the very bottom, no third below C3
(the designs' WIZ-16.12 already); the root doubled most, then the fifth,
the third least, the leading tone never; pairs of winds interlocked (flute,
oboe, flute, oboe from the top) so that each color spreads through the
chord; every chord complete within the strings alone.

### 3.5 Color by Section of the Form

For sonata form in a classical-era orchestra; other forms follow the same
thinking.

| Section | Scoring |
| --- | --- |
| first theme | strings; or a loud opening for all, answered softly by strings |
| transition | everyone, loud; tune in violins in octaves; winds and horns hold; trumpets and timpani at the half close; then a breath of silence |
| second theme | soft; a wind solo or wind pair over light strings without basses; the repeat passes the tune to the violins with a wind decoration above |
| closing figures | everyone; short figures traded between strings and winds |
| development | fragments passed between sections, thin; the core builds by adding a section at each leg of the sequence; over the held dominant, horns hold, the timpani rolls, the rest thins to a few voices |
| return of the first theme | as at first, with one or two things added (a flute above, a counter-line in the cellos), as WIZ-47.9 says of returns |
| return of the second theme | another wind than before |
| coda | everyone; the widest register, the loudest playing, the longest last chord |
| trio of a minuet | winds alone, or a solo with plucked strings |
| a variation | a scoring of its own: one for winds, one with plucked strings, one for full ensemble |
| a fugue | each voice one section's color (second violins, firsts, violas, cellos with basses), winds joining voice by voice from the middle; brass only for the last entries and the held bass notes |
| a passacaglia | the bass alone and low first; a section added every few passes; a middle group for winds alone; all at the end |

### 3.6 Texture Builds the Arc

Energy stays the spine (WIZ-47.1), and the subgenre turns it into Size and
Busy (WIZ-47.2). For an orchestra:

- **Size** is how many sections play, how many doublings, how wide the
  register from lowest to highest note, the written loudness, and whether
  basses, brass and timpani are in. A ladder of ten rungs, for example: (1)
  one line alone; (2) two lines; (3) upper strings, soft; (4) strings with
  cellos, no basses; (5) full strings; (6) strings and one wind color; (7)
  strings, winds and horns; (8) the same with octave doublings; (9) all,
  with trumpets and timpani; (10) all, in the widest register, at the top of
  loudness.
- **Busy** is the surface rhythm: the smallest note value in the
  accompaniment (halves, quarters, eighths, triplets, sixteenths) and how
  many parts move. A rise through these values over one harmony is the
  period's own way to build without getting louder.
- A lift spends at most two things at a boundary (WIZ-47.8).
- Each instrument has its own change points (WIZ-21.3): the horns enter at
  one rung, the flute at another, so the group never changes all at once.

### 3.7 How llamatron Carries It

- **Tracks**: one for each instrument or desk. A classical-era orchestra is
  about fifteen tracks (flute, oboe, clarinet, bassoon, horns, trumpets,
  timpani, first violins, second violins, violas, cellos, basses), pairs of
  winds sharing a track as two-note chords unless they divide. Smaller
  ensembles: keyboard alone (two tracks, right and left hand), string
  quartet (four), a baroque group (two violins, viola, bass line,
  harpsichord, one or two winds), an organ.
- **Track order**: the designs order a song's tracks chords, lead, bass,
  drums (WIZ-40.1). An orchestra is read in score order, winds on top and
  strings at the bottom. Which order Arrange shows is the user's choice.
- **Guide tracks** `CHORDS` and `MELODY` stay, muted, as WIZ-40.1 has them.
  Accompaniment figures (broken chords, repeated chords) are written over
  chord I and follow `CHORDS`, as every accompanist in the designs does.
  Contrapuntal voices and tunes are written out in degrees and follow
  nothing.
- **Scenes**: a scene for each section of the plan, with its Scale for the
  key, its Velocity for the written loudness, a velocity ramp for a
  crescendo, and a tempo Ramp Out for a slowing before a return or at the
  end (WIZ-40.12). An exposition's repeat is a run of scenes played twice,
  or the scenes copied; which, depends on what Arrange offers, and is a
  question for the design.
- **Clips and their lists of patterns**: a theme is a list of its phrase
  patterns; a return reuses them and swaps the last for a new close; a
  sequence in one key may be one model pattern on a Chords generator in
  Progression mode, whose document says it moves a figure to each chord in
  turn (read, not run); a pattern group for each theme.
- **Phrasing** on every track that carries a tune, its Line the phrase
  length; "flowing" for smooth themes, "choppy" for detached ones.
- **Shapes**: Swell for crescendos across a scene; Articulate for a section
  played short or held. **Density is not used**: it thins by beat strength
  and would cut holes in counterpoint.
- **Musician**: its "string section" and "horn section" players and its
  giving way to the tune suit the accompaniment tracks of a tune-led
  texture. Voices of a contrapuntal texture get none.
- **Hocket**: could pass a line between winds note by note, a color effect
  for a person to add. The wizard writes handoffs as clips instead, phrase
  by phrase, which is how the style does it.
- **Draws** and chance: none, as WIZ-40.15 and WIZ-56.9 say.
- **Sounds**: an orchestra needs sampled instruments. With FluidSynth
  installed, each track takes its General MIDI sound: Violin, Viola, Cello,
  Contrabass, Tremolo Strings, Pizzicato Strings, Orchestral Harp, Timpani,
  String Ensemble 1, Trumpet, Trombone, Tuba, French Horn, Oboe, English
  Horn, Bassoon, Clarinet, Piccolo, Flute, Harpsichord, Church Organ and
  Acoustic Grand Piano are all in the standard. WIZ-2.6 has General MIDI
  only where a person asks; for an orchestra it would have to be the default
  where FluidSynth is installed, which is a change to ask about. Without it,
  the built-in synths carry the piece as a "classical piece on synthesizers",
  each part given an engine by its job (a plucked sound for the harpsichord's
  role, a slow-attack sustained sound for held strings, a reed-like sound for
  winds), and the user's rules already picture a baroque piece on
  synthesizers with no drums.
- **Held notes that grow**: a velocity is fixed when a note starts, so a
  long note cannot swell. The designs already write a filter's opening as a
  controller row of the pattern (WIZ-40.14); a swell on held strings or
  horns would be an expression controller row in the same way. Whether the
  built-in engines and FluidSynth answer it was not checked.

## 4. Fitting the Wizard's Design

### 4.1 What Fits As It Is

WIZ-1.4 says one composer, one method, a genre a preset. Most of the method
carries over with other words:

| The design | In a classical movement |
| --- | --- |
| the chart every player reads (WIZ-56) | the same; it is nearer a short score than a number chart |
| forms by family (WIZ-57) | the forms of section 2, each a family with layouts by share |
| the main idea, written first (WIZ-28.1) | the main motif; "instrumental theme, stated, left and restated" is already one of the kinds |
| rhythm before pitch (WIZ-28.2) | the same |
| a return differs by recipe (WIZ-28.16) | the same |
| section endings and approach chords (WIZ-16.5) | cadences, with more kinds |
| Energy, Size and Busy (WIZ-47) | the ladder of 3.6 |
| players with states and their own change points (WIZ-21) | instruments with roles by rung |
| the tune has right of way (WIZ-21.5) | the same, and true of each voice's motif entry in turn |
| joins (WIZ-58) | cadence, silence, a held dominant, a slowing; no drum fill |
| draw, check, redraw (WIZ-56.8) | the same, with counterpoint among the checks |
| the five tabs (WIZ-59) | the same tabs, other words |

### 4.2 What the Chart Must Gain

Three things, each useful to songs as well:

1. **A key for each section**, and written modulations (2.8). Finishes
   WIZ-55's key changes and WIZ-46.
2. **The motif ledger** with derivations, and sections whose content is a
   list of operations on it (2.6). The notes already ask for "a chain of
   short fragments" as a kind of section (idea WIZ-15), and WIZ-37 asks for
   the hook in classical.
3. **Tension planned**, with or without a field (2.8; WIZ-47.3 foresaw it).

### 4.3 What Does Not Fit

- **Voices are not players with states.** In a fugue, an invention or a
  chorale prelude every voice is a tune, no voice accompanies, and there is
  no figure written over chord I. The contrapuntal forms need the voice
  writer of 2.7. It is one more writer inside the same chart, not a simpler
  composer of its own: it reads the same form plan, key plan, ledger and
  Energy.
- **No drummer, no kick and bass, no groove, no early notes.** The user's
  rules already say a genre may have no drums and is never given a floor by
  default.
- **Lengths are not in passes of a loop** (WIZ-57.3) but in phrases to a
  cadence.
- **Player types** (the busy one, the anchor) mean little for an orchestra;
  the Band tab's rows become instruments in or out, with a sound.
- **Parts** (several frames in one piece, idea WIZ-14) are needed for the
  paired pieces of 2.5 and for a minuet and trio in different keys.

### 4.4 My Recommendation

Classical is a genre of the same wizard, on the same page, not a wizard of
its own. A separate page would hide how much is shared, would double the
work on Listen, Another Take and Apply, and would break the rule that a new
thing looks like its nearest existing thing (`UX.md`, U2). The cost of
fitting in is that the chart's three additions come first.

### 4.5 The Page, Briefly

The same five tabs. Field names below are plain descriptions for the user
to name.

```
 Genre | Form | Band | Composition | Apply
+----------------------------------------------------------------------------+
|  Genre        Classical           ▾     Tempo        Fast (126 BPM)     ▾  |
|  Subgenre     (the period style)  ▾     Meter        4/4                ▾  |
|  Kind         (the form)          ▾     Length       about 9:00         ▾  |
|  Mood         bright              ▾     Ensemble     (the group)        ▾  |
|  Scale        major (from mood)         Name         movement-1            |
|  Key          D                   ▾                                        |
+----------------------------------------------------------------------------+
  PgUp < Back   PgDn Next >
```

The choices a person makes:

| Choice | Kind | Values, as plain descriptions |
| --- | --- | --- |
| Subgenre: the period style | chosen | contrapuntal baroque; baroque concerto and dance; classical era; early romantic |
| Kind: the form | chosen | "any" first, then the forms the period has: sonata form, rondo, theme and variations, minuet and trio, slow three-part movement, binary dance, invention, fugue, prelude and fugue, chorale prelude, passacaglia |
| Mood | chosen | bright, bittersweet, dark, tense, as WIZ-59.2; picks the mode, and in a minor movement where the second theme goes |
| Key | chosen | with the keys that suit the ensemble first (D, G, A and their relatives for strings; D or C where trumpets and timpani play) |
| Tempo | chosen, then stepped | a tempo class with its beats a minute |
| Meter | chosen | the meters the form has |
| Length | chosen | the form's short, usual and long layouts, each with the time it makes |
| Ensemble | chosen | keyboard; string quartet; baroque strings with harpsichord; classical-era orchestra; organ; "on synthesizers" |

The **Form** tab keeps its chart of sections, a bar for each section's
Energy (WIZ-59.16), in the form's own words (first theme, transition, second
theme, development, return, coda; subject entries and episodes; variation
1, 2, 3), and each row gains its Key. **Band** lists the instruments, in or
out, each with its sound. **Composition** has a panel for each theme and the
main motif, with Listen, Another Take and Edit Notes (WIZ-59.7); for a
fugue, the subject's panel is the main idea's. **Apply** is as designed.
Nothing asks for a cadence type, a skeleton or an interval (WIZ-59.12).

Each tab would be drawn for the user before it is built (WIZ-59.14); the
drawing above is a sketch of one, not a mockup with every field's range.

## 5. Measuring: Passable, and Not Samey

WIZ-1.25 already rules out tuning by a search against checks, rightly: a
piece can match every statistic and be dull. So the measures below report
and bound; the ear decides.

### 5.1 Against the Corpus Tables

For every made movement, and the same measure on the corpus as the band
(the middle 90 percent of the corpus's pieces of that form and period):

1. Shares of cadence kinds, and bars between cadences.
2. Chords a bar, by place in the phrase.
3. Shares of time on each degree and of chord kinds.
4. Shares of small melodic moves (steps, thirds, larger leaps), of note
   values, and of notes off the chord by kind.
5. Shares of phrase lengths, including the odd ones: a movement of nothing
   but four-bar phrases fails.
6. The key plan: share of time at home, in the second key, elsewhere; the
   farthest key; when the home key returns.
7. Texture: shares by section and how long textures last.
8. How often the main motif sounds by section, and the shares of changes
   applied to it.

A measure outside its band is reported with the section it comes from. It
is a prompt to listen, not a failure, except where a rule of the design is
plainly broken.

### 5.2 Voice Leading

The checker of 2.7 runs on every pair of voices of the finished sketch and
again on the scored parts (doublings in octaves are exempt, since they are
one voice): parallel fifths and octaves, hidden ones in the outer voices,
notes off the chord with no resolution, leading tones and sevenths
unresolved or doubled, crossings, ranges, thirds below C3. The same checker
is run first on the chorales and quartets: what it reports there is its own
error rate plus the masters' rare liberties, and that rate is the allowance.
A checker that finds 200 faults in the chorales is wrong, not the chorales.

### 5.3 Sameness Inside One Piece

1. The share of bars that are exact copies of an earlier bar outside a
   written repeat or a return (WIZ-60.10's "share of identical bars"),
   bounded by the corpus band.
2. No figure three times running unchanged; no sequence past three legs.
3. The self-similarity table of 1.3 made for the piece: it should show the
   form (stripes where the returns are), and nowhere a solid block.
4. A curve of novelty by bar (how unlike the last eight bars the next eight
   are): it should have its largest steps at the form's boundaries.
5. The planned and measured Energy agree in order (WIZ-60.9), and there is
   one peak.

### 5.4 Sameness Between Pieces

From one set of choices and twenty seeds:

1. The main motifs differ: for each pair, the distance between rhythms (as
   onset rows) and between contours; no two nearer than a floor, as
   WIZ-60.5 says of takes of a hook.
2. The form layouts differ in bars and in at least one choice (the second
   key in minor, the phrase types, the development's keys).
3. The first eight bars of the twenty, played in a row, should not sound
   like variations of one theme. This is a listening check; the numbers
   above only make it likely.

### 5.5 Sameness Rules Kept

WIZ-60.11 carries over: the same choices and sources make the same piece;
remaking one theme leaves every other pattern alone; every choice on the
page changes the piece; every made piece opens, plays and exports.

### 5.6 Listening Sets

After every step, as WAV files beside their sets (WIZ-60.12):

1. The main motif bare, twice (WIZ-59.7).
2. Each theme alone, then with its bass, then in full.
3. The sketch on a keyboard sound beside the scored version: the scoring
   should add and never confuse.
4. Each voice of a contrapuntal piece alone: each should be a tune.
5. Each voice muted in turn: each should leave a hole.
6. Each join in place: the last four bars of a section and the first four
   of the next.
7. The development alone: it should sound like it is going somewhere.
8. The memory test: hear the piece once, then five bare motifs, one of them
   the piece's; a listener should pick it.
9. The return test: stop the piece at the end of the held dominant; a
   listener should want the theme and know it when it comes.
10. Five seeds of one set of choices in a row.
11. The same pieces beside the step before.

## 6. Build Order

Each step ends in music a person can hear, with its checks and a listening
set, before the next begins (WIZ-1.28). Classical cannot begin before the
song wizard's step 1 exists (the chart, the writers' draw and check, the
guide tracks, the Genre and Apply tabs), since it builds on them. Steps are
numbered here as they would follow.

| Step | Built | Heard |
| --- | --- | --- |
| 1 | The phrase writer of 2.3 with a hand-written skeleton list (a recipe, marked so), cadences, a keyboard of two parts | ten eight-bar themes, sentences and periods, in major and minor |
| 2 | The digest, first pass: keys, chords, cadences, phrase types, skeletons, step and rhythm tables, each checked by hand against twenty scores; the tables replace the recipes | the same ten themes before and after |
| 3 | A key for each section; written modulation; binary and rounded binary | dances of 24 to 48 bars that leave home and come back |
| 4 | The motif ledger and its operations; ternary; minuet and trio; the string quartet as the first scoring, with the ladder of Size | a minuet and trio of about four minutes for quartet |
| 5 | Theme and variations, the eight recipes | the first nine-minute movement; chosen first because its form is fixed and it exercises every operation on a motif |
| 6 | The counterpoint checker, calibrated on the chorales; the voice writer for two voices; invention | inventions of a minute and a half; each voice alone |
| 7 | Rondo; a second theme derived from the first; the refrain's varied returns | a nine-minute rondo |
| 8 | Sonata form: exposition first, heard, then the development plan, the rewritten transition, the coda; Tension planned | a nine-minute sonata movement for keyboard and for quartet |
| 9 | The orchestra: ranges, roles, doublings, color by section, sounds; held notes that swell | steps 5, 7 and 8 scored for orchestra, beside their sketches |
| 10 | Three and four voices; subjects fit for overlap; the answer; exchangeable lines; fugue; then prelude and fugue as two Parts | a three-voice fugue, then four, then a paired piece |
| 11 | Chorale prelude; passacaglia; the slow three-part movement | one of each |
| 12 | The period styles as presets, one at a time, each begun with a review of its tables and ended with its listening set | the same forms in each period |

The digest grows with the steps: motif-change shares before step 4, texture
and form shares before steps 7 and 8, fugue technique before step 10.

## 7. Risks and Cost

### 7.1 Musical Risks

1. **Correct and lifeless.** Rules and shares make music with no faults and
   no reason to be remembered. The defenses are the single odd detail of a
   motif, derived contrast, rationed cadences and one surprise a piece
   (WIZ-56.10). They reduce the risk and do not remove it. The honest target
   is a good student's exercise in the style: pleasant, shaped, sometimes
   charming. It will not be mistaken for a master's work.
2. **The development is the hardest part.** A person hears at once whether a
   development is going somewhere or filling time. A plan of operations
   gives direction, yet the choice of which fragment suits which treatment
   is taste. Expect the most listening and tuning here.
3. **Fugue subjects.** Everything in a fugue depends on the subject, the
   corpus cannot teach what separates a good one, and the draw-and-test of
   2.7 selects subjects that work, not ones that are memorable.
4. **Nine minutes is long.** Attention is held by key and contrast over
   minutes, which rules capture more weakly than they capture a phrase. A
   four-minute movement from this design will sound better than a
   nine-minute one for a long while. Theme and variations is the safest long
   form; sonata form the riskiest.
5. **Samey by skeleton.** A small skeleton list drawn by share makes every
   opening one of five. The long tail must be kept (WIZ-16.1), and the
   motif, the meter and the texture must vary on top.
6. **Period styles blur.** Pooling makes mud (the notes' README). Baroque
   and classical-era habits differ in phrase, texture and harmonic rhythm,
   and a table pooled across them gives neither. Each period needs its own
   tables, which makes the small counts smaller.
7. **Analysis errors become style.** A chord finder that mislabels
   suspensions teaches the composer wrong chords. The hand check of twenty
   scores is not optional.
8. **The sound.** General MIDI strings start slowly and cannot change bow
   or swell; fast string writing blurs, and long notes sit flat. A piece
   that is well written can sound poor, and a person will judge the sound.
   Scoring must be written for the sounds at hand (fast lines to winds,
   harpsichord or plucked strings; held notes with controller swells), and
   the piano and quartet versions will flatter the writing most.
9. **No expression in the data.** Rubato, the lift before a phrase, the
   weight of an accent: none of it is in the corpus in usable form. Slowings
   and loudness come from a few rules of practice and will sound plain.
10. **The mode changes character.** A theme written in degrees and replayed
    in the opposite mode (a second theme returning in a minor home key) can
    turn awkward: a leap lands on an altered note. Each such return needs
    its own check and sometimes its own pattern.
11. **Resemblance.** A short motif on the notes of the tonic chord will
    sometimes resemble a famous one, since famous ones are built the same
    way. WIZ-28.22 answers it: make it again; nothing is compared.
12. **Expectation.** Calling the genre "Classical" invites comparison with
    the greatest music there is. How the page and the documents describe it
    matters, and `GENRES.md` already says capabilities are never overstated.

### 7.2 Cost

Stated apart from the musical risks, and as sizes, since I cannot honestly
give hours.

1. **Three changes to the chart come first** (keys by section, the ledger,
   planned Tension). They touch the song wizard's core while it is being
   built. Doing them late costs more than doing them early.
2. **The digest is a real tool**, of about the size of the retired measuring
   tools: readers, key and chord finding, cadence and phrase finding, form
   labeling, motif finding, the tables' writer, tests, and the hand check.
   It needs a score-reading library in the tools' environment, named to the
   user first.
3. **The counterpoint checker and voice writer** are the largest new piece
   of `music_theory`: small in lines, large in cases and tests. Fugue adds
   the subject search, the answer rule and exchangeable lines on top.
4. **Twelve steps**, each of several commits with its tests, checks, page
   fields and listening set. Steps 8 (sonata form), 9 (the orchestra) and
   10 (fugue) are each about as large as the first four together.
5. **Listening is the long pole.** Every number is tuned by ear, by the
   user, across forms times periods times ensembles. The design should make
   fewer combinations first: one period, one ensemble, until a form sounds
   right.
6. **More scores must be fetched** before fugue and the baroque styles are
   credible, each proposed with its site, size and terms; and the chorales,
   which the tools already use, are not in the fetch script.
7. **Time when a piece is made**: the searches (voices, subjects) run once
   at Apply or Another Take, never while playing, so they cost no headroom
   (`PRINCIPLES.md`, PR8). They must still be bounded so that Another Take
   answers quickly; a subject search of 200 draws with overlap tests should
   be measured before it is promised.
8. **Data size**: 30 to 60 kilobytes of tables a period style, as readable
   constants.
9. **Tracks**: an orchestra of fifteen tracks and a movement of 284 bars in
   a dozen or more scenes is a larger set than any song the wizard makes.
   Arrange, the export and the render were not measured at that size.

## Proposals

Numbered, each with a suggested ID. Each is a suggestion for the user to
accept, change or drop; none is built first.

1. **WIZ-62, a classical genre in the song wizard**: classical is a genre of
   the one wizard and its five tabs, with the period style as subgenre and
   the form as the kind of piece; not a wizard or a page of its own
   (4.4, 4.5).
2. **WIZ-63, a key for each section**: every section of the chart holds a
   key; modulations are written with a pivot and a close; a key area is a
   scene with its Scale (2.8). Takes in WIZ-55's key changes.
3. **WIZ-64, the motif ledger**: the chart keeps each motif and how it was
   derived, and a section may be a list of named operations on motifs
   (2.6). Takes in WIZ-37 and part of WIZ-15.
4. **WIZ-65, phrases from skeletons**: a theme is a phrase type, an
   outer-voice skeleton and a cadence, then the motif decorating it (2.3);
   cadence kinds are rationed across the movement (2.1).
5. **WIZ-66, the classical forms**: the plans of 2.4 as form families, with
   the layouts of 2.5; forms that are short by nature are offered at their
   own length or as paired pieces, never stretched.
6. **WIZ-67, a counterpoint checker and a voice writer** in `music_theory`,
   for two to four voices, with refusals and costs kept apart (2.7).
7. **WIZ-68, fugue and the imitative forms**: subjects drawn and tested for
   overlap, the answer rule, exchangeable companion lines, the plan of
   entries and episodes; invention, chorale prelude and passacaglia (2.4,
   2.7).
8. **WIZ-69, scoring for an ensemble**: the pass of section 3 from a
   keyboard sketch, with ranges, roles, doublings, color by section and the
   ladder of Size; ensembles as presets.
9. **WIZ-70, planned Tension**: the chart's Tension is planned from the key
   plan in classical forms, where it and Energy part ways (2.8). Whether it
   gets a field is asked when it is heard to need one, as WIZ-47.3 says.
10. **WIZ-71, the corpus digest**: a development tool that measures the
    public-domain scores once and writes readable tables with their
    sources, under the rule against memorizing of 1.5; nothing of the
    corpus committed (1.3 to 1.7).
11. **WIZ-72, more public-domain scores**: propose, each with site, size
    and terms, encoded scores of keyboard fugues in many keys, two-part
    inventions, trio sonatas, and classical-era quartets by two more
    composers; add the chorales to the fetch script; and settle the one
    folder the corpus lives in (1.1). Exact sources are to be confirmed
    before they are proposed; I name none from memory.
12. **WIZ-73, classical checks and listening sets**: the measures of
    section 5, the checker calibrated on the corpus, and the listening sets
    of 5.6, as an extension of WIZ-60.
13. **WIZ-74, held notes that swell**: an expression controller row for
    crescendos on held notes, once it is checked that the sounds answer it
    (3.7).
14. **WIZ-75, sounds for an ensemble**: General MIDI by default for
    classical where FluidSynth is installed, and the built-in synths
    otherwise as a piece "on synthesizers"; a change to WIZ-2.6's habit, to
    be asked (3.7).
15. **WIZ-76, track order for an ensemble**: score order on Arrange for an
    orchestra, in place of the song order of WIZ-40.1, the user choosing
    (3.7).

## Questions This Report Leaves for the User

Listed plainly; the main conversation numbers and asks them in its own way.

- Whether classical waits for the song wizard's first steps or its chart
  changes (proposals 2, 3 and 9) are designed in now.
- Which period style and which ensemble come first. I recommend the
  classical era and the keyboard, then the string quartet: the corpus is
  richest there and the sounds flatter the writing.
- Whether nine minutes is a requirement of every form or the natural length
  of the long forms (2.5).
- What the genre, its period styles, its forms and its ensembles are called
  on the page.
- Which further scores may be fetched.
