# Guitar

Guitar is a clean electric guitar: six strings, each one vibrating on its own,
picked, plucked with the fingers or tapped, and heard through the guitar's
pickups and tone control. In its Bass mode it is an electric bass of four or
five strings, fretted or fretless (see [Bass mode](#bass-mode)). Every note is
played on a string and a fret, as a
guitarist would play it, so a note rings on, darkens and dies away as a real
string does, and a new note on a string that still sounds stops the old one.

Open `examples/learning/25_guitarify_plugin.yml` to hear every preset play
twenty-one guitar styles; see
[Guitarify Plugin](../../demos/TUTORIAL.md#guitarify_plugin).

## Which notes to give it

> [!TIP]
> For strumming, picked arpeggios and bass notes that follow the chords, write
> the chords in the pattern and choose a ready-made style in Preset under
> [Playing style](#playing-style), such as folk strum. For tunes, riffs, lead
> lines and bass lines, write the notes by hand in the pattern.

The Guitar plays from E1, its open low E string, to D5, the twenty-second fret
of its high E string, in standard tuning; the lowest tuning, drop C, reaches
down to C1. A note outside that range is silent on the Guitar. The MIDI export
still writes it.

## Settings

The Guitar's settings are on two tabs, whose names are on the top line of the
panel under the tiles: Hardware is what the guitar is made of, Style how it is
played.

### Hardware

![The Hardware tab of the Guitar](../../screenshots/osc_guitar.png)

| Setting | What it does |
| --- | --- |
| Mode | What kind of instrument it is: Electric, the guitar these tables describe, or Bass, described under [Bass mode](#bass-mode). |
| Body | Solid, Semi-hollow or Hollow. A hollower body takes more of the strings' energy, so notes are shorter and softer. |
| Tone | The guitar's tone control. Turning it down darkens the sound. |
| Pickups | Which pickups are heard: Neck, Neck + Middle, Middle, Middle + Bridge, Bridge or Neck + Bridge. The neck pickup is warm, the bridge pickup bright and thin. |
| Pickup type | Single coil, Wide single coil, Two coils or Split. Two coils are thicker and darker; Split hears only one of the two coils. |
| Strings | Light, Regular, Heavy or Flat-wound. Heavier strings ring longer and fuller; flat-wound strings are dark and short, for jazz. |
| Tuning | The tuning of the open strings: standard, half step down, whole step down, drop D, drop C sharp, drop C, open G, open D, open E or DADGAD. Drop C sharp and drop C are half step down and whole step down with the lowest string another whole step lower. |

### Style

![The Style tab of the Guitar](../../screenshots/osc_guitar_style.png)

| Setting | What it does |
| --- | --- |
| Played with | Plectrum, Fingerstyle or Tapping. A plectrum gives a bright, sharp start; fingerstyle a round, soft one; tapping drives the string onto its fret with no pick at all. |
| Hardness | How hard the plectrum or the fingertip is. Harder is brighter. |
| Palm mute depth | How far the picking hand's edge rests on the strings in a palm-muted note. Deeper is shorter and darker. |
| Always palm mute | When on, every note is palm-muted, at Palm mute depth, with no keyswitch. |
| Strum chords | When on, the hand crosses the strings of a chord one after another: a plectrum or a thumb sweeps them, fingers pluck them nearly together. When off, every string of a chord starts at once. |
| Pick position | How far from the bridge the string is struck, from 20 to 200 mm. Near the bridge is thin and bright, near the neck full and round. Tapping hides it: the finger strikes the string at the note's own fret. |
| Strings ring | How long a string sounds once its note has ended. Until the next note: until a note a step away, or one that moves the hand up or down the neck, starts; the strings of a broken chord ring together. Until played again: until the same string is played. As long as written: the string stops where its note ends. |
| Position | The fret the fretting hand stays at for the notes written by hand, from 0 to 12. The chords that the playing style shapes have their own Chord position. |
| Bend amount | How far a bent note rises, from 0 to 300 cents: 100 is a half step, 200 a whole step (where it starts) and 300 a step and a half. A Mod Matrix route to Osc / Bend amount moves it. |
| Bend time | How long a bent note takes to reach the top of its bend. A Mod Matrix route to Osc / Bend time moves it. |
| Ring time | Shown at Until the next note: a string rings until a later note stops it. When no key is down any more, the hand comes to rest on the strings and they die away under it, the high strings first. The open lowest string is heard for this time, from 150 to 5000 ms, to a hundredth of its level. |
| Pick noise | Shown with Plectrum: how loud the pick scrapes the string just before each note. A Mod Matrix route to Osc / Pick noise moves it. |

#### Playing style

The columns to the right of these, Playing style, Style: Chords and Style:
Strokes, are how the track plays what is written in its patterns. Where the
window is too narrow for all of them, move right through the columns to reach
them. They are the settings of the track's
[Accompaniment](../../generators/ACCOMPANIMENT.md), which is always on for a
Guitar: change them here or on the track's Accompaniment tab.

A new Guitar's Preset is as written: tunes and chords sound as they are in the
pattern. Choose another, such as folk strum, travis pick or gallop, and each
chord is fingered and played in that style's rhythm, while the single notes
between the chords still sound where they are written. Notes from a MIDI
keyboard sound as you play them, whatever the style is.

## Techniques

A step's Keyswitch row chooses how the Guitar plays its note. The Guitar's
[Keyswitch Map](../../INSTRUMENTS.md#keyswitch-map) names its ten slots, on
MIDI notes 0 to 9: Palm mute, Legato, Bend, Vibrato, Dead note, Harmonic,
Squeal, Tap, Bar vibrato and Bar dip. A step can choose several at once.

| Slot | What the note does |
| --- | --- |
| Palm mute | Starts as loud as an open note and turns dark at once, shorter and darker as Palm mute depth rises. |
| Legato | Not picked: played on the string of the note before while that string still sounds. Up the neck it is a hammer-on, the string going on at its new pitch; down it is a pull-off, the finger plucking the string lightly as it leaves its fret. After a rest, the note is picked. |
| Bend | Rises by Bend amount over Bend time and stays there. A bent note is never played on an open string. |
| Vibrato | From about 0.15 s into the note, a fretting finger's vibrato: up to 30 cents above the note and back, five and a half times a second, never below it. |
| Dead note | The fretting hand lies on the string: the pick's click and thump, and no pitch, gone within a tenth of a second. |
| Harmonic | A natural harmonic at the written pitch: the open string that sounds it, a finger touching the string lightly over the twelfth, seventh, fifth or fourth fret as it is picked, for a pure, bell-like note. A pitch no open string sounds this way is played as a plain note. |
| Squeal | A pinched harmonic at the written pitch: the note is fretted two octaves lower and the picking hand's thumb brushes the string as it picks, so that it squeals two octaves above its fret. Where no string reaches two octaves lower, it is a plain note. |
| Tap | Tapped by the picking hand: the finger drives the string onto its fret, with no pick, a softer start than a picked note. A tapped note is never on an open string. A tapped note lower than the one that still sounds on its string is that finger letting the string go; a Legato note after a tapped one pulls off from it, with a light pluck. |
| Bar vibrato | From about 0.15 s into the note, the vibrato bar's vibrato: 25 cents below and above the note, six times a second. |
| Bar dip | The vibrato bar dips the note a half step and brings it back, over a quarter of a second from just after the pick. |

## Where each note is played

The hand at Position reaches four frets past it. Each hand-written note goes on
the string that reaches it from there, the lower fret winning where two
strings do. Position is also a choice of tone: at 0 the notes use the open
strings and the low frets, and sound bright; at 5 to 7 they move to thicker
strings higher up, and sound round; at 9 to 12 they sound like a high lead.

Notes that start together, as a chord, each get a string of their own, in a
shape one hand can fret at Position. At 0, C major is the open chord every
guitarist knows; at 5, C major, D minor and E major in close position are one
shape moved up the neck, on the same strings. A note played while others still
sound goes on a free string near them, and where none is free it plays one of
their strings again. A note that a
glide runs into stays on the string the glide comes from, and while that string
still sounds the finger slides there, unpicked, fret by fret, over a sixteenth
at the song's tempo. A Legato note also stays on the string of the note before.

With Tapping, both hands play the neck. A fast figure that leaps, a third or
more from note to note, is on one string up to its seventeenth fret, each note
ending as the next one starts; a scale crosses the strings as a picked one
does; and notes that sound together get a string each, up and down the whole
neck. From a keyboard, a key pressed while another is down gets a string of its
own. Every tapped note stops the strings whose notes have ended, whatever
Strings ring says.

Every pass of a clip plays its notes on the same strings, from any bar the
song is played from and in the WAV export. When you stop the song, its strings
stop; when it plays to its end, the last notes die away as Strings ring and
Ring time say.

A [playing style](#playing-style) that shapes chords chooses the string and
fret of each of their notes with its own Chord position and Capo, in the
Guitar's Tuning. Its mute and muted bass strokes are palm-muted on the Guitar:
dark from just after the attack, and shorter and darker as Palm mute depth
rises.

A new Guitar instrument starts with no filter and with its envelopes at (none),
since its strings die away by themselves.

## Strums and strokes

With Strum chords on, a plectrum crosses the strings of a chord one after
another, from the lowest on a downstroke and from the highest on an upstroke.
In a fast line the strokes alternate: down on each beat, up between the beats.
Notes a dotted eighth or more apart are all downstrokes.

Keys you press together on a MIDI keyboard are one chord, whichever key lands
first: the Guitar puts each of them on its string and strums them. Keys played
one after another in quick time are picked down and up.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers the electric guitar's presets,
each named starting "Electric: ": Neck single coil, Neck + middle single
coils, Bridge single coil, hard pick, Neck two coils, tone 70%, Hollow body,
flat-wound, Middle single coil, fingerstyle, Bridge two coils, tapped, Middle +
bridge single coils, Neck two coils, tone 20%, Bridge two coils, deep mute,
Bridge, light strings, Wide coil, heavy strings, and Neck single coil,
fingerstyle. The bass's presets, each named starting "Bass: ", are Round wound
fingerstyle, Flat wound fingerstyle, Plectrum, Plectrum palm muted, Slap,
Muted thumb, Fretless, Fretless, singing, and 5-string fingerstyle.

## Bass mode

Choose Mode Bass for an electric bass: wound strings on a long neck, heard
through a split pickup, its low half under the lower strings. For a line of
short notes with rests that are silent, choose As long as written under Strings
ring. The settings it shares with the guitar (Tone on Hardware; Hardness, Palm
mute depth, Always palm mute, Strum chords, Pick position, Strings ring,
Position, Bend amount, Bend time and Pick noise on Style) work as above. These
are its own, Played with and Ring time on Style and the others on Hardware:

| Setting | What it does |
| --- | --- |
| Played with | Fingerstyle, Plectrum, Slap or Muted thumb. Fingerstyle is round; a plectrum has a sharper start; Slap strikes the lower strings with the thumb and pops the higher strings with a finger, both near the end of the neck, so that the strings buzz on the frets; Muted thumb is short and dark, the palm resting on the strings by the bridge, as deep as Palm mute depth. |
| String set | Round wound or Flat wound. Flat wound strings are darker and their highs die sooner. |
| Ring time | As the guitar's, from 500 to 5000 ms, starting at 750 ms. It begins at 500 because a bass's low E is still heard for half a second after a hand comes down on it at once. For a note that ends with its key, choose As long as written in Strings ring. |
| Fretless | When on, the bass has no frets: the fingertip stops each string, a note slides into the note a glide runs into on the same string, unplucked, over a sixteenth at the song's tempo, and a note held past three tenths of a second gains a vibrato of about ten cents each way, five times a second. An open string sounds as on a fretted bass. |
| Mwah | Shown with Fretless: how much each stopped string touches the fingerboard in front of the fingertip. At 0 the fingertip alone; at its start, 35%, a light rub after each pluck; higher, more of the fingerboard's buzz. |
| Tuning | 4-string (E A D G), 4-string drop D (D A D G), 4-string half step down (Eb Ab Db Gb) or 5-string (B E A D G). The number of strings follows the tuning: a five-string bass plays its low B on its fifth string. |

The bass plays from its lowest open string, E0 on a four-string bass, Eb0 half
a step down, D0 with drop D and B-1 on a five-string bass, to the twenty-second
fret of its highest string, F3, or E3 half a step down. The ten keyswitches on
MIDI notes 0 to 9 are the guitar's, except that the slots of Squeal and Bar dip
are Slap and Pop on a bass: a note marked Slap is slapped with the thumb and a
note marked Pop is popped with a finger, whatever Played with says. The
Keyswitch Map names them so on a bass's track.

> [!TIP]
> Write bass lines by hand, or choose keys/band as the Mode under
> [Playing style](#playing-style) and a bass's
> [Style](../../generators/ACCOMPANIMENT.md#keysband-styles), such as walking
> bass: the bass places every note on its own strings either way.
