# Mixers

A song's built-in synths, FluidSynth instruments and plugin instruments play
through four submixers into a master mixer.
Grouping instruments lets one setting color them together, such as drums
sharing a reverb or a bass and a lead driven through the same Character.

Click the sidebar's Mixers tag, or press `Ctrl+M`, for the mixers. The sidebar
lists the submixers, Mixer 1 to Mixer 4, and the Master. A click on one opens
its page. Each instrument chooses its submixer with Mixer No. on its Output
tile. By default, every instrument plays into Mixer 1. The four submixers feed
the Master.

A mixer's page shows five tiles in one row, FX 1 to FX 4 and Output, as the
last row of an instrument's page does. The page opens on Output. A click on a
tile opens its settings under the tiles.

Click Play in the top bar to start the song from its first scene and hear each
change as it is made. The mixer stays open.

## Output

![The Output of Mixer 1](screenshots/mixers.png)

The picture on the Output tile shows how loud the mixer is from low sounds to
high ones while something plays through it, after its effects and its Volume.
After that it shows a pale outline of what the mixer last played. A muted mixer
shows nothing.

The name at the right of the Output tile is the mixer's Character, the circuit
that everything in the mixer passes through: Clean, Transistor or OTA. The
default is Clean. Click it to choose another. See [Amp](synths/AMP.md).

| Setting | What it does |
| --- | --- |
| Volume | How loud the mixer passes what reaches it, from 0% to 100%. The default is 100%. |
| Drive, Amount | The chosen Character's own settings: Drive for Transistor and OTA, and Amount for Clean. |
| Mute | Silences everything that plays into the submixer, whatever its Volume. It is off by default. The Master has no Mute. |
| Plays | The tracks whose instruments play into the submixer, three by name and a count of the rest. The Master has no Plays. |

## Effects

![FX 1 of Mixer 1](screenshots/mixer_fx.png)

FX 1 to FX 4 are four effect slots, as an instrument has. A slot dragged onto
another swaps places with it. A slot can play a VST3 effect, whose name is then
in the middle of its tile, with Open under its Plugin field: every track sent
to the mixer is heard through it. See [Effects](synths/EFFECTS.md) and
[Plugin (VST3)](synths/EFFECTS.md#plugin-vst3).

## What Mixers Play

Each song has its own mixers. Nothing in a mixer moves with the Mod Matrix. MIDI
instruments play on their own devices and are not mixed, except a device with an
[audio input](HARDWARE_SYNTHS.md). FluidSynth plays dry,
with no reverb or chorus of its own, into its mixer as a built-in synth does.
