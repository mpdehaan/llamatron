# Effects

An instrument has four effect slots, the tiles FX 1 to FX 4, applied in order
from FX 1 to FX 4 to the whole instrument. Most effects have a Mix,
which sets how much of the effect is heard. An effect chosen in a slot starts
at its own Mix, whatever the effect before it was set to: Drive chosen after a
Reverb 1 at 30% starts at 100%. Every slot is empty by default,
except on [Stringy](oscillators/STRINGY.md), which starts with a Chorus in FX 1.
Each also has Bypass, its last setting. When Bypass is on, the sound
passes through to the next effect unchanged. It is off by default. Switching
Bypass while the music plays fades the effect out or in over a few
milliseconds, so the switch never clicks. The [mixers](../MIXERS.md) and
FluidSynth instruments have the same effect slots and Bypass.

![FX 1 of an instrument](../screenshots/instrument_fx.png)

## Moving Effects

On an instrument's page and on a mixer's, each slot is a tile, FX 1 to FX 4. A
click on the name at the tile's right, (empty) at first, chooses the effect. Drag a slot's tile onto another slot to move
its effect there, with all its settings and its Bypass. The two slots swap
places, so an effect dropped on a slot that has one trades places with it. Mod
Matrix routes to the moved effect go with it. While the music plays, the
effects fade out, change places and fade back in, without a click. `Ctrl+Z`
undoes the move. An empty slot does not drag.

## Amplifier

A guitar amplifier with its speaker cabinet and a microphone, for a guitar, an
organ or a synth.

See [Amplifier](effects/AMPLIFIER.md).

## Bitcrush

Makes a sound lo-fi.

See [Bitcrush](effects/BITCRUSH.md).

## Chorus

Thickens a sound with copies whose delays sway.

See [Chorus](effects/CHORUS.md).

## Cut Filter

Takes away rumble under the music and treble over it, with no color of its
own. By default the LOW CUT is at 20 Hz and the HIGH CUT at 20 kHz, so only
what lies outside hearing goes.

See [Cut Filter](effects/CUT_FILTER.md).

## Drive

Distorts the sound.

See [Drive](effects/DRIVE.md).

## MultiTap

A delay with four echoes, or taps, each with its own time and level. By
default they are on 1/8, 1/4, 1/4d and 1/2.

See [MultiTap](effects/MULTITAP.md).

## Plugin (VST3)

Plays the slot through a VST3 effect installed on the computer, in the slot's
place in the chain, macOS only. It is offered in every effect slot: an
instrument's FX tiles, whatever its Engine, and a mixer's.

| Setting | What it does |
| --- | --- |
| Plugin | Which VST3 effect plays. `ENTER` opens a picker of every plugin in `/Library/Audio/Plug-Ins/VST3` and `~/Library/Audio/Plug-Ins/VST3`, by its folder's name, in order by name; typing narrows it. A plugin known to be a synth is left out. A plugin the set names that this computer does not have shows as "Surge XT Effects (not installed)". |
| Open | Under the Plugin field, inside the slot. Opens the plugin's own window, titled with the track's or the mixer's name and the plugin's, such as "bass: Surge XT Effects". It can be pressed once the plugin has loaded. `Down` from the Plugin field goes to it, and `ENTER` or a click presses it. |
| Mix | Starts at 100%, since most effect plugins have a mix of their own. 0% is the dry sound. |

After you pick a plugin, the Plugin field and the middle of the slot's FX tile
show its name. While the plugin loads, a mark turns inside Open, and the slot
plays through its old effect. You can pick another plugin meanwhile. Once the
plugin has loaded, the slot plays through it and the plugin's own window opens;
Undo takes the pick back. A synth picked here is refused on the status line, as
"Effect requires an effect plugin (Surge XT is a synth)", and the Plugin field
goes back to what it was. A plugin built only for Intel Macs needs Rosetta, as a
[plugin instrument](../INSTRUMENTS.md#plugin-instruments) does. Changes made in
the plugin's window are saved with the set, as for a plugin instrument, and Undo
and Redo do not change them. A plugin effect's own delay is made up for
automatically, so every track plays in time with the others, live, while
Listen plays and in a WAV export. If the plugin stops working, what passes
through it falls silent and the status line says so, as "Plugin stopped (Surge
XT Effects on bass)". A WAV export has the plugin's sound; a MIDI file and a Live
set have the notes only, as with every effect.

## Program EQ

A passive program equalizer, for broad and musical tone shaping of a bass,
a drum mixer or a whole mix. Its knobs run from 0% to 100%. By default
every Boost and Atten is 0, so the sound does not change. A make-up stage
after the equalizer adds a gentle color. Boosting makes the sound louder, and
cutting makes it quieter.

See [Program EQ](effects/PROGRAM_EQ.md).

## Reverb 1

Halls, rooms and plates with a dark, slightly grainy tail. It makes the
instrument stereo.

See [Reverb 1](effects/REVERB1.md).

## Reverb 2

A dense, smooth room or plate. It makes the instrument stereo.

See [Reverb 2](effects/REVERB2.md).

## Rotary

A rotating speaker cabinet, with a horn for the treble and a drum for the
bass. It makes the instrument stereo. The rotors speed up and slow down as
heavy machines do, the horn quickly and the drum slowly, and a stopped horn
comes to rest facing forward. Each instrument's cabinet turns a little
differently.

See [Rotary](effects/ROTARY.md).

## Shelf EQ

Lifts or cuts the bass and the treble, each from a frequency of its own. By
default it is the classic hi-fi tone control, at 100 Hz and 10 kHz.

See [Shelf EQ](effects/SHELF_EQ.md).

## Tape

A reel-to-reel tape machine.

See [Tape](effects/TAPE.md).

## Texture Space

An enormous space, far larger than any room, whose tail can last for
minutes, swell up before it falls, climb in octaves, or hold still. It makes
the instrument stereo.

See [Texture Space](effects/TEXTURE_SPACE.md).

## Tilt EQ

Tips the whole sound around a center, the Pivot. Turned up, it lifts the
treble and lowers the bass by the same amount, so the sound gets brighter.
Turned down, it gets darker and fuller.

See [Tilt EQ](effects/TILT_EQ.md).

## Wow & Flutter

Bends the pitch as an unsteady tape machine does.

See [Wow & Flutter](effects/WOW_FLUTTER.md).
