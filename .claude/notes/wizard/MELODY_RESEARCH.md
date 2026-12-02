# Melody, Hooks, Solos, Emotion, Key Changes and Intros: A Plan for the Song Wizard

A review by the professor of music and songwriter, for the design of llamatron's song wizard. Nothing in the
repository was changed. This file is the whole report.

How this is known: everything said of the design, the notes and the retired wizard was read (the files are listed at
the end); nothing was run or played. Every number is a starting value to be tuned by ear, as `WIZARD_DESIGNS.md` says
of its own. Every name a person would see is a plain description here; the names are the user's to give. Every example
tune is made up for this report and is given in scale degrees.

Proposals carry suggested IDs that continue each idea's numbering in `WIZARD_DESIGNS.md` (the highest used there today:
WIZ-28.22, WIZ-16.12, WIZ-21.15, WIZ-26.13, WIZ-47.11, WIZ-58.11, WIZ-59.19, WIZ-60.13; WIZ-54 and WIZ-55 have no
design items yet).

## 0. The Short Version

1. The agreed design says how one hook is built and says the writer "draws, checks and draws again, keeping the best"
   (WIZ-56.8), but nowhere says what "best" is. That is the gap behind the first demand. Section 1 gives a pool, gates,
   fifteen named measures with weights, and a way of picking that does not make every song's hook the same.
2. The retired wizard's verses resembled its choruses because one writer, one grid, one line length, one ladder of
   notes and one list of rhythms served both, and only height told them apart. The agreed design fixes the cause (a
   verse motif, a ceiling, a withheld rhythm) but its check is weak: three differences of five, at small thresholds.
   Section 2 gives fourteen contrasts with amounts, and how many must hold.
3. The agreed solo (WIZ-28.15) is right for 8 to 16 bars and has nothing for 32, 64 or a jam. Section 3 gives a plan
   in three layers (a story of stages, a line of target notes, sentences made from a small pool of motifs by named
   operations), waves for long lengths, and what each player of the band does at each stage.
4. Section 4 lists twenty things that make written music sound machine-made, each with its cure, and the devices that
   carry feeling, tied to the Mood field the page already has.
5. Section 5 is a full design for key changes (WIZ-55): seven kinds, how the wizard decides, how the tune and the band
   handle each, and what the page offers. The default answer in most subgenres is "none", on purpose.
6. Section 6 designs intros in stages (drums, then bass, then the rest) and plans the song's arc backward from its
   peak.
7. Section 7 states the musical risks, section 8 the cost, apart. Section 9 gathers every place this report disagrees
   with the agreed design.

---

## 1. Choruses With Hooks That Hook

### 1.1 What makes a hook stick, as things a program can measure

From `HOOKS.md` ("What Makes a Hook Good", "Building a Sung Hook"), `PHRASING.md` ("Stress Without Words") and
`ARRANGING_ADVICE.md` (Q13), put in the order a listener's memory works:

- **Rhythmic identity.** A hook is known when clapped. The rhythm is what a listener has after one hearing; the pitches
  arrive on the second. So the rhythm must be unlike the plain rows around it (even eighths, the verse's cell, the
  riff) and yet simple enough to hold: a small cell said twice and then changed.
- **Short notes that drive into one long note.** The long note is where the listener gets to sing along. It must be a
  note of the chord, on a strong beat or an eighth ahead of one, with silence after it.
- **A plain contour.** One direction, or up and back, or down and back. Two turns at most in the figure.
- **One leap and its recovery.** The leap is the effort a listener feels; the step back the other way is the release.
  Two leaps cancel; no leap is a scale.
- **One surprise, and only one.** A common shape with one odd detail (measured, as a tendency, in a published study
  of tunes people cannot shake).
- **Placement on the strongest chord change.** The long note lands as the harmony arrives. A hook over a chord that
  does not move is carried by the tune alone; a hook whose long note meets the arrival of home is carried by the band
  too.
- **The register peak.** The hook holds the song's highest note before the bridge. Nothing before it spends that note.
- **Singable with no words.** Three or four pitches within a sixth, a pace a mouth can keep (two to five notes a
  second), one breath, and stresses that agree: the notes that fall on strong beats are also the longer and the higher
  ones, which is what a stressed syllable sounds like.
- **Repetition with a twist.** Heard two to four times a chorus, the same but for a changed ending, and across the
  song changed just enough (1.6).

### 1.2 The method: a pool, gates, a score, a pick (proposal WIZ-28.23)

WIZ-28.23. The main idea is chosen from many candidates, in four steps, all at the time the song is made and never
while it plays:

1. **The pool.** About 24 rhythms, then about 96 whole candidates (1.3).
2. **The gates.** A candidate that breaks a rule of WIZ-28.5 is thrown out: three to seven notes in the figure; three
   or four pitches; within a sixth; at most one leap past a fourth; something inside it repeats; the long note half a
   bar or more and a note of the chord; no note closer than about 100 ms to the next at the song's tempo; a rhythm
   that shares under 40 percent of its onset places with the verse's cell (the verse is not written yet at step 5 of
   WIZ-56.4, so the gate is applied the other way round: the verse's cell is later drawn to miss the hook's).
3. **The score.** Each survivor gets fifteen measures, each 0 to 1, weighted (1.4).
4. **The pick.** Never the single highest score (1.5).

Why a score at all, when the design says only the ear finds a good hook (WIZ-1.5)? Because the ear in question is the
user's, hearing one hook, and the program's job is to make that one hook the best of a hundred and not the first that
passed the rules. The score does not claim a hook is loved; it ranks candidates inside one song. It is not the tuning
of presets by search that WIZ-1.25 dropped: no preset number moves because of it.

### 1.3 Rhythm first, as a stage of its own (proposal WIZ-28.24)

WIZ-28.24. The pool is built in two stages, the rhythm before any pitch (WIZ-28.2 says rhythm first for a line; this
makes it the order of the search too):

- For each of the subgenre's rhythm families (on the beat with long notes; pushes before 3 and 1; starts before the
  bar line; starts after beat 1; three, three and two; even eighths with one gap), draw four two-bar onset rows from
  the family's vocabulary: 24 rows.
- Gate and score the rows on the five rhythm measures alone. Keep the best eight, from three families at least.
- For each kept row, draw twelve pitch settings across the shape families of WIZ-28.6 (one note and a neighbor; up to
  a peak and down; falling; a leap then steps back; two notes rocking; a cell a step higher; short notes into a long
  one), each with one odd detail of Q13's twelve: 96 candidates.

This is the songwriter's own order: clap until it feels good, then find the notes. It also gives "the same rhythm, new
notes" and "the same notes, a new rhythm" (WIZ-59.8) for nothing: each is one stage drawn again.

### 1.4 The measures (proposal WIZ-28.25)

