# MechaDrum

MechaDrum is a drum machine of eight drums, several of them in more than one
version. On a Drum (Single Voice) track it is MechaDrum (Voice), one drum that
the pattern's notes tune. On a Kit track it is MechaDrum (Kit), twelve drums at
once.

## MechaDrum Voice

![The Oscillators tab of MechaDrum](../../screenshots/synth_mechadrum.svg)

| Setting | What it does |
| --- | --- |
| Machine | Which drum it is |
| Model | Which version of the drum it is, if it has several |
| Pitch, Decay, Color, Shape, Sweep | Change the drum, as listed below |
| Overlap | Lets a hit ring over the next one. By default, each hit stops the last. |
| Choke | Drums in the same group stop each other, as a closed hat stops an open one |

The note tunes the drum, with middle C as its own pitch. Harder hits are
brighter.

## MechaDrum Kit

The Oscillators tab lists the kit's twelve voices. Move along the list to see a
voice's settings beside it. `ENTER` renames the voice, and `Bksp` gives it back
its own name. The names are the rows of a [Kit pattern](../../PATTERNS.md#kit-grid).

By default, the voices are Kick, Kick 2, Snare, Karplus, Low tom, Mid tom, High
tom, Closed hat, Open hat, Rim, Clap and Cowbell. Any voice can be changed to
any machine.

Each voice has the Machine, the Model and the five gauges above, and these:

| Setting | What it does |
| --- | --- |
| Level | How loud the voice is, from 0% to 100%. By default the kick is at 100% and the others are balanced against it. |
| Pan | Where the voice is between the speakers, from -50 at the left to +50 at the right. By default the low tom is at -20, the high tom is at +20 and the others are in the center. |
| Choke | Voices in the same group stop each other. By default the two hats are in group 1. Drums of other tracks in the group are stopped also. |
| Overlap | Lets a hit ring over the next one of the same voice |
| Note | The MIDI note that plays the voice. By default it is General MIDI's note for the drum. Exports use it. |

The effects play on the whole kit, and Volume on the Amp tab sets how loud the
whole kit is. The envelopes and the filter do nothing on a kit.

## Machines

| Machine | Model | What it is | Color | Shape | Sweep |
| --- | --- | --- | --- | --- | --- |
| Kick | Sine | A deep kick. A long Decay with the others at 0 is a pure sine. | Adds a click | Adds punch | How far the pitch falls |
| Kick | Hard | A clipped kick with a click | Adds a click and noise | How long it stays full | How far the pitch falls |
| Kick | Held | A kick that stays flat, then stops | Adds a click and noise | How long it stays flat | How long the pitch takes to fall |
| Kick | Morph | A kick with a wide pitch sweep | From sine to nearly square | Changes how it dies away, then adds drive | How far the pitch falls |
| Snare | Classic | Two tones and noise | Brightens the noise | From tones to noise | Raises the pitch at the start |
| Snare | Gated | A snare whose noise holds, then stops | Brightens the noise | From tones to noise | Bends the tones |
| Clap | Loose | Several bursts of noise and a tail | How many bursts, and how close | Raises the tail | Raises the pitch |
| Clap | Even | Four evenly spaced bursts | How far apart they are | Raises the tail | Raises the pitch of hard hits |
| Rim | Plain | Two clashing tones and a click | From the low tone to the high one | Adds drive | Drops the pitch |
| Rim | Clipped | Three tones clipped into a crack | Raises the upper two | Adds drive | Drops the pitch |
| Tom | Skin | A drum head | How hard the mallet is | Where it is struck, from center to edge | Bends the pitch of hard hits |
| Tom | Triangle | Three tones, the lowest swelling in | Adds noise | Makes the start squarer | How far the pitch falls |
| Hats | | Six clashing squares with noise | From noise to metal | Narrows the sound | Lowers the pitch |
| Cowbell | | Two squares | Adds drive and darkens it | How much rings on after the hit | Bends the pitch at the start |
| Karplus | | A plucked string that becomes a drum | Brightens it | From string to drum | Drops the pitch at the start |
