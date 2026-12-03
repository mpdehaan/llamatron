# MechaDrum

MechaDrum is a drum machine of eight drums, several of them in more than one
version. Drum (Single Voice) tracks can choose it as MechaDrum (Voice).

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
