# Guitar

Guitar is a clean electric guitar: six strings, each one vibrating on its own,
picked, plucked with the fingers or tapped, and heard through the guitar's
pickups and tone control. Every note is played on a string and a fret, as a
guitarist would play it, so a note rings on, darkens and dies away as a real
string does, and a new note on a string that still sounds stops the old one.

![Guitar on the Oscillators tile, with its three columns](../../screenshots/osc_guitar.png)

Open `examples/learning/25_guitarify_plugin.yml` to hear every preset play
twenty-one guitar styles; see
[Guitarify Plugin](../../demos/TUTORIAL.md#guitarify_plugin).

## Which notes to give it

> [!TIP]
> For chords, strumming, picked arpeggios and bass notes that follow the
> chords, turn on the track's [Accompaniment](../../generators/ACCOMPANIMENT.md)
> tab in guitar mode. For tunes, riffs, lead lines and bass lines, write the
> notes by hand in the pattern.

The Guitar plays from E1, its open low E string, to D5, the twenty-second fret
of its high E string, in standard tuning; the drop and open tunings reach down
to D1. A note outside that range is silent on the Guitar. The MIDI export still
writes it.

## Settings

| Setting | What it does |
| --- | --- |
| Mode | What kind of guitar it is. Electric is the only mode. |
| Played with | Plectrum, Fingers or Tapping. A plectrum gives a bright, sharp start; fingers a round, soft one; tapping drives the string onto its fret with no pick at all. |
| Pick position | How far from the bridge the string is struck, from 20 to 200 mm. Near the bridge is thin and bright, near the neck full and round. |
| Hardness | How hard the plectrum or the fingertip is. Harder is brighter. |
| Strings | Light, Regular, Heavy or Flat-wound. Heavier strings ring longer and fuller; flat-wound strings are dark and short, for jazz. |
| Palm mute depth | How far the picking hand's edge rests on the strings in a palm-muted note. Deeper is shorter and darker. |
| Let ring | When on, each string goes on sounding after its note ends, until that string is played again. |
| Bend amount | How far a bent note rises: a half step, a whole step or a step and a half. |
| Bend time | How long a bent note takes to reach the top of its bend. |
| Pickups | Which pickups are heard: Neck, Neck + Middle, Middle, Middle + Bridge, Bridge or Neck + Bridge. The neck pickup is warm, the bridge pickup bright and thin. |
| Pickup type | Single coil, Wide single coil, Two coils or Split. Two coils are thicker and darker; Split hears only one of the two coils. |
| Tone | The guitar's tone control. Turning it down darkens the sound. |
| Body | Solid, Semi-hollow or Hollow. A hollower body takes more of the strings' energy, so notes are shorter and softer. |
| Tuning | The tuning of the open strings: standard, drop D, open G, open D or DADGAD. |
| Position | The fret the fretting hand stays at, from 0 to 12. |

## Techniques

A step's Keyswitch row chooses how the Guitar plays its note. The Guitar's
[Keyswitch Map](../../INSTRUMENTS.md#keyswitch-map) names its ten slots, on
MIDI notes 0 to 9: Palm mute, Legato, Bend, Vibrato, Dead note, Harmonic,
Squeal, Tap, Bar vibrato and Bar dip. A step can choose several at once.

| Slot | What the note does |
| --- | --- |
| Palm mute | Starts as loud as an open note and turns dark at once, shorter and darker as Palm mute depth rises. |
| Bend | Rises by Bend amount over Bend time and stays there. A bent note is never played on an open string. |

> [!NOTE]
> Legato, Vibrato, Dead note, Harmonic, Squeal, Tap, Bar vibrato and Bar dip
> have their slots but do not change the sound yet.

## Where each note is played

The hand at Position reaches four frets past it. Each hand-written note goes on
the string that reaches it from there, the lower fret winning where two
strings do. Position is also a choice of tone: at 0 the notes use the open
strings and the low frets, and sound bright; at 5 to 7 they move to thicker
strings higher up, and sound round; at 9 to 12 they sound like a high lead.

Notes that start together, as a chord, each get a string of their own, the
lowest and the highest note first. Where a chord has more notes than there are
free strings, a middle note plays again on the nearest string. A note that a
glide runs into stays on the string the glide comes from.

Every pass of a clip plays its notes on the same strings, from any bar the
song is played from and in the WAV export.

The Accompaniment in guitar mode chooses the string and fret of every note it
plays with its own Tuning, Position and Capo, and the Guitar plays each note
there, whatever its own Fingering column says. Its Mute and Muted bass strokes
are palm-muted on the Guitar: dark from just after the attack, and shorter and
darker as Palm mute depth rises.

A new Guitar instrument starts with no filter and with To Amp under Env 1 off,
since its strings die away by themselves.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Neck single coil, Neck + middle
single coils, Bridge single coil, hard pick, Neck two coils, tone 70%, Hollow
body, flat-wound, Middle single coil, fingers, Bridge two coils, tapped,
Middle + bridge single coils, Neck two coils, tone 20%, Bridge two coils, deep
mute, Bridge, light strings, Wide coil, heavy strings, and Neck single coil,
fingers.