WIZ-28.25. Fifteen measures, weights summing to 100: rhythm 45, pitch 35, the whole 20. Rhythm outweighs pitch because
the notes say so twice (MELODY, "Rhythm deserves more of the design than pitch"; HOOKS, "the rhythm identifies a hook
at least as much as its pitches"). Most measures are bands, best in the middle, never "more is better": a measure
pushed to its end makes a caricature.

Rhythm, on the 32 sixteenth-steps of the two bars:

| # | Measure | How it is counted | Best | Weight | Why |
| --- | --- | --- | --- | --- | --- |
| 1 | Clapped identity | The share of onset places not shared with each of three plain rows: even eighths or quarters, the verse's cell, the riff's row; the smallest of the three | 0.35 to 0.6 | 12 | Known when clapped, and unlike the verse (HOOKS) |
| 2 | Inner repetition | The share of the figure's onsets covered by a cell of two to four onsets that occurs twice (found by sliding the row against itself by a beat, a beat and a half, two beats) | 0.5 to 0.75 | 10 | "A small cell said twice, then one change"; no repetition is no hook, all repetition is a drill |
| 3 | Short into long | The longest note over the median note, and where the longest falls | 3 times or more; in the figure's last third (or first, in the family that starts long) | 8 | "The long note is the point" |
| 4 | Anchored, with a push | The share of stresses on beats 1 and 3 or an eighth before; the count of early notes | 0.7 or more; early notes inside the style's band of WIZ-28.3 | 8 | Rock syncopation is a plain rhythm with some stresses pulled early |
| 5 | Breath and pace | Notes a second in the figure; the rest after the answer | 2 to 5 a second; a beat of rest or more; the figure under about 4 seconds | 7 | One breath; room after it for the listener |

Pitch:

| # | Measure | How it is counted | Best | Weight | Why |
| --- | --- | --- | --- | --- | --- |
| 6 | Plain contour | Turns of direction in the figure, repeated notes ignored | 0 or 1 scores 1; 2 scores 0.6; more scores 0 | 7 | A common, easy shape |
| 7 | One leap, recovered | Leaps past a fourth; whether the next move is a step the other way (the answer may complete it) | exactly one, recovered: 1; none, in the one-note family: 0.8; one, not recovered: 0.4 | 7 | The leap is the feature; its recovery is the release |
| 8 | The peak, once | How often the figure's highest note sounds; whether it is on a stress; its height over the verse's planned ceiling | once, stressed, 3 semitones or more over the ceiling | 6 | The verse saves it; the hook spends it |
| 9 | The long note meets the harmony | Whether the long note is the third or fifth of its chord (1), the root (0.7), the second or sixth as the odd detail (0.8); times the pull of the chord change it lands on (1.4.1) | high | 7 | Placement on the strongest change |
| 10 | Few pitches | Distinct pitches in the figure; its span | 3 or 4; 4 to 9 semitones | 4 | "The verse may wander; the hook does not" |
| 11 | One surprise | Each note is given an expectedness: a step that carries on, a step back after a leap, and a stable degree (1, 3, 5) are expected; anything else less so. Count the notes under a line of expectedness | exactly one: 1; none: 0.5; two or more: 0 | 4 | "One surprise and only one, since two cancel" |

The whole:

| # | Measure | How it is counted | Best | Weight | Why |
| --- | --- | --- | --- | --- | --- |
| 12 | Stresses agree | Of the notes on strong beats, the share that are also longer than the median and at or above the figure's middle pitch | 0.75 or more | 5 | A stressed syllable is higher, louder and longer (measured); a hook that fights this sounds unsung |
| 13 | Stands alone | Whether the notes on strong beats spell the chord under them with no accompaniment: two different chord notes or more among them | yes | 5 | "If a hook needs its chords to sound good, it is an arrangement idea" |
| 14 | Repeats well | Played twice in a row: the interval from the answer's last note to the figure's first, and the gap between | a fifth or less; half a beat of silence or more | 5 | A hook shows itself on the repeat (Q12); Listen plays it twice |
| 15 | Easily described | Distinct pairs of (interval, length) over the count of notes | 0.4 to 0.7 | 5 | Fits in the head at once; under 0.4 is a drone, over 0.7 is a line with no pattern |

What no measure holds: whether the hook is loved. That stays with Listen and Another Take.

#### 1.4.1 The pull of a chord change, for measure 9 (proposal WIZ-28.26)

WIZ-28.26. The hook's long note is placed on the bar where the chorus's chords make their strongest move, and the
figure's short notes run up to it. The pull of a change, as a starting table: into home from V, 1.0; into home from
IV or from bVII, 0.9; home to IV on a strong bar, 0.7; into vi from V (the deceptive move), 0.6, kept for a changed
return (1.6); any other change, 0.4; no change under the note, 0.2. In a family where chords have little direction
(HARMONY, "Measured: Rock Harmony"), the first four rows are close and the table matters less; in a loop of two
chords the long note takes the bar the home chord returns on.

Two things follow:

- In a chorus that arrives home on its first bar (WIZ-16.3), the hook's short notes are a pickup that lives in the
  last bar of the section before, over its approach chord, and the long note is the chorus's first downbeat. The join
  into that chorus is then the drop-out and pickup pair (ARRANGING_ADVICE, Q6), never a busy fill. In a chorus that
  withholds home, the hook is the last line and its long note is the bar home arrives.
- The chords may be chosen for the hook. WIZ-56.4 writes the harmony at step 4 and the main idea at step 5, each step
  reading only the steps before. I propose one bounded step back: the chorus's progression is drawn two or three ways
  from the family, the pool is run on each, and the pair that scores best is kept. "Everything else is written to make
  it land" (WIZ-28.1) should include the chords under it.

### 1.5 The pick, and why not the highest score (proposal WIZ-28.27)

WIZ-28.27. The pick:

- The top band is every candidate within a tenth of the best score, or the best eight, whichever is more.
- Near twins are merged: two candidates whose onset rows differ in two places or fewer of 32 and whose contours read
  the same keep only the higher.
- One is drawn from the top band by the song's seed, the subgenre's shares of shape and rhythm families weighting the
  draw. This is what keeps forty songs from having one hook: the score finds the good region, the shares and the seed
  choose inside it.
- The three to five best from different families are kept with the song as its takes. Another Take ("something else")
  shows the next kept take at once, and only draws a new pool when the kept ones are used up. A person can go back to
  an earlier take. (The retired wizard's tour lists "keeping hooks and choosing among them" as never built; HOOKS says
  hearing and choosing comes first.) What the page shows for this is proposal WIZ-59.20.

WIZ-59.20. The main idea's panel says which take is shown and how many are kept, such as `take 2 of 4`, and one key
steps back to the take before. The words are the user's.

### 1.6 The chorus around the hook, and the hook across the song (proposals WIZ-28.28, WIZ-28.29)

The frame of WIZ-28.7 stands: hook at the edges, two to four times, the other lines plainer, lower and running. Two
additions.

WIZ-28.28. A ledger of every statement of the main idea is written at step 7 of WIZ-56.4, before any player's part.
The head (the first three or four notes and the whole rhythm) never changes; each statement changes exactly one other
thing, from a fixed list, so that the hook returns changed just enough and never by chance:

| Where | What is heard | The one thing changed |
| --- | --- | --- |
| Intro | The figure alone, no answer, from an instrument | who plays it; a light state under it |
| Chorus 1 | Exact, at both edges | nothing: this is the reference |
| Re-intro | The last three notes, from the answering player | a fragment |
| Verse 2, last line | The hook's first three onsets as a rhythm, on the verse's own notes | rhythm only (the one borrowed feature of WIZ-28.9) |
| Chorus 2 | Exact | dressing: a harmony voice on the hook's lines, an echo of its last two notes in the gap |
| Bridge | Absent; at most its rhythm on the lead-in's notes | rhythm only |
| Solo | Its rhythm opens the solo; its head closes the solo as the cue | who plays it |
| Last chorus, first pass | Exact, the band stripped, or the long note set over vi or IV in place of home, once | texture, or the chord under it |
| Last chorus, second pass | The last statement's long note moved up to the next note of the chord and held longer, after one extra line | the tail |
| Ending | The last three notes two or three times, then home | a fragment |

The chord under the hook changed once (the same notes over vi, or over IV) is the most moving of these and the
cheapest: nothing of the tune moves and the listener hears it anew. It is used once a song and never together with a
key lift in the same pass.

WIZ-28.29. The statements are counted. A single-length song states the figure 7 to 12 times in all; under 6 it has not
been taught, over 14 it is worn (HOOKS: six bare repeats in eight bars wears it out; three, each answered, does not).
The count is a check (WIZ-60.14), not a field.

### 1.7 One correction to WIZ-28.5

WIZ-28.5 says the figure's last note is its longest and "the highest note of the song". WIZ-28.6 then offers a falling
hook and a hook on one note with a neighbor, whose last notes cannot be the highest; HOOKS says "a hook is not one
mould: the long note may come first, the figure may fall, or sit on one note". Proposal WIZ-28.30: the rule is that
the hook's highest note is the song's highest before the bridge, sounded once a statement on a stress, and that the
hook's long note is a note of the chord; in the families that climb the two are one note, in the others they are not.

---

## 2. Verses That Sound Significantly Different From Choruses

### 2.1 Why the retired wizard's verses resembled its choruses

Read in the retired code and its rock template, not run: a verse and a chorus were both four lines of two bars on a
grid of eighths, their rhythms dealt from one list of five, their notes walked on one ladder of five degrees under one
set of seven gauges. A chorus line was marked "higher" and the hook's floor was the verse's ceiling. So the only
contrast was height. `PHRASING.md` records a measurement that height alone tells a chorus weakly, next to its sound
and its line pattern. The band added one step of the same figures, and a later pass turned the chorus down because it
arrived too loud.

The agreed design removes the cause: the verse has its own motif, starts off the beat, stays under the ceiling and
does not use the hook's rhythm (WIZ-28.9), has its own line pattern (WIZ-28.10) and its own looseness (WIZ-28.11), and
each player has states of different vocabulary (WIZ-21.2). What is weak is the proof. Check 5 of PHRASING asks a
chorus to differ from its verse on three of five counts, at 15 percent of onsets a bar, 0.15 of long notes and 3
semitones. A chorus can pass that and still sound like its verse sung a third higher. And the check reads the tune
alone, when half of the difference a listener hears is the band and the chords.

### 2.2 The contrasts to enforce, and by how much (proposal WIZ-28.31)

WIZ-28.31. A verse and its chorus are compared on fourteen counts, in three groups. Each has a least amount. A chorus
must pass the three marked "always", and in all eleven of the fourteen: six of the eight of the tune, two of the
three of the harmony unless the chart marks a shared loop (WIZ-16.8), and all three of the band. Where the loop is shared,
seven of the tune's eight must pass, since the tune and the band carry everything.

The tune:

| # | Contrast | Verse | Chorus | Least difference |
| --- | --- | --- | --- | --- |
| 1 | Register | center low to middle | center higher | the median pitch 4 semitones apart (4 to 7); the verse's top 3 semitones or more under the hook's top |
| 2 | Range | within a sixth | the whole section an octave to a tenth | 3 semitones wider |
| 3 | Rhythm cell (always) | its own | the hook's | under 40 percent of onset places shared |
| 4 | Where lines start (always) | after the beat or on a pickup | on the downbeat or an eighth before | a different class of start in three lines of four |
| 5 | Held notes | at most a tenth of its sounding time in notes of two beats or more | a quarter or more | 15 points of sounding time; the chorus's longest note twice the verse's longest |
| 6 | Pace of the lead line | the verse's long line | the hook's lines | notes a bar differ by 30 percent, in the direction the subgenre names (2.4) |
| 7 | Line pattern | a long line and a tag, or matched pairs; lines of four bars where the tempo allows | hook and answer, a running line, a tag; lines of two bars | a different pattern, and a different line length where the section is 16 bars |
| 8 | Hold on the beat and the chords | 15 to 30 percent of stresses early; 55 to 70 percent of strong notes in the chord | fewer early notes; 85 percent or more in the chord | 10 points of early notes; 15 points of chord notes |

Two more of the tune are rules, not counts: the verse ends open (on 2, 5 or 7, or over a chord that wants to move)
and the chorus ends on a note of the home chord; and the withheld note of 2.3.

The harmony (proposal WIZ-16.13):

| # | Contrast | Least difference |
| --- | --- | --- |
| 9 | How fast the chords change | one of the two changes twice as often as the other: a verse of a chord every two bars under a chorus of a chord a bar, or the reverse where the verse is the busy one |
| 10 | The first chord | the chorus starts on a chord the verse did not start on, where the family has one: a verse from home and a chorus from IV; a verse from vi and a chorus from home |
| 11 | A withheld chord | one chord of the chorus (most often IV on a strong bar, or the V that brings home) does not sound on a strong bar of the verse |

The band (proposal WIZ-21.16):

| # | Contrast | Least difference |
| --- | --- | --- |
| 12 | The time-keeping surface (always) | the drummer's time-keeping hand changes what it strikes, such as closed hat to ride or open hat, as WIZ-26.4 already plans |
| 13 | Sustain of the chord parts | the chord players' mean note length in the chorus is twice the verse's (muted or picked against ringing), or the reverse in a subgenre that chops its choruses |
| 14 | Who plays, and how wide | one or two more players (WIZ-47.8 caps it at two things), and the band's sounding span, lowest note to highest, 5 semitones or more wider |

A verse that fails is written again; the hook is never rewritten to pass, since the verse is written after it and to
serve it. After the bounded redraws the best verse is kept and the failure is named by the check (WIZ-60.15), as
WIZ-56.8 already has it.

### 2.3 How the verse is written so that it passes, and is still worth hearing (proposal WIZ-28.32)

WIZ-28.32. The verse writer, in order:

1. **A count of syllables.** A line pattern as counts, such as 8, 4, 8, 4 for a long line and a tag, or 7, 7, 7, 5 for
   pairs, with stresses on about every other onset.
2. **A rhythm cell** from the subgenre's verse vocabulary, drawn until it shares under 40 percent of its places with
   the hook's row.
3. **A reciting note.** The verse sits on one note of the scale and its neighbors, as speech does: the third or the
   fifth, never the degree of the hook's long note. That degree is the verse's **withheld note**: it may pass, but it
   is never a note of a beat or longer in the verse. When the hook then holds it, the listener hears the note the
   verse kept avoiding (HOOKS, "Hold something back").
4. **Four lines as A, A, B, A' or A, A', B, C.** The third line reaches the verse's own highest note, about two
   thirds through, still 3 semitones under the hook's top. The last line falls and ends open.
5. **The handoff.** The verse's last note is chosen from the chorus's first: a third to a fifth under the chorus's
   first stressed note, so that the chorus enters by a leap up. A verse that ends on the chorus's first note gives
   the lift away.
6. **A tag that is the verse's own small hook** (PHRASING, "How a Tag Works"): one rhythm every time, one to three
   pitches, punchy, unlike the chorus's rhythm. This is what stops an obedient verse from being dull, which is the
   risk of so many rules pressing down on it.

In an example scenario, a made-up song in a major key has a hook that runs 5 5 6, then leaps to the high 3 and holds
it for three beats on the chorus's first bar, over home arriving from V. The verse recites on 3 an octave lower with
1 and 2 around it, starts each line on the "and" of beat 1, moves in eighths, climbs once to 5 in its third line, and
ends its last line on 2 over V. The high 3 is never held in the verse; the hook's rhythm (two eighths, a quarter, a
long note) appears nowhere in it. The chorus's first note is a fourth above the verse's last. Clapped, sung on one
syllable or seen in the piano roll, the two cannot be mistaken.

