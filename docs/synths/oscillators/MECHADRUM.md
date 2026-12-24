# MechaDrum

MechaDrum is a drum machine of eight drums, several of them in more than one
version. On a drum voice track it is MechaDrum (Voice), one drum that the
pattern's notes tune. On a drum kit track it is MechaDrum (Kit), twelve drums
at once.

## MechaDrum Voice

![MechaDrum (Voice) on a drum voice track's Oscillators tile, playing the Kick](../../screenshots/drum_mechadrum.png)

| Setting | What it does |
| --- | --- |
| Machine | Which drum it is |
| Model | Which version of the drum it is, if it has several |
| Pitch, Decay, Color, Shape, Sweep | Change the drum, as listed below |
| Overlap | Lets a hit ring over the next one. By default, each hit stops the last. |
| Choke | "none", or "group 1" to "group 16", chosen from its picker. Drums in the same group stop each other, as a closed hat stops an open one. It is "none" by default. |

The note tunes the drum, with middle C as its own pitch. Harder hits are
brighter.

## MechaDrum Kit

![A MechaDrum kit, with the hit of each of its drums](../../screenshots/kit_oscillators.png)

One tile shows the hits of the kit's twelve voices, each with its name and as
high as its Level, all on one scale of time. Choose a hit to see that voice's
settings under the tiles, with its hit drawn large, and press `L` to hear it
once. Name is the first setting: `ENTER` types another
name, and `Bksp` gives back the drum's own.
The names are the rows of a [drum kit pattern](../../PATTERNS.md#kit-grid).

By default, the voices are Kick, Kick 2, Snare, Karplus, Low tom, Mid tom, High
tom, Closed hat, Open hat, Rim, Clap and Cowbell. Any voice can be changed to
any machine.

Each voice has the Machine, the Model and the five gauges above, and these:

| Setting | What it does |
| --- | --- |
| Level | How loud the voice is, from 0% to 100%. By default the kick is at 100% and the others are balanced against it. |
| Pan | Where the voice is between the speakers, from -50 at the left to +50 at the right. By default the low tom is at -20, the high tom is at +20 and the others are in the center. |
| Choke | "none", or "group 1" to "group 16". Voices in the same group stop each other. By default the two hats are in "group 1" and the others "none". Drums of other tracks in the group are stopped also. |
| Overlap | Lets a hit ring over the next one of the same voice |
| Note | The MIDI note that plays the voice. By default it is General MIDI's note for the drum. Exports use it. |

A kit plays through one filter, the Amp and the effects, all acting on the
whole kit. By default the Filter slot is empty. Choose a filter on the Filter
tile to darken or sweep every drum at once, moved by a modulator or the Mod
Matrix. The filter does not follow the notes of the drums, so Key track does
nothing. Volume on the Output tile sets how loud the whole kit is, and the Amp's
character colors it. A kit has no envelopes.

A single drum plays each hit through its own envelopes and filter, as a synth
voice does. Env 1 shapes the hit's level on top of its own decay, and Env 2
sweeps the filter through Env amount. By default the envelope slots and the
Filter slot are empty, so a hit plays exactly as its machine makes it.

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

Each machine below is shown on a drum voice track's Oscillators tile. The Kick
is shown under [MechaDrum Voice](#mechadrum-voice). Hats, Cowbell and Karplus
have no Model.

![MechaDrum (Voice) with Machine set to Clap](../../screenshots/drum_machine_clap.png)

![MechaDrum (Voice) with Machine set to Cowbell](../../screenshots/drum_machine_cowbell.png)

![MechaDrum (Voice) with Machine set to Hats](../../screenshots/drum_machine_hats.png)

![MechaDrum (Voice) with Machine set to Karplus](../../screenshots/drum_machine_karplus.png)

![MechaDrum (Voice) with Machine set to Rim](../../screenshots/drum_machine_rim.png)

![MechaDrum (Voice) with Machine set to Snare](../../screenshots/drum_machine_snare.png)

![MechaDrum (Voice) with Machine set to Tom](../../screenshots/drum_machine_tom.png)

## Presets

On a drum voice track, [Preset](../../INSTRUMENTS.md#presets) offers
these drums:

| Drum | Presets |
| --- | --- |
| Kick | Kick, Hard kick, Long kick, Short kick, Click kick, Gated kick, Sweep kick, Driven kick |
| Snare | Snare, Gated snare, Tight snare, Noise snare, Low snare, Long gated snare |
| Closed hat | Closed hat, Tick hat |
| Open hat | Open hat, Long open hat, Low open hat |
| Clap | Clap, Even clap, Tight clap, Long clap |
| Tom | Tom, Synth tom, Hard tom |
| Rim | Rim, Hard rim, Low rim, High rim |
| Cowbell | Cowbell, Short cowbell |
| Karplus | Karplus, Karplus string |

On a drum kit track, it offers Kit, House kit, Techno kit, Electro kit, Hip
hop kit, Pop kit, Soft kit and Glitch kit.
