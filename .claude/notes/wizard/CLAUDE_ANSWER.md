# The Song Wizard: Claude's Answer on Electronic Music, Variety, Melody, Classical and Key Changes

This is my own answer to each question. The professor's second opinion, four reports, comes after it; the two are then
merged into one revision of `WIZARD_DESIGNS.md` for the user to agree. Every name a person sees here is a plain
description waiting for the user's names.

## 1. Music without a band

The design's spine, the chart, does not need a band. What it needs is a list of parts, each with a job, a set of
states and a place to enter. For electronic music the parts are layers, the jobs are the layer's role in the mix, and
the states are how busy and how open each layer is.

| Band genres | Electronic genres |
| --- | --- |
| a player (bassist, drummer, guitarist) | a layer (kick, bass, hats, pad, lead, stab, riser) |
| a player's state (light, strong, full) | a layer's state: off, filtered, open, doubled, with its own pattern for each |
| a section (verse, chorus) of 4 to 16 bars | a block of 8, 16 or 32 bars, named by what it does: intro, groove, build, breakdown, drop, outro |
| a join: a fill, a push, a stop | a transition: a riser, a snare roll, a filter sweep, a cut to silence, a crash |
| Energy as size and busyness | Energy as which layers sound, how open their filters are, and how dense the drums are |
| the hook sung in the chorus | the hook as the lead line of the drop, a chord stab sequence, a bass motif, or a timbre that changes |

The tabs stay. The Band tab becomes the list of layers: each layer's role, its sound (a built-in synth), and when it
first enters. The Form tab's chart shows blocks rather than verses, with an Energy bar each, as it does now.

The four examples, as the Form tab's chart would show them. A bar of `█` is Energy, out of 8.

Minimal techno, 126, A minor, 7:00 (192 bars). Memory comes from groove and from one sound that slowly changes, not
from melody: the plan's main idea is a short motif and a filter that opens over minutes.

```
   intro      32 ██░░░░░░   kick and hats alone, then the bass at bar 17
   groove-1   32 ████░░░░   the motif enters, its filter half open
   shift      16 ███░░░░░   the kick drops out for 8 bars, the motif's timbre turns
   groove-2   48 █████░░░   percussion added, the filter opening across all 48 bars
   peak       32 ██████░░   every layer, the motif's filter fully open
   outro      32 ██░░░░░░   layers leave in the order they came
```

Big beat, 130, E minor, 4:00 (128 bars). A breakbeat, a fat bass riff, short loud stabs and a hook that returns like a
chorus; it is the most song-like of the four.

```
   intro       8 ███░░░░░   the break alone, then a riser
   verse-1    16 █████░░░   break, bass riff, a stab every second bar
   chorus-1   16 ███████░   the hook line over the full break
   breakdown  16 ██░░░░░░   the break filtered, the hook's chords held
   verse-2    16 █████░░░   the bass riff changed in its last bar
   chorus-2   32 ████████   the hook twice, the second time an octave up
   outro      24 ███░░░░░   the break and the riff, cut to silence on the last beat
```

Trance, 138, F minor, 7:00 (240 bars). The breakdown is the emotional center: the melody is heard alone over held
chords, then the build and the drop give it back with everything.

```
   intro      32 ██░░░░░░   kick, then bass, then hats, 8 bars apart
   groove     32 ████░░░░   an arpeggio enters; the chords are heard first here
   build-1    16 █████░░░   the melody hinted, filtered; a riser
   drop-1     32 ███████░   the melody in full
   breakdown  32 █░░░░░░░   no drums: pads, the melody alone, slowly
   build-2    16 ██████░░   snare roll, riser, rising filter
   drop-2     48 ████████   the melody doubled an octave up, the arpeggio doubled
   outro      32 ██░░░░░░   layers leave
```

House, 124, C minor, 6:00 (184 bars). A chord stab sequence and a bass line carry the hook, with a vocal-like lead in
the drop.

```
   intro      16 ██░░░░░░   kick and hats
   groove-1   32 ████░░░░   bass, then the chord stabs at bar 17
   break      16 ██░░░░░░   the kick out, the stabs filtered
   drop-1     32 ██████░░   the lead hook over stabs and bass
   groove-2   32 █████░░░   the stabs' rhythm changed, the bass busier
   drop-2     32 ███████░   the lead hook, its answer added
   outro      24 ██░░░░░░   layers leave
```

The professor's electronic report draws each of the four genres' Genre, Form, section, Band and Composition tabs in
full; I have drawn only the chart here, since that is where the four differ most.

## 2. Variety: each run must sound different

Sameness comes from drawing surface details while the song's spine stays fixed. So variety has to be drawn where a
listener notices it first, in this order: the main idea (its contour, rhythm, range), the chord progression and its
harmonic rhythm, the form and its arc, the groove, then the parts' sounds and figures. A fill is the last thing a
listener notices, and a different fill is not a different song.

Each subgenre then holds, as data researched and written once:
- **Moods**: 4 to 6, each a set of musical choices: mode, tempo range, harmonic rhythm, register, density and
  articulation.
- **Kinds of song**: 3 to 5 forms and arcs.
- **Progression families**: 8 to 20, each with several progressions, by mood.
- **Main idea shapes**: 6 to 10 contour and rhythm types.
- **Grooves**: 4 to 8.
- **Each part's states and figures**: 3 to 6 figures a state.

A song draws one of each, and the main idea is written new each time from its shape. Taking only the first four lists
at their low end (5 moods, 3 forms, 10 progressions, 6 shapes), a subgenre already yields 900 combinations before any
melody is written, and each combination differs in something a listener hears first. A check measures sameness: songs
drawn with different seeds are compared on their main ideas' contour and rhythm, their progressions and their forms,
and a subgenre fails where two seeds come too close.