### 2.4 Which way the pace differs is the subgenre's (proposal WIZ-28.33)

WIZ-28.9 says the verse is "busier". That is the common case and not the rule: PHRASING says "the principle is
contrast, not one direction", and a ballad's chorus has fewer notes while an up-tempo chant chorus may have more.
WIZ-28.33: each subgenre names the direction (a busy verse under a broad chorus, or a spare verse under a driving
chorus), and count 6 of 2.2 is measured in that direction.

### 2.5 Not two songs

Contrast has a ceiling as well as a floor. What stays the same between a verse and its chorus: the key (unless a key
change of section 5 is chosen), the tempo within two percent, the core players, the groove family, the scale's color,
and one thread: the handoff interval of 2.3 and, from verse 2, the hook's rhythm once in the verse's last line. A
verse that passes all fourteen counts and keeps none of these is the start of a medley.

---

## 3. Solos That Stay Interesting Over Long Lengths

### 3.1 What a random walk over a scale sounds like, and its causes

It sounds like this: notes of one length, no rests, no idea heard twice, moves by step with turns anywhere, a peak in
every bar, no note chosen for the chord under it, the same octave from first bar to last, every phrase starting on
beat 1. Each is the lack of a plan at one of three levels: the whole solo (where is it going), the chord (what note
does this bar want), the sentence (what was just said, and what is this a reply to).

WIZ-28.15 gives the shapes by subgenre, two-bar sentences with rests, chord notes on strong beats and an opening that
quotes the hook's rhythm. That is right, and enough for 8 or 16 bars. WIZ-55 leaves "stages inside one long solo",
trading and a jam as ideas. This section designs them.

### 3.2 Layer one: a line of target notes (proposal WIZ-28.34)

WIZ-28.34. Before any sentence, the solo gets a skeleton: one target note for each chord, on the bar the chord
arrives. Each target is a note of its chord: the third first, then the seventh where the subgenre uses sevenths, the
fifth or the root in the plain rock families and at a section's close. Next targets are a step apart where the chords
allow it, so that the skeleton alone is a slow tune. The skeleton's height follows the stage plan of 3.4: it rises as
the solo rises. Every sentence is then written toward its target, arriving by a step, by a half step, or by a note
above and a note below (LEADS, "The Core Theory: Target Notes"). Over a vamp of one or two chords the targets are the
mode's color notes in turn (the raised sixth in a Dorian vamp, the flat seventh in a Mixolydian one), so that a vamp
still has places to go. The mode is the song's: a solo in the wrong mode over a modal loop is "the commonest wrong
note in rock" (HARMONY).

### 3.3 Layer two: sentences from a small pool, by named operations (proposal WIZ-28.35)

WIZ-28.35. A solo holds a pool of two or three motifs, each a rhythm and a contour of three to six notes: the first
from the song (the hook's rhythm on new notes, or the verse's motif), the second the player's own (one of the type's
signature figures of WIZ-21.4), a third only at the low point of a long solo. Every sentence is either a pool motif or
the sentence before it, changed by exactly one operation:

| Operation | What it does | Where it belongs |
| --- | --- | --- |
| Say it again | the same, on the new chord's notes | statement |
| Change the tail | the same head, a new last note or two | statement, conversation |
| Sequence | the same shape a step or a third higher, at most three in a row, the third one broken | development |
| Displace | the same notes, starting an eighth or a beat later | development |
| Turn it over | the contour upside down, as an answer | conversation |
| Fragment | the last two or three notes alone, repeated | climb |
| Shorten the notes | the same shape at twice the pace | climb |
| Widen the leap | the motif's leap grows, a third to a fifth to an octave, on each saying | climb |
| Across the bar | a cell of three notes in eighths repeated over 4/4 for one or two bars, the accents shifting | the last bars of a climb |
| Stretch | the same shape at half the pace, or one note held | the peak, the resolution |
| Lift an octave | the same, an octave up | the start of a new wave, the peak |

Rules that keep it a story: one operation at a time ("change one thing"); never the same operation more than three
times running; a fresh motif only at a stage's first sentence; seven sentences in ten trace back to a pool motif; the
starts of three sentences running are never at the same place in the bar; a run of more than five steps in one
direction happens once, into the peak. A sentence is two bars at first, with a rest of a beat or more; sentences may
shrink to one bar and then to half a bar in a climb, which is how tension rises without more notes (BAND_INTERPLAY,
"The chunks often shrink").

### 3.4 Layer three: the story, by length (proposals WIZ-28.36, WIZ-55.1)

