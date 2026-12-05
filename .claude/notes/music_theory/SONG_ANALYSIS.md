# Song Analysis: Reading a Score into Chains and a Description

How a program reads a notated score of keyboard or ensemble music into two things: an analysis that describes the piece
(its chords in time, its sections, its themes, where its texture changes), and Markov chains that hold only what follows
what, from which new music like it is made. Both are made by software from the score's notes alone, never written by
hand, and both stand in one file for each piece. The analysis can steer how the chains are used; the chains never hold
where in the piece anything happened.

## The Two Outputs

- **The chains** say what tends to follow what: for each window of a few things in a row, every continuation found and
  how many times. They hold counts, never chances, and no position in the piece: no bar, no section, no time. What
  repeats in every bar, such as the step of the bar a note starts on or how long it lasts, is general and may stay.
  (judgment)
- **The analysis** describes this one piece: each chord's span with its bar and beat, the sections, the themes and where
  they return, and where each staff's way of playing changes. It explains a piece, and it can lend the chains a form,
  a theme to start from, or the places a phrase ends. (judgment)
- The looseness is a dial when the chains are used, not a change to what they store. Played as counted, the chains
  stay close to the source; with the counts flattened (each raised to a power under one before choosing, a
  temperature), rarer continuations come up more and the music wanders further; mixed with another source's counts,
  the two blend. A window with no continuation, or with only one, falls back to a shorter window, which keeps music
  going without end and without copying. Cadences fixed at phrase ends hold the phrases together however loose the
  dial. (judgment)
- Windows long enough to have one continuation each reproduce the source; in a single piece, from about five figures
  up, fewer than one window in twenty offers a choice, so the long windows mostly copy and the short ones mostly
  choose. (measured, on two rags)

## Reading the Score

- A score is read as written: each section once, no repeat played, first and second endings in the order they stand,
  so a few windows cross from a first ending into its second. Times count in whole notes from the first bar line, so a
  pickup does not move the beats. (practice)
- The melody of a piano score is the highest note of the top staff at each moment a note starts there. (practice)
- Each stretch under one key signature has one key: the signature's major key, or its relative minor where the
  stretch's last bass note is the minor key's tonic, since a section ends on its tonic; where it ends on neither, the
  one of the two that the notes' lengths fit best against the major and minor key profiles. Fitting the profiles
  alone can choose the relative minor of a section plainly in major. (measured, on two rags)

## Chords

- **Per beat.** The notes sounding in each beat are gathered, each held to the end of its beat as a piano's pedal holds a
  broken chord's quick notes, and the chord they fit best is named as a Roman numeral of the stretch's key, applied
  chords included (V7/IV for a seventh chord that leads to IV). Without the hold, a sixteenth-note arpeggio's notes
  sound too briefly to count and the beat's chord is missed. This reads stride and block-chord accompaniment well and
  fails where the harmony moves slower or faster than the beat, or where non-chord tones crowd a beat. (measured, on
  two rags)
- **Over spans chosen by fit.** The music is split into spans of a beat, two beats or a bar, choosing the split where
  each span's notes fit one chord best with a small cost for every change of chord, so that a bar of one broken chord
  reads as one chord. Each note is weighed by how likely it is to be a chord tone: more on a strong beat, more when
  long, more when reached or left by a leap, less when reached and left by step on a weak beat, most when it is the
  lowest note on a downbeat. Each chord named carries how well it fits, so a weak reading shows. (practice)
- **Voices implied by one line.** A line that alternates between a low and a high register is often two voices taken
  in turn; splitting it into streams by register and nearness lets a chord be heard across the streams. (practice)

## Non-Chord Tones

Once a span's chord is known, each note outside it is labeled by how it moves, each by its own rule:

| Kind | Rule |
| --- | --- |
| Passing | reached by step, left by step in the same direction, on a weak position |
| Neighbor | reached by step, left by step in the opposite direction, back to the same pitch |
| Suspension | the same pitch held or tied across a change of chord, outside the new chord, resolving down by step |
| Appoggiatura | reached by leap, on a strong position, outside the chord, left by step to a chord tone |
| Anticipation | outside the present chord, in the next chord, the same pitch going on into it, often tied |

- An anticipated note belongs to the chord it anticipates, and is counted against that chord; counted against the
  chord it sounds in, it reads as the wrong degree. Syncopation in ragtime and much popular music is anticipation.
  (practice)
- A suspension's held note is the old chord's note heard on the new chord's downbeat, the hardest case for naming the
  new chord. (practice)

## Figures

- A **figure** is one melody note as its chord's Roman numeral and its scale degree, an accidental kept for a note
  outside the scale: `[I, 3]`, `[IV, #2]`. With its rhythm it is `[chord, degree, length, step]`, the length and the
  step of the bar it starts on in sixteenths. (judgment)
- A figure's degree is of the key, so a line held while the chords move under it keeps its figures' degrees; a figure
  read against the chord instead moves with the chord. Both readings are needed: some figures move with the chord, some
  stay with the key. (measured, on two rags)

## Realizations

- A **realization** is how one staff plays one span's chord, each note written as `[chord note, octave, step]`: the
  chord note `R`, `3`, `5` or `7`, or a non-chord tone's kind and the chord note it moves to; the octave counted from the
  span's lowest note; the step in sixteenths from the span's start, notes on one step struck together. The chord is not
  in the realization, so one way of playing counts once whatever chord it plays. (judgment)
- Each different realization is numbered once in the file, and the realization chains hold only those numbers: for
  each staff and each width, every window of realizations in a row and what followed. (judgment)
- Generating, the chords come from the figure chains, each chord's realization from the realization chains given the
  last ones, the chord's role and, as a hint, its place in the phrase, then played on the actual chord in the inversion
  and octave that move the voices least; the melody's main notes come from the figures and are ornamented with
  non-chord tones as often and where the source does. (judgment)

## Sections, Themes and Changes

- **Themes** are runs of figures that return nearly unchanged; every repeated run in a piece is found quickly with a
  suffix array, and the longest returning runs are its themes. (practice)
- **Sections** begin where the texture changes sharply, measured by comparing each stretch of realizations and note
  density with the stretch before it, and most surely where such a change meets a cadence. Sections are lettered by
  order of first appearance, a returning section marked as the one it returns to. (practice)
- **Change points** are where a staff's realization changes from one span to the next; counting them by bar of the
  phrase and at section starts shows where a composer changes the playing, so a generator changes it there too and not
  at random. (judgment)
- What a piece's analysis records: its sections, each with its bars, key and the section it repeats; its themes, each
  run of figures with every place it returns; and its change points by staff, counted by bar of the phrase and at
  section starts. (judgment)

## Risks

- A wrong reading of non-chord tones gives a wrong chord, and every realization learned from that span is wrong with
  it; the chord spans and labels need a test against passages whose harmony is known. (judgment)
- Flattened too far, the chains lose the phrase and wander: the backing off to shorter windows and the fixed cadences
  are the guards. (judgment)
