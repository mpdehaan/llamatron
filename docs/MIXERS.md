# Mixers

A song's built-in synths and FluidSynth instruments play through four
submixers into a master mixer.
Grouping instruments lets one setting color them together, such as drums
sharing a reverb or a bass and a lead driven through the same Character.

Click the third sidebar mode, or press `Ctrl+M`, for the mixers. The page has
a tab for each submixer, Mixer 1 to Mixer 4, and one for the Master, and the
sidebar lists them also. Each instrument chooses its submixer with Mixer No.
on its Output tile. By default, every instrument plays into Mixer 1. The
four submixers feed the Master.

Click Play in the top bar to start the song from its first scene and hear each
change as it is made. The mixer stays open.

![Mixer 1's tab of the mixers](screenshots/mixers.png)

![The Master's tab of the mixers](screenshots/mixer_master.png)

| Setting | What it does |
| --- | --- |
| Volume | How loud the mixer passes what reaches it, from 0% to 100%. The default is 100%. |
| Mute | Silences everything that plays into the submixer, whatever its Volume. It is off by default. The Master has no Mute. |
| Character | The circuit that everything in the mixer passes through: Clean, Transistor or OTA. The default is Clean. See [Amp](synths/AMP.md). |
| Drive, Amount | The chosen Character's own settings: Drive for Transistor and OTA, and Amount for Clean. |
| Plays | The tracks whose instruments play into the submixer, three by name and a count of the rest. The Master has no Plays. |
| FX 1 to FX 4 | Four effect slots in one row, as an instrument has. A slot dragged onto another swaps places with it. A slot can play a VST3 effect, with Open under its Plugin field: every track sent to the mixer is heard through it. See [Effects](synths/EFFECTS.md) and [Plugin (VST3)](synths/EFFECTS.md#plugin-vst3). |

Each song has its own mixers. Nothing in a mixer moves with the Mod Matrix. MIDI
instruments play on their own devices and are not mixed, except a device with an
[audio input](HARDWARE_SYNTHS.md). FluidSynth plays dry,
with no reverb or chorus of its own, into its mixer as a built-in synth does.