WIZ-28.36. A solo is a row of stages, each with a job and with values the sentences are written inside. The stages:
a **statement** (the motif from the song, low, sparse); a **conversation** (a call, then space the band answers in);
a **development** (the motif worked by sequence, displacement, inversion); a **climb** (higher, denser, shorter
units, shorter rests); a **peak** (the highest note once, or the longest held note, the band landing with it); a
**resolution** or a **handoff** (the hook's head as the cue, the last note a note of the next section's first chord,
on its downbeat).

The values, as starting bands, a rock subgenre at a middle tempo:

| Stage | Height in the player's range | Notes a bar | Rest | Sentence | Loudness |
| --- | --- | --- | --- | --- | --- |
| Statement | the low third | 2 to 4 | 40 to 50 percent | 2 bars | 85 |
| Conversation | low to middle | 3 to 5 | 40 percent, in whole bars | 2 and 2 | 90 |
| Development | the middle | 4 to 7 | 25 to 30 percent | 2 bars | 95 |
| Climb | the upper third | 6 to 10 | 10 to 15 percent | 1 bar, then half | 100 to 110 |
| Peak | the top note, once | 1 to 3, held | little | one held note | the solo's loudest |
| Resolution | falls a fifth or more | 2 to 4 | 30 percent | 2 bars | 95 |

Sixteenth notes in a run only under about 130 BPM, as PHRASING measures for syncopation.

By length, with the shape the subgenre favors (WIZ-28.15) deciding the last stage:

- **8 bars**: statement 2, development 2, climb 3, peak and handoff 1. No room for more; "the tune decorated" serves
  best.
- **16 bars**: statement 4, development 4, climb 6, peak and handoff 2. The climb shape ends on the peak and hands to
  the chorus; the arc shape peaks at bar 11 and resolves for 4.
- **32 bars**, two passes of the form: the first pass is a small arc of its own (statement, conversation, a lesser
  peak near bar 13 that reaches about three quarters of the way up, two bars of ease); the second pass starts in the
  middle with the second motif, climbs for ten or twelve bars to the real peak near bar 29, and hands off.

WIZ-55.1. **A long solo is waves, never one slope.** No climb lasts more than about 24 bars or 45 seconds; a listener
stops hearing a rise that never arrives. At 64 bars and beyond the solo is three or four waves. Each wave is the 16-
or 32-bar story in small; each wave's peak is higher than the last (about 70, 85 and 100 percent of the way up the
range); between waves the band falls two steps of Energy and the soloist starts again low, with a new motif, the old
motif turned over, or long notes after fast ones. One wave of the middle is given away: to the conversation with the
band, to a second player, or to trading. The last wave's peak is the solo's only use of its top note and its longest
held note. A 64-bar solo, as a starting plan: wave one, 16 bars, statement and conversation; wave two, 16 bars,
development to a lesser peak; wave three, 12 bars, the valley, the band light, a second player answering or taking
over; wave four, 20 bars, the long climb, the peak near bar 58, and a resolution that quotes the hook's head to call
the band back.

### 3.5 How the band responds (proposal WIZ-21.17)

"The band reacts to a soloist, dropping down as a solo starts and rising with it" (BAND_INTERPLAY, "Trading"). The
retired wizard, and WIZ-28.15's note source, put the band "at full intensity" under a solo; that is right for 8 bars
and wrong for 32, where it leaves nowhere to go.

WIZ-21.17. A solo of 16 bars or more has a slope of its own for the band, one step a stage, the players changing at
different stages (WIZ-21.3):

| Stage | Drums | Bass | Chord player | The answering player |
| --- | --- | --- | --- | --- |
| Statement | light: closed hat or cross-stick, a plain kick | held roots or the kick's rhythm | light, or out for the first four bars | out |
| Conversation | the same; a small marker ends each call | begins to move | short chords in the soloist's rests only | answers: the soloist's last two or three notes, or its rhythm on chord notes, a beat after the call lands |
| Development | medium: full backbeat | approach notes, a run at the phrase's end | medium, steady | out, or a held line under |
| Climb | strong: ride or open hat; a fill every four bars, then every two | pumping, or a pedal on V in the last four bars | strong: open, ringing; pushes with the kick every two bars, then every bar | doubles the pushes |
| Peak | a crash; stops, or one struck chord left to ring under the held note | lands with the kick | full, struck together | joins the hit |
| Handoff | the song's largest fill but one, or silence under a held note | walks to the next root | rings over | out |

One answerer at a time holds here too (WIZ-21.6), and one fill at a time (WIZ-21.8): where the soloist runs into a
downbeat the drummer marks it and does not fill.

In llamatron's objects a stage of 8 bars or more is a scene of its own, as a return is (WIZ-40.2), so that each stage
has its own clips, its own players in or out and its own Velocity and ramp; shorter stages are bars of one scene's
patterns. What those scenes are called is the user's to say.

WIZ-56.3 says no player is written from another player's notes. The answering player already reads the tune
(WIZ-21.6), and a band under a solo must read the soloist. Proposal WIZ-56.11: inside a solo, a trade or a jam, the
soloist's line is written first and each accompanist reads it one sentence behind, as a listener would: it may echo a
rhythm it has heard, never one still to come.

### 3.6 Trading, and a jam (proposals WIZ-55.2, WIZ-54.1)

WIZ-55.2. Trading fills the form exactly (ARRANGING_ADVICE, Q11): 4, 4, 2, 2 in twelve bars; 4, 4, 2, 2, 1, 1, 1, 1
in sixteen; and so on. Each answer is the phrase before it changed by one operation of 3.3, or starts on the note the
other player ended on; the two players sit an octave apart or in different sounds; the chunks shrink; and the last two
bars are played together, in unison or in thirds. It is offered only in the subgenres that trade.