Populating this is research done subgenre by subgenre: the notes in `.claude/notes/music_theory/genres/`, measured
against the public-domain corpus where it has the style, written as each subgenre's data, then heard as a listening set
of ten songs of one subgenre side by side. Ten songs that sound alike send the subgenre back.

## 3. Arcs and multi-part intros

An arc is a curve of Energy over the form, chosen per song from the subgenre's arcs (WIZ-47). Energy is turned into
which parts sound and in what state. A multi-part intro is then not a special case but what the plan does at a low
Energy rising block by block: the parts enter in the subgenre's order (drums, then bass, then the chords, then the
lead, or the genre's own), each at a block boundary, staggered so that only one or two enter at a time. The same plan
strips parts in a breakdown and returns them in a drop. The intro is written last, from the parts the song already
has, so that it introduces the song's own material.

## 4. Strong hooks, verses that differ, long solos

**Hooks**: the writer makes many candidates (dozens) for the main idea, each from the subgenre's shapes, and scores them.
A hook scores high for:
- a rhythm of its own, which a person could tap;
- one leap, recovered by step;
- its highest note on the strongest beat of the strongest chord change;
- a short cell repeated with a twist at its end;
- a range a voice can sing;
- a clear arrival on a chord tone.

The best few are offered through Another Take. The chorus is built around the hook, and the hook returns changed just
enough: the same rhythm with a new last note, or the same notes in a higher octave.

**Verses**: they are written to contrast, by measured margins, on six things:
- a lower register, by a third to a fifth;
- a different rhythm density: more notes, or fewer;
- a narrower range;
- speech-like rhythm against the hook's held notes;
- slower harmonic rhythm;
- a lighter accompaniment.

A verse that comes too close to the chorus on these measures is written again. This is the weakness before: the
retired wizard wrote verse and chorus from the same melody writer with different settings.

**Solos**: a long solo is a story told in stages, never a walk over a scale:
1. a motif taken from the song, stated plainly;
2. developed by sequence, inversion and rhythmic displacement;
3. climbing in register and density, with the band answering;
4. a peak of held notes high;
5. a return to the song's hook to hand back.

Each stage is 8 to 16 bars, so a 64-bar solo has room for all five. The band's states rise with it.

## 5. Emotion without sounding made by a machine

The tells of machine-made music:
- every note on the grid and at one loudness;
- every phrase the same length;
- chords that change only on bar lines;
- melodies that never rest;
- no surprise in the harmony.

The plan answers each:
- **Phrasing:** timing and loudness shaped by phrase, so a line leans toward its main note and falls away. Phrasing,
  Timing and the scene's swells already do this.
- **Space:** phrase lengths that vary, and rests the melody keeps.
- **Harmony:** some chords change ahead of the bar; suspensions resolve; the occasional borrowed chord and deceptive
  cadence come at the moment the song most needs a lift.
- **Restraint:** the biggest moment is saved for once, at the peak.

Emotion is mostly carried by harmony and its timing, so the harmony writer chooses where tension builds and where it
resolves, from the arc.

## 6. Classical: digesting the corpus and composing movements

The public-domain corpus can be measured once, offline, into data the composer reads. Measured:
- interval and rhythm statistics for motifs;
- how motifs are transformed, by sequence, inversion and augmentation;
- harmonic transition tables by period and form;
- cadence types and where they fall;
- phrase lengths and modulation plans;
- texture by section.

Nothing learned is checked in as a model; only tables, as data. The composer itself is rule-based:
- **A form as a plan:** binary, ternary, minuet and trio, rondo, theme and variations, sonata form, fugue, invention,
  passacaglia, each with its sections, key areas and lengths.
- **A motif written first:** from the corpus's statistics for the period.
- **Development by technique:** each section develops the motif by the techniques that section calls for.
- **Counterpoint:** two to four voices held by voice-leading rules.
- **A key plan for the arc:** home, away to the dominant or relative, wandering in a development, a return.

A 9-minute movement at a moderate tempo is 200 to 300 bars, enough for a sonata form or a large rondo.

**Orchestration** works as the user suggests:
1. The composer writes a keyboard sketch: melody, bass and inner harmony.
2. The sketch is orchestrated: each line given to a section by range and role, doubled for weight, and recolored at
   each section of the form.

The arc is carried by texture as much as by loudness: a solo instrument, then strings, then winds joining, then the
full orchestra at the return. llamatron's tracks hold the sections, and its General MIDI or built-in instruments play
them.

Classical needs its own composer and its own page. Its spine is a form and a key plan rather than a chart of a band's
sections, but it shares the wizard's tabs and its Apply.

## 7. Key changes

Key changes are a strength the song wizard should have, chosen to fit the song, never by default. It asks first: the
Form tab offers Key Plan, whose choices are none, a lift in the last chorus, a bridge in another key, or the
subgenre's way. Each is done the way that sounds right:
- **The last-chorus lift:** up a step or a half step, prepared by its new dominant. Common in pop, country and
  trance's last drop; never in minimal techno.
- **The bridge away:** to the relative minor or major, or the subdominant, by a pivot chord, returning by the home
  key's dominant.
- **A modal shift:** the same root, a different mode, for a darker or brighter section.
- **In classical:** the form's own key plan, modulating by pivot chords.

The melody is moved with the key, and its range is checked so that it stays singable after the move.

## The musical risk

The largest risk is that rules give music that is correct but not moving: a hook can score well on every measure and
still not stick. For that reason the scores choose among candidates, a person's ear picks through Another Take, and
listening sets judge every step.
