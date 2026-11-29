# Synth

The demo songs played wholly on llamatron's built-in synths, with no
FluidSynth and no DAW. Each is described below, with the features it uses;
[About Demos](../DEMOS.md) lists every demo.

- [Acid House](#acid_rain): `acid_rain.yml`
- [8-Bit Game Theme](#duck_blur): `duck_blur.yml`
- [Chip Adventure Theme](#cartridge_quest): `cartridge_quest.yml`
- [Chip Funk](#side_pocket): `side_pocket.yml`
- [Drum Machine Jam](#machine_room): `machine_room.yml`

<a id="acid_rain"></a>
## Acid House: `acid_rain.yml`

Acid house in A minor at 126 beats a minute, every part on the built-in
synths, written to show [Oh3](../synths/engines/OH3.md). The squelch
is Oh3's saw through its Diode filter, deep and resonant, its Acid gate
set to Modded so that a run of accents climbs higher. The lead is Oh3's
square two octaves over it, and an octave higher still at the peak, to show
the instrument's whole range. MechaDrum plays the synth kick, snare, hats and
cowbell.

The squelch hardly changes its notes; what moves is its marks, and they are
rare: two accents a bar, off the beat and after a rest, and one slide a bar
into the octave jump. Every second bar moves its accents and adds a slide, and
the last bar of each eight climbs through three accents, the turnaround. The
lead is a two-bar call and answer whose long note is its peak. The intro is
two bars, the second drop lifts everything a fourth, and the peak takes the
lead an octave up.

[`examples/synth/acid_rain.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/acid_rain.yml)
· A minor · 126 BPM · 2:16 · 9 scenes · 6 tracks

| accents | slides | built-in synths |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md) | [✓](../PATTERNS.md) | [✓](../SYNTHS.md) |

<a id="duck_blur"></a>
## 8-Bit Game Theme: `duck_blur.yml`

A bright, fast 8-bit game theme, as a console of the eighties played it, every
part on the built-in synths: a square lead with a little vibrato, a
two-oscillator chord stab, a triangle bass bouncing octaves, and MechaDrum's
kick, snare and hats. The verse's busy patter of repeated notes is answered by
short tags; the lift climbs in two parallel lines while its snare rolls into
the chorus; and the chorus opens each half with two punchy notes and a high
answer before a long running line, over the borrowed chords bVI and bVII
rising to I. A stuttering bridge of calls and answers comes before the last
two choruses. The chords of every scene come from the
[Chords](../generators/CHORDS.md) generator on the chords and bass tracks.

[`examples/synth/duck_blur.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/duck_blur.yml)
· G major · 156 BPM · 1:57 · 11 scenes · 6 tracks

| progressions | built-in synths |
| :---: | :---: |
| [✓](../generators/CHORDS.md) | [✓](../INSTRUMENTS.md) |

<a id="cartridge_quest"></a>
## Chip Adventure Theme: `cartridge_quest.yml`

A home-computer adventure theme in D minor at 150 beats a minute, every sound
on the [SID](../synths/engines/SID.md) engine, as one sound chip of the 1980s
played it. The lead is a pulse wave whose width an LFO sweeps slowly through
the Mod Matrix, with a second LFO adding vibrato. The arpeggio plays each
chord as a single note, and the oscillator's Arpeggio steps it through root,
fifth and octave fifty times a second, the chip composer's way of sounding a
chord on one voice. A triangle plays the bass, the chip's noise wave the snare
and hats, a triangle with a falling pitch the kick, and a ring-modulated
triangle is a bell that answers the lead.

The verse and the chorus differ in every way a chip can make them differ. The
verse sits low, on a two-bar motif stated four times with its ending changed,
its chords two bars each, with no snare, a dark arpeggio and soft notes. The
pre-chorus climbs a step a bar while a noise roll speeds up. The chorus jumps
an octave to its hook, a chord a bar, a backbeat, a bright arpeggio and loud
notes. The [Phrasing](../generators/PHRASING.md) generator shapes the lead's
lines, each growing toward its long note and breathing after it.

[`examples/synth/cartridge_quest.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/cartridge_quest.yml)
· D minor · 150 BPM · 1:37 · 11 scenes · 7 tracks

| arpeggio | mod matrix | built-in synths |
| :---: | :---: | :---: |
| [✓](../synths/engines/SID.md) | [✓](../synths/MOD_MATRIX.md) | [✓](../SYNTHS.md) |

<a id="side_pocket"></a>
## Chip Funk: `side_pocket.yml`

Chip funk in E dorian at 104 beats a minute, every sound on the
[Pocket](../synths/engines/POCKET.md) engine, a handheld game console's sound
chip. Funk is in what is left out: everyone hits the one hard, every part is
short and mostly rests, each fitting into the others' holes, and the
sixteenths swing only lightly. The snare's backbeat is answered by ghost
notes, the bass plays short notes around rests, and the two pulse channels
play the chords as stabs of two guide tones, mostly ghosts. It also shows the
Mod Matrix's MIDI CC sources: a CC row sent as CC 74 rides the stabs' cutoff
through every beat, a wah, opens the bass's filter over the groove, and in
the solo CC 1, the mod wheel, brings vibrato in late on each held note of the
hook's pulse channel.

[`examples/synth/side_pocket.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/side_pocket.yml)
· E dorian · 104 BPM · 1:49 · 8 scenes · 7 tracks

| CC rows | mod matrix | built-in synths |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md) | [✓](../synths/MOD_MATRIX.md) | [✓](../SYNTHS.md) |

<a id="machine_room"></a>
## Drum Machine Jam: `machine_room.yml`

A drum machine jam at 122 beats a minute on
[MechaDrum](../synths/engines/MECHADRUM.md), the built-in drum machine, each
of its ten machines heard, with no lead and no chords: the groove is the
music. The sixteenths swing a little, so the hats, the rim and the snare's
ghost notes shuffle while the kick stays on the beat. The kick is loudest on
the one, with a Hard Kick layered under it, the snare answers its backbeat
with ghost notes, the rim plays a clave over two bars and the Karplus Drum a
conga part on the root and the fifth. The closed and open hats are one
machine in one choke group, so each closed hit cuts the open one short. The
Acoustic Tom fills only the last bar of each eight, and the drop swaps the
kick for the Hard Kick's broken electro pattern.

[`examples/synth/machine_room.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/machine_room.yml)
· C minor · 122 BPM · 1:39 · 8 scenes · 12 tracks

| drum machines | choke groups | built-in synths |
| :---: | :---: | :---: |
| [✓](../synths/engines/MECHADRUM.md) | [✓](../INSTRUMENTS.md) | [✓](../SYNTHS.md) |