WIZ-54.1. A jam inside the song is the long solo of WIZ-55.1 on a vamp of one or two chords, with three differences.
The player in front changes from wave to wave. At each low point somebody other than the last leader offers the new
idea (a bass figure, a change of the chord player's way), the others take it up one sentence later (first an
imitation, then an answer, then a lead, as JAM has it), and it joins the pool. And the peak is sustained: four to
eight bars of the whole band on full chords under one long or repeated high note, before the fall and the return. The
return is written: the hook's head, plainly, from the player who will carry the next section, and then the last chorus
(the user's rule, "The hook is vital": a song returns recognizably after anything that departs). A jam outside the
song adds one move of key or mode at a low point, of the kinds in 5.2 (most often to the mode with the same notes and
another home, or up a fourth), and comes back by the home key's V, held. The pool holds five or six motifs at most
over a whole jam (SONG_STRUCTURE, "A listener holds few ideas").

Since the wizard writes notes that play the same every time (WIZ-56.9), this is a written jam, the fixed version of
something first improvised (LEADS, "Improvise, then fix it"). It should be called that in the documents when they are
written.

### 3.7 What a solo cannot yet say

Bends and vibrato carry most of a guitar lead; llamatron sends no pitch bend (read in `docs/IMPORTING.md`, not run).
With notes alone (a grace note into a note, a ghost, a fall, a held note) the notes estimate that perhaps a third of
the loss is recovered, less in the blues. A pitch bend lane is already a kept idea (WIZ-1.27). A long blues or rock
solo is the place it will be missed most; I would not offer 64 bars in those subgenres by default until it exists.

---

## 4. Feeling, and Not Sounding Machine-Made

### 4.1 The order of worth

From `MELODY.md` ("Phrasing A Line") and what I hear in generated music: first the loudness shape of each line; then
how notes end and join; then silence; then harmony that does one unexpected thing; then form-level tempo (a chorus a
touch faster, an ending that slows); and last, small timing offsets. Programs usually work in the reverse order,
which is why random "humanizing" on top of a shapeless line convinces nobody.

### 4.2 Twenty tells, and the cure for each (proposal WIZ-60.16 holds them as checks)

| # | The tell | The cure | Where |
| --- | --- | --- | --- |
| 1 | Every note of a line at one loudness | each line grows to its goal note (the longest note on a strong beat in its second half) and falls after; the rise slower than the fall; about 8 to 12 louder at the goal; the last note the softest; strong beats a little over weak ones underneath | WIZ-28.37 |
| 2 | Notes all ending the same way | joined inside a line; a repeated pitch struck again with a gap; a line's last note shortened and softened | WIZ-28.37 |
| 3 | Breaths all one size, or none | a catch breath inside a pair of lines, a fuller one after the pair, the fullest at the section's end, each sized in time, not in steps | WIZ-28.37, MELODY |
| 4 | A stream of evenly spaced notes | the gap rule of PHRASING: a line is followed by a gap twice its median gap | WIZ-60.4 |
| 5 | Every line one length and pace | line patterns by section | WIZ-28.10 |
| 6 | A new rhythm in every line | one cell a section | WIZ-28.4 |
| 7 | Every line peaks; the top note everywhere | one highest note a section, the song's in the hook | WIZ-28.13 |
| 8 | Lines land on the root | thirds and fifths; the root for final closes | WIZ-28.4, MELODY |
| 9 | Every strong note inside the chord | one leaning note a line in a slow song, one in two lines otherwise (4.4) | WIZ-28.38 |
| 10 | Returns that are copies | the ledger of 1.6 and the recipes of WIZ-28.16 | WIZ-28.28 |
| 11 | Returns that differ by chance | the same: a recipe, never a draw at each return | WIZ-28.16 |
| 12 | Everybody changes on beat 1 of every section | change points of each player's own; pushes; the bass leading into a chord | WIZ-21.3, WIZ-58.5 |
| 13 | Nobody ever stops | the tune rests 20 to 40 percent; a player is out for whole sections; one silence of the whole band; the budget of 4.5 | WIZ-47.12 |
| 14 | The same fill, or a fill at every chance | fills by the weight of the join, never twice running | WIZ-26.6 |
| 15 | Chords that never do anything unexpected | the color budget of 4.3 | WIZ-16.14 |
| 16 | Block chords struck again in one voicing | voice leading, and a slow line in the top notes of the chords | WIZ-40.9, WIZ-16.15 |
| 17 | Timing shaken at random | each player on one side of the beat; offsets that mean something (4.6) | WIZ-26.14 |
| 18 | Loudness shaken at random | accents, ordinary strokes and ghosts placed by the beat and the phrase | WIZ-26.8 |
| 19 | Everything in fours and eights, forever | one bar added or dropped, one surprise, one silence | WIZ-56.10 |
| 20 | No ending: the song stops, or loops out | written endings, resolved before the last note | WIZ-58.10 |

Most of these the agreed design already cures; they are listed so that each has a check and none is lost in the
building. The new ones are 1 to 3 as numbers, 9, 13, 15, 16 and 17.

### 4.3 Harmonic color, by mood (proposals WIZ-16.14, WIZ-16.15)

The page's Mood field has four values. Today a mood picks the mode and a part of the chord family (WIZ-16.2). Feeling
comes as much from one chord that leans against the mode at the right moment. WIZ-16.14: each mood carries a small
budget of color events, placed where the form wants an event, never more than one a section, never a chord the
subgenre's family lacks (no borrowed chord in a bluegrass preset), and never mixing the flat side with the sharp side
in one loop (WIZ-16.1):

| Mood | Mode | Colors it may spend (two at most a song) | Where |
| --- | --- | --- | --- |
| bright | major, or major with the flat seventh | bVII before IV or before home; bVI then bVII into the last chorus; a suspended V resolved | the join into a chorus; the last bar of the bridge |
| bittersweet | major starting from vi, or major | the minor iv after IV; V to vi in place of home (the deceptive close); a bass that walks down under a held chord; a minor verse and its relative major chorus | the hook's second statement; the last chorus's first pass; the ending's tag |
| dark | natural minor, or minor with the raised sixth | bVI and bVII to home; a major V once, at the bridge's end; a major home chord as the very last chord | the bridge; the ending |
| tense | minor, the home chord kept off strong bars | a pedal bass under changing chords; V held and not resolved for a bar longer than expected; the flat second, once | the pre-chorus; the bar before the last chorus |

What each pulls on, in plain words: IV turning minor is a smile fading; V to vi is a door that does not open, so the
listener leans in for the next try; bVI and bVII up to home is a march uphill that arrives; a suspended chord is a
held breath; a bass walking down under a held chord is looking back; home made major at the end of a minor song is
light let in. None of these names is shown (WIZ-59.12).

The tune must agree with a borrowed chord. Where the chord changes a degree the tune holds in that bar (the minor iv
lowers 6; bVII lowers 7; bVI lowers 6 and 3), either the chord is placed in a bar where the tune sings a note both
chords share, or it is not used. A tune's 6 over a minor iv is a wrong note, not a color.

WIZ-16.15. The chord players' top notes make a slow line of their own: across a four-bar group the highest note of
the voicings moves by step or stays, and in a chorus it climbs or holds a note the hook does not use. It is the
cheapest counter-line there is and costs no new player.

WIZ-56.10 allows "one surprise in a song". I would keep that for events of form (the added bar, the silence) and let
the colors above be counted apart, two at most: a deceptive close in the ending and a borrowed chord in the bridge are
both ordinary in one song, and a song with neither is the flat kind this demand is about.

### 4.4 Leaning notes (proposal WIZ-28.38)

"A note that leans on a strong beat and then resolves by step is where much of a tune's feeling comes from" (MELODY).
WIZ-28.38: a line may place one note a step above a chord note on a stress and resolve it down by step inside a beat
(inside two beats in a slow song). The rate is the section's: a ballad's verse one a line, a chorus one in two lines,
never on the hook's long note unless it is the hook's one odd detail (Q13, detail 5). In the roots subgenres the tune
may rest off the chord unresolved (WIZ-28.11, WIZ-28.12); the leaning note is the other families' way.

### 4.5 Restraint and space (proposal WIZ-47.12)

WIZ-47.12. Space is planned, as loudness is. In every section under Energy 8 at least one player of the band is out.
The tune is silent for one bar in eight at least, outside a chorus's hook lines. The first verse is the sparsest full
section (WIZ-57.8). One section of the song is played by one or two players alone. Before the song's largest join the
band is thinner than in the section before it: the rise comes from below (SONG_STRUCTURE, "Taking energy away just
before adding it is one of the most reliable tricks in arranging"). And what the last chorus may add is budgeted from
the start (6.4), so that it is not all spent by chorus 2.

### 4.6 Timing that means something (proposal WIZ-26.14)

The user values tight timing where the genre has it, and the design keeps timing tight by default (WIZ-26.10). I
agree, and add only this: where timing does move, it moves for a reason a player would have, never by a draw on each
note. WIZ-26.14, in order of worth, each off in the electronic and machine-drummer subgenres:

1. The tune's early notes (WIZ-28.3) and its breaths. Already designed.
2. Tempo by section: a chorus one or two percent faster (WIZ-47.11); a slowing over the song's last bar or two; and,
   by the subgenre's share, a slowing of three to six percent over the last bar before the last chorus, the chorus
   back at tempo. A scene holds a Tempo and tempo ramps (read in `docs/SCENES.md`).
3. Each player on one side of the beat for the whole song (the track's Rush and Drag), kick and bass moved together.
4. A line's last note and its goal note a little long (measured: players lengthen a line's end and its peak).

Offsets drawn at random on every note stay out of the wizard's songs. A stronger Humanize (WIZ-25) should be built on
this list, not on a wider random range.

### 4.7 The key, chosen for the peak (proposal WIZ-16.16)

WIZ-16.11 picks a first key that suits the band. The other half of a key's feeling is where it puts the top note: a
hook whose highest note sits at the top of what its carrier does easily sounds reached for; a fourth lower it sounds
spoken. WIZ-16.16: where Key reads as the subgenre's, the wizard writes the tunes in degrees, then chooses, among the
keys that suit the band, the one that puts the hook's top note in the carrier's window (a starting window for a
voice-like lead: C5 to E5; a planned key lift is counted first, see 5.4), with the verse's center a fifth or more
under it. A person's own Key is never moved.

---

## 5. Key Changes (the design of WIZ-55's first part)

Today the design keeps the key: "tempo, key center, the core players and the groove family stay" in a bridge
(WIZ-28.14); a change of key is a kept idea (WIZ-1.27, WIZ-55); a section's place on the line of fifths is a kept idea
(WIZ-46) but for a flatward close and a verse in the relative minor. The user asks for the wizard to ask about key
changes and to do them smartly. This is the proposed design.

### 5.1 When a song should change key

A key change is the strongest single thing an arrangement can spend, and it can be spent once. It earns its place in
four situations, and otherwise the right answer is none:

- **The last chorus has nothing left.** The band is already full, the tune already at its top, and the chorus has been
  heard twice at home. Lifting the key makes the same chorus new.
- **The verse and the chorus should feel like two rooms.** A dark verse and a bright chorus on the same notes (minor
  and its relative major), or on the same home note (minor and major of one name).
- **The bridge should go away.** A bridge that visits another key makes the return home the event (SONG_STRUCTURE,
  "the highest point of contrast... so that the last chorus feels like coming home").
- **A long piece needs a second place.** A long solo, a jam, or a second part (WIZ-14).

A song should not change key when it is a loop (the electronic genres but the synth-pop kinds, a funk vamp), a
twelve-bar form, punk, or short; when its home was never made clear; or when the lift would only cover a chorus that
did not land. A lift does not fix a weak hook; it repeats it higher.

### 5.2 The kinds (proposal WIZ-55.3)

WIZ-55.3. Seven kinds, each a plain description on the page; the names are the user's.

| Kind | What happens | How it is entered | How it comes back | Feels like |
| --- | --- | --- | --- | --- |
| A. The last chorus rises | the last chorus, or its second pass, a half step or a whole step up | the bar before is V of the new key (or its half bar); or a beat of silence and straight in | it does not; the ending is in the new key | a lift; the oldest trick, and still the surest |
| B. A brighter chorus, same notes | verse in the minor, chorus in its relative major (or the reverse) | no chord is needed: the home moves, the notes stay | each verse returns by the chorus's last chord | shade to sun |
| C. A brighter chorus, same home | verse minor, chorus major on the same home note; or a verse in major and a chorus with the flat seventh (WIZ-46) | the last bar of the verse on V, which both share | the same | a change of light, not of place |
| D. The bridge goes away | the bridge in a related key: up a fourth; down a third to the flat sixth; to the relative minor; up a minor third | a cut on a new chord; or home made a dominant leading up a fourth; or a note of the tune held while the chord changes under it | the bridge ends on the home key's V, held one or two bars | a visit; the return is the point |
| E. A step down | one section a whole step lower: a breakdown, a last quiet verse, an ending that sinks | a cut, after a ring-over | by the home key's V, or not at all in an ending | a sigh; and the return home then lifts with no cost of range |
| F. A new key by a shared chord | the pre-chorus turns on a chord both keys have and the chorus arrives a third or a fourth away | the shared chord, then V of the new key, then its home | the chorus's last bar turns back the same way | the adventurous pop writer's sound (HARMONY) |
| G. A jam's move | on a vamp: another home on the same notes, or up a fourth | the bass treats a new note as home; the others follow a sentence later | the home key's V, held, then the hook | opening a window |

Rules common to all:

- **Home first.** No kind enters before the listener knows the home key: A and E need two choruses at home; D needs
  one; B and C are the home's own two faces and may start with the song.
- **Confirm the new key.** Inside the first two bars after any change but B, the new key's V and home both sound, and
  the tune sings the one note that differs (the new key's seventh or fourth). Without that the ear hears a wrong
  chord, not a new key.
- **The hook comes first in the new key.** The first line sung after a rise is the hook, exact in degrees (the user's
  rule that a song returns to its hook recognizably after a change of key).
- **One key event a song**, two at the long Length (such as D and then A). A and a changed chord under the hook (1.6)
  never share a pass. A key change in a bridge is its one contrast of harmony and takes one of the bridge's budget of
  WIZ-28.14; it is never combined with half time and new instruments (ARRANGING_ADVICE, Q8).

### 5.3 How the wizard decides (proposal WIZ-55.4)

WIZ-55.4. The Key changes field starts as the subgenre's, and the wizard resolves it so:

1. **Gates.** Each kind needs things of the song: A needs three choruses or a doubled last chorus, and room at the top
   of the carrier's range for the whole lifted chorus; B and C need a family that holds both modes; D needs a bridge
   of 8 bars or more; E needs a breakdown, a third verse or a staged ending; F needs a pre-chorus and a subgenre that
   lists it; G needs a jam. Length short gates out all but B and C.
2. **Need.** A's share is raised when the plan has run out of things to add: the last chorus is already at Energy 9 or
   10 by chorus 2, the band is small, or Contrast is narrow. It is lowered to nothing when the plan still has two
   additions unspent for the last chorus (6.4): a lift on top of everything else is the cheese people hear.
3. **Mood.** Bright favors A; bittersweet favors B, C and D to the flat sixth; dark favors B, E and D to the relative
   minor; tense favors D up a minor third and F.
4. **The subgenre's shares**, as data, with "none" the largest in most: as starting values, none in four songs of
   five across rock; A in a quarter to a third of the ballad, soul-ballad, big-studio sixties pop, disco and
   polished-rock presets and near none in punk, modern radio rock, roots and blues; B and C wherever the family is
   double-homed; D mostly in sixties pop, progressive and soft-rock presets; F only in the adventurous pop preset.
   Each share is to be checked against the chord dataset's sections where it labels keys, counting only, before it is
   trusted.
5. **A draw** among what passed, by the song's seed, with a named source of its own (WIZ-56.7).

The decision is made at step 1 of WIZ-56.4, with the frame, since it changes the first key (5.4) and the register
plan. It is a choice like any other: shown with where it came from, changed by a person, and never refused.

### 5.4 How the tune and the band handle it (proposal WIZ-55.5)

WIZ-55.5.

- **The tune follows by itself.** Tunes are patterns in scale degrees (WIZ-40.11) and a scene holds a Scale of its own
  (read in `docs/SCENES.md`; WIZ-40.12 already uses it for a change of mode). A chorus in a new key is the same
  pattern in a scene whose Scale is the new key. No second pattern is written for kind A.
- **The first key is planned from the last.** For kind A the song's first key is set one or two semitones under the
  key that puts the hook's top in its window (4.7), so that the lifted chorus reaches the window and does not pass
  it. For guitars the pair is chosen to end in a key that suits them (D then E, G then A); for horns likewise (B flat
  then C, E flat then F).
- **A half step or a whole step.** A whole step where the band is guitars and where the lift should feel strong and
  plain; a half step where keyboards or horns lead and where it should feel dramatic. The subgenre says; the page
  shows the key it makes.
- **Octaves.** For a move of a fourth or more (D, F, G) the tune in the new key is written in the octave that keeps
  it inside the register plan; a bridge has a tune of its own in any case and is written in its key from the start.
- **No pickup across the join.** A tune's pickup into a new key would be notes of the new key sounding in the old
  scene. In the first build the first note after a key change is on the downbeat or later, and the join is a stop, a
  held V or a fill, never the pickup pair. (A pickup written with accidentals is possible later.)
- **The approach chord** is written in `CHORDS` in the old section's last bar or half bar, as the new key's V: for a
  whole step up it is the old key's sixth-step chord made major; for a half step up it is the old key's flat-sixth
  chord, a chord rock already knows, which then resolves upward. The bass walks to it by half steps. A suspended V
  resolved is the dramatic version. The drummer plays the song's largest fill, or the band stops for a beat.
- **Each player reads the new scene.** Every accompanist follows `CHORDS` and the scene's Scale through its Musician
  (WIZ-40.7), so chords, bass approach notes and answers move together. The voicing limits of WIZ-16.12 are checked
  again in the new key: a lift may push the chord players' top over the tune or the bass under its range, and the
  octave is then set for that scene.
- **What changes in sound, on purpose.** A guitar in a new key trades open strings for closed shapes; a riff written
  around an open low string sits differently. In kind A this is part of the lift. A riff-led song (WIZ-56.5) takes
  kind A only by a whole step into another open key, or not at all.
- **Energy.** A rise counts as one of the two things a boundary may add (WIZ-47.8).

In an example scenario, a made-up ballad preset draws "the last chorus rises", a whole step. The window wants the
hook's top at E5, so the song is in D with the hook's top at D5 and the last chorus in E. The bridge ends on its
seventh bar on A (the old V), and its eighth bar is B major, the new key's V, the bass walking A, A sharp, B; the
band stops on the bar's fourth beat; the last chorus arrives in E with the hook on the downbeat, exact, with only the
harmony voice added.

### 5.5 What the page offers (proposals WIZ-59.21 to WIZ-59.23)

The user wants the wizard to ask. The Form tab's Song panel has five fields and room for one more at 80x24.

WIZ-59.21. The Form tab's Song panel gains one field, described here as "Key changes", a picker: the subgenre's
choice first, shown resolved, such as `none (from subgenre)` or `the last chorus rises (from subgenre)`; then none;
the last chorus rises; a brighter chorus; the bridge goes away; a step down; a new key by a shared chord, only where
the subgenre lists it. Kinds whose gates fail for the song as it stands are left out of the picker, as other pickers
leave out what cannot be played. Nothing warns.

WIZ-59.22. A section's panel on the Form tab gains a Key field, shown as the key it makes and where it came from:
`E (the song's)`, `F# (from key changes)`. A person may set any section to any key; the wizard then writes the
approach into it and, where another section follows in the old key, the way back. `Bksp` gives it back. This keeps
`U1`: the change is seen on the section it changes, with its way out there too. The chart's row shows the key where
it is not the song's.

WIZ-59.23. Under the kind, only what a person can hear as a choice: for a rise, "by" (a half step, a whole step, each
shown with the key it makes) and how it arrives (the section's Enters with already offers a stop, a build, straight
in). No numeral, no "dominant", no "modulation" (WIZ-59.12).

On Composition, the Chords panel shows each section's chords in that section's key, and Listen on a join (WIZ-59.10)
is the way to hear a key change before Apply: the last two bars before it and the first two after.

### 5.6 Where this changes the agreed design

- WIZ-28.14: "key center" stays unless the bridge's contrast of harmony is a visit to another key, which is then one
  of its two or three.
- WIZ-28.13: the hook's top is the song's highest note in degrees; a lifted last chorus sounds higher throughout, and
  that is the one way the whole chorus may pass it.
- WIZ-28.16: "a key rise" is already named in MELODY as a way to lift the last chorus; it becomes one of the recipes,
  counted as two.
- WIZ-40.12: a scene's Scale carries a change of key as well as of mode.
- WIZ-60.3: a section is heard in its own key; a check that the new key is confirmed in two bars is added
  (WIZ-60.17).
- WIZ-1.27: the key change leaves the list of kept ideas, as do stages in a solo, trading and a jam, in the steps
  section 8 suggests.

---

## 6. Intros in Stages, and How Arcs Are Planned

### 6.1 What the notes say, and where the demand differs

`SONG_STRUCTURE.md` ("Intros as Shapes") says a real multi-part intro is two gestures, a statement and an arrival,
with now and then a prelude: three parts at most; that "drums alone is no shape of its own: it is the fill lengthened
or the first layer of a build"; and that in groove music the order is drums, bass, chords, a lead line, the voice.
WIZ-58.6 lists "a layered build" among the shapes and WIZ-57.5 keeps an intro "under about 8 seconds unless its shape
needs a statement and an arrival". So the design has the shape the user asks for but no plan of its stages, and a
length rule that would cut it to nothing. Drums, then bass, then the rest is the layered build with its stages
written out, and it belongs to band music wherever the groove is the point: soul, funk, disco, and a good share of
rock.

### 6.2 The staged intro (proposals WIZ-58.12 to WIZ-58.15)

WIZ-58.12. A layered intro is two to four stages of one phrase each. A stage lasts 4 to 8 seconds: two bars at 120
BPM and under, four above (the same thinking in seconds as WIZ-57.3). Each stage adds one player, or one pair that
enters as one. The whole runs 8 to 16 bars and at most about 20 seconds at the single Length, 30 at the long one, so
that the main idea is still heard inside 30 seconds (WIZ-57.5): its last stage is where an instrument states the main
idea, or where the riff arrives.

WIZ-58.13. The order of entry is the subgenre's, as data: groove-led band music, the drums, then the bass, then one
chord player, then the lead's statement or a lick; riff-led rock, the riff alone, then a fill, then drums and bass
together on the riff; a ballad, one instrument alone, the rest held back into the verse and the first chorus. The
page's Starts with picker names the shape; a First player field (the retired wizard had one) lets a person start from
another player.

WIZ-58.14. What each stage plays, so that every stage is worth hearing alone:

| Stage | Who | What | Why |
| --- | --- | --- | --- |
| 1 | drums | the song's own kick bar with the time-keeping hand; the backbeat held back, or on a cross-stick | the listener learns the song's rhythm before any pitch; the kick bar is the bass's rhythm and, in a riff-led song, the riff's accents (WIZ-26.2, WIZ-26.3) |
| 2 | bass | enters by a slide or a pickup note into the downbeat; the verse's or the riff's figure | the bass tells the key and the chords before any chord sounds |
| 3 | one chord player | its light state: muted, picked, or one held chord a bar; the full backbeat arrives here | the groove is complete, small |
| 4 | the lead, or everyone | the main idea's figure once, from an instrument, with a crash on the stage's first beat; or the riff with the whole band | the arrival; the only crash of the intro |

Each entering player comes in with a small marker of its own (a pickup, a grace note, a flam), never cold on the
beat, and a small drum marker ends each stage (WIZ-26.6's marker, not a fill).

WIZ-58.15. A layered intro that grows into the verse's own groove leaves the verse with nothing to change, against
WIZ-58.7. So its exit is one of three, by the shape's Energy: the lead that stated the main idea stops and one more
player thins as the singer enters (the carry-on exit of WIZ-58.8, the singer's entrance being the event); or the
intro builds on the chorus's chords and level and drops to bass and drums for the verse; or the build stops for a
beat and the verse starts small. The intro's last stage is never louder than chorus 1 will be; its Energy is the
verse's or one over it.

A prelude (one instrument or a held sound, 2 to 4 bars, no beat) may stand in front of stage 1 in the subgenres that
have it, making the three parts the notes allow.

What returns (WIZ-58.9): the layers leave in the reverse order at the ending (WIZ-58.11), and the same idea serves a
stripped third verse or a breakdown in the middle: down to drums and bass, then the players back one at a time into
the last chorus (SONG_STRUCTURE, "Layered rebuild").

In llamatron's objects each stage is a scene of its own, a player who is not in yet having no clip (WIZ-40.3), as the
retired wizard's staged starts were ordinary sections. On the Form tab that is two to four short rows where one stood;
whether the chart shows them as rows or as one row with a count of stages is the user's to decide, and is asked in
section 10.

### 6.3 Where WIZ-57.5 should bend

WIZ-57.5's "under about 8 seconds" is right for a count, a fill or a riff said once and wrong for a staged intro,
which is the one shape whose length is its point. I propose the rule be by shape: a count or a fill, a bar; a
statement, 4 bars; a layered build, the lengths of WIZ-58.12; all under the 30-second rule for the main idea.

### 6.4 The arc, planned backward from the peak (proposals WIZ-47.13, WIZ-47.14)

WIZ-47.4 draws an arc; WIZ-47.8 and WIZ-47.9 say one or two things are added at each boundary and each return. What
is missing is the order of spending. A band has a finite list of things it can add, and a plan that adds the best
ones early has only loudness left for the end, which is the fault WIZ-1.22's dropped pass was correcting.

WIZ-47.13. The plan is made from the peak back:

1. Fix the peak (the last chorus, or where the arc says) at the top Energy and list what it will have that nothing
   else has: its two or three from the last chorus's lift (an extension, a higher last statement, a held last note,
   the harmony voice above, a key rise counted as two), the top stroke of loudness (WIZ-26.8), every player in.
2. Fix the valley before it (the bridge, a stripped verse or pass) at least three steps of Energy under the peak.
3. Cap the first chorus two steps or more under the peak (WIZ-57.8, "the first chorus is modest").
4. List every remaining thing the band can add, in the order of notice of WIZ-47.9 (a percussion layer, the bass
   moving more, a doubling, a counter-line, a wider register, a new instrument), and deal them out from the last
   return back to the first, one or two each. The first verse gets what is left: the least.
5. Where the list runs out before the first verse (a small band, a long song), the plan makes its rises by taking
   away first: a player out for the four bars before a join, a stripped first half of a verse.
6. Place the intro's stages under the first verse, or at the first chorus's level with a drop (6.2).

WIZ-47.14. Three curves are kept side by side for the whole song and shown to nobody but the checks: Energy
(WIZ-47.1), Tension (WIZ-47.3), and the height of whoever is in front. A song's peak is where two of the three are at
their highest together. Feeling comes from the places they part: a quiet, tense bridge; a loud, settled chorus; a
verse that climbs in pitch while the band stays down.

---

## 7. Musical Risks

Stated apart from cost, most serious first.

1. **The score cannot hear.** Fifteen measures rank candidates by what can be counted; whether a hook is loved is not
   among them, and a top-scored hook may be merely correct. The weights are judgment. Guard: a listening set that puts
   the top-scored hook beside a middle-scored one from the same pool, unlabeled; a measure the user cannot hear the
   worth of is dropped.
2. **Every song's hook converging on one mould.** A score pushed for its maximum finds the same arch every time.
   Guards: bands with the best value in the middle, the shares of families in the pick, the draw from the top band,
   and a check over forty seeds that no two hooks share an onset row and a contour (WIZ-60.18).
3. **A verse pressed flat.** The ceiling, the withheld note, the withheld rhythm and the withheld chord all push the
   verse down. A verse that only avoids things is dull, and a dull verse is skipped before the chorus is reached.
   Guard: the verse's tag as its own small hook, its own peak, and the solo test of WIZ-60.12 on the verse alone.
4. **Too much contrast: two songs.** Fourteen contrasts enforced with nothing held in common make a medley. Guard:
   the constants and the thread of 2.5.
5. **The key lift as cheese, or in the wrong genre.** It is the most recognized device in popular song and reads as
   a joke when it is not earned. Guard: none as the default, the need test, a low share, never in the families that
   lack it.
6. **A key change heard as a mistake.** If the new key is not confirmed, or the tune keeps a note of the old key, the
   ear hears wrong chords. Kind F is the most exposed. Guard: the confirm rule and its check; F built last and only
   for presets reviewed for it.
7. **A borrowed chord against the tune.** A tune's 6 over the minor iv, a 7 over bVII, a 3 over bVI. Guard: the
   common-note rule of 4.3.
8. **A lifted chorus out of range, or muddy.** The tune passes its carrier's top, the chord players rise over the
   tune, the bass leaves its octave. Guard: the first key planned from the last, and the voicing check per scene.
9. **Motif development that sounds like an exercise.** A sequence carried four steps up a scale is itself a machine
   tell. Guard: three in a row at most, the third broken; one operation at a time; rests.
10. **Long solos without bends.** In the blues and in rock a lead without bends and vibrato loses most of its voice,
    and 64 bars of it will tire. Guard: default lengths of 8 and 16; long solos a person's choice; the bend lane.
11. **A written jam is not a jam.** It plays the same every time. It can sound like a good take; it cannot surprise
    twice. This should be said plainly in the documents.
12. **A staged intro delays the hook.** Intros have shrunk for a reason (measured). Guard: the seconds caps, the
    30-second rule, and stage 1 being the song's own rhythm and not a generic beat.
13. **Timing that means something still sounds loose** to an ear that wants the grid. Guard: all of 4.6 but the
    tune's phrasing is off unless Performance is toward loose.
14. **Leaning notes with plain sounds.** On a sustained General MIDI sound a dissonance on the beat is harsher than
    when sung. Guard: resolve inside a beat, softer on the leaning note than on its resolution, a low rate.
15. **Two homes heard at once.** A minor verse and its relative major chorus over a loop that fits both leaves home
    in doubt; WIZ-60.3's check will flag it. Guard: the chart marks it as meant (as WIZ-16.4 does for weak-bar homes)
    and the tune decides it, dwelling on each key's own home note.
16. **Stereotyped feeling.** Four moods mapped to colors is crude; minor is not always sad. The tables are a place to
    start, and the user's ear will move them.
17. **Wearing the hook out.** The ledger raises the count of statements; over 14 in a single-length song is too many.
18. **A redraw that never passes.** More gates mean more sections kept as "the best of a bad lot". The song is still
    made (WIZ-56.8); the checks must say so by name, or weak sections hide.

---

## 8. Cost

Stated apart from risk. None of it was measured; the run-time figures are estimates to be measured before and after,
as `PR8` and `B10` ask.

**Time when a song is made.** The hook pool is about 24 rhythm rows and about 96 candidates of at most 16 notes, 15
measures each, times two or three chorus progressions (1.4.1): a few thousand small sums, once a song and once more
for each Another Take. The verse's contrast check redraws a verse a bounded number of times against 14 counts. A
64-bar solo is 32 sentences, each a bounded draw. All of it runs when the wizard writes, never on a timing path, and
should cost well under the time the Realizer takes to play the song for the checks; that is to be measured, with
Another Take's time to first sound the number that matters to a person.

**Building, by size.** Largest first:

1. The contrast counts and the planned-backward arc touch every writer and every player: they belong in steps 1 and 2
   of WIZ-1's order, not later, since a plain song is exactly where verse and chorus must differ.
2. The hook pool, measures and pick: step 1, replacing "draw, check, keep the best" for the main idea. The ledger of
   statements: step 2, with the returns.
3. Solos in three layers: step 4 for 8 and 16 bars; 32 bars with the band's slope, step 4 or 5; waves, trading and a
   jam after step 6, as WIZ-55 and WIZ-54.
4. Key changes: kinds B and C with the chord families in step 1 or 2 (a scene's Scale and nothing more); kind A with
   the lifted last chorus in step 2; D with the bridge in step 4; E with step 3's endings and breakdowns; G with the
   jam; F last.
5. Staged intros: step 3, with the intro shapes.
6. Phrase shape, leaning notes, color budget, the top-note line: step 1 for the phrase shape (it is the first tell),
   the rest in step 4.

**Data to write and review.** Each subgenre's preset grows: shares of key-change kinds, the direction of the pace
contrast, the order of entry, the solo's stage values, the color budget by mood. Each number needs the review and the
listening set that WIZ-1.14 already asks of a preset. This, not the code, is the larger cost.

**The page.** One field on the Form tab's Song panel (six of eleven rows used), one on a section's panel (nine of
eleven), a line on the main idea's panel for the take, a First player field where the intro is staged. Each is drawn
for the user first (WIZ-59.14) and each needs its name from the user (`D1`).

**Tests and checks.** Seven new checks (below). Every setting plays (`T13`) and every choice changes the song: each
kind of key change must make a different song from "none", which holds by construction. Scene counts rise (staged
intros and solos), and with them the sets that must open, play and export (`T9`).

**The user's listening.** The dearest cost. This plan adds listening sets for: top-scored against middle-scored
hooks; a verse and chorus pair at the old thresholds and the new; each kind of key change at its join; a 16-, 32- and
64-bar solo with each part alone; a staged intro against a four-bar one.

### 8.1 The new checks (proposals WIZ-60.14 to WIZ-60.20)

- WIZ-60.14 The main idea is stated 7 to 12 times at the single Length; every statement keeps the head and the
  rhythm; each differs from the reference in at most one listed way.
- WIZ-60.15 A chorus against its verse passes eleven of the fourteen counts of WIZ-28.31 (six of the tune's, two of
  the harmony's, the band's three), the three marked always among them; the report gives every count for every listening song.
- WIZ-60.16 The tells of 4.2 that have numbers: no line at one loudness (a spread of 8 or more inside a line); breaths
  of at least two sizes in a section; a rest share inside the style's band; at least one player out under Energy 8.
- WIZ-60.17 After a change of key, the new key's V and home sound within two bars and the tune sings the changed
  note; no tune note of the first two bars is outside the new scale; the hook is the first line after a rise.
- WIZ-60.18 Over forty seeds of one subgenre, no two main ideas share an onset row and a contour, and the families
  drawn stand near the preset's shares.
- WIZ-60.19 A solo: seven sentences in ten trace to a pool motif by one operation; eight chord arrivals in ten carry a
  chord note; the top note sounds in one wave only; no run without a rest of a beat passes two bars outside a climb;
  each wave's peak is over the last; the band's weight (WIZ-60.9) rises stage by stage.
- WIZ-60.20 A staged intro: each stage adds a player; note starts rise stage by stage; the last stage is not heavier
  than chorus 1; the main idea is heard by 30 seconds; the first verse differs from the last stage in one of density,
  level, register or material.

---

## 9. Where This Report Disagrees With the Agreed Design

1. **WIZ-56.8, "keeping the best"**, has no measure of best for the main idea. Proposed: WIZ-28.23 to WIZ-28.27.
2. **WIZ-56.4, strict order.** The chorus's chords should be chosen with the hook, by one bounded step back
   (WIZ-28.26).
3. **WIZ-28.5, the last note as the highest note of the song**, contradicts WIZ-28.6's falling and one-note families
   and HOOKS. Proposed: WIZ-28.30.
4. **WIZ-28.9, the verse "busier".** The direction is the subgenre's (WIZ-28.33).
5. **WIZ-60.4, by way of PHRASING's check 5.** Three of five at small thresholds does not prove a different verse,
   and reads the tune alone. Proposed: WIZ-28.31, WIZ-16.13, WIZ-21.16, WIZ-60.15.
6. **WIZ-28.15, one solo design for every length**, and the note behind it that puts the band "at full intensity"
   under a solo. Proposed: WIZ-28.34 to WIZ-28.36, WIZ-21.17, WIZ-55.1.
7. **WIZ-56.3, no player written from another's notes.** Under a solo, a trade or a jam the band must read the
   soloist, one sentence behind (WIZ-56.11).
8. **WIZ-56.10, one surprise a song.** Kept for events of form; harmonic colors counted apart, two at most
   (WIZ-16.14).
9. **WIZ-28.14, the key center stays in a bridge**, and WIZ-1.27, a change of key as a kept idea. Proposed: section 5.
10. **WIZ-57.5, an intro under about 8 seconds.** By shape (6.3).
11. **WIZ-16.11, the key chosen for the band alone.** Also for where it puts the hook's top (WIZ-16.16).
12. **WIZ-59.8, Another Take with no way back.** Kept takes (WIZ-28.27, WIZ-59.20).
13. **WIZ-26.10 is right** to keep timing tight; I add only that what moves should move for a reason (WIZ-26.14).

Where I agree and would change nothing: one writer for every genre; rhythm before pitch; the hook written first and
the chorus as its frame; the register plan; returns by recipe; Energy that never rewrites a tune; one or two things
added at a boundary; joins set by the harmony; no gauge of note-to-note motion on any panel.

---

## 10. Things Only the User Can Settle

Listed for whoever writes the questions; none is asked here.

1. The names of every new field and choice: the key-change field and its kinds, the section's Key field, the take
   line, the First player field, what a solo's and an intro's stages are called as scenes.
2. Whether "none" should be the resolved default for key changes in most subgenres, as proposed, given that the user
   wants the wizard to ask about them.
3. Whether a staged intro and a staged solo show on the Form tab's chart as a row a stage or as one row with a count.
4. Whether harmonic colors may be counted apart from the one surprise of WIZ-56.10.
5. Whether the thresholds of WIZ-60.4's check 5 may be replaced by WIZ-60.15 (a check's threshold changes only with
   the user's yes, WIZ-60.13).
6. Whether long solos (32 bars and more) wait for a pitch bend lane in the blues and rock subgenres.
7. Whether a demo fits each of these once built (`F4`).

---

## Files Read

In `/Users/michaeldehaan/Devel/llamatron`:

- `.claude/planning/WIZARD_DESIGNS.md` (all of it)
- `.claude/features/WIZARD_IDEAS.md`, `.claude/features/SONG_WIZARD.md`
- `.claude/notes/music_theory/MELODY.md`, `HOOKS.md`, `PHRASING.md`, `LEADS.md`, `HARMONY.md`, `SONG_STRUCTURE.md`,
  `ARRANGING_ADVICE.md`, `BAND_INTERPLAY.md`, `genres/JAM.md`
- `.claude/notes/wizard/RETIRED_WIZARD.md`
- `development/py_legacy/src/llamatron/wizards/create_song/style_templates/rock.yml` (its sections, their plans, the solo's
  shapes and the melody habits) and the outline of `melody.py`, read only
- `docs/SCENES.md` (a scene's Scale, Tempo, ramps and Velocity) and `docs/IMPORTING.md` (no pitch bend), read only
