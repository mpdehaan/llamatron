# Synth

These songs play entirely on the built-in synths. [About Demos](../DEMOS.md)
lists the other demos.

- [Acid House](#acid_rain): `acid_rain.yml`
- [8-Bit Game Theme](#duck_blur): `duck_blur.yml`
- [Chip Adventure Theme](#cartridge_quest): `cartridge_quest.yml`
- [Chip Funk](#side_pocket): `side_pocket.yml`
- [Drum Machine Jam](#machine_room): `machine_room.yml`

<a id="acid_rain"></a>
## Acid House: `acid_rain.yml`

Acid house in A minor that shows [Oh3](../synths/engines/OH3.md), the acid bass.
The bass is a resonant saw with its Acid gate set to Modded, so that accents in
a row climb. The lead is an Oh3 square two octaves higher. MechaDrum, the drum
machine, plays the kick, snare, hats and cowbell.

The bass's notes hardly change. Accents and slides make its movement, with two
accents and one slide in most bars. The last bar of each eight has three
accents. The second drop is a fourth higher, and the lead goes up an octave at
the peak.

[`examples/synth/acid_rain.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/acid_rain.yml)
· A minor · 126 BPM · 2:16 · 9 scenes · 6 tracks

| accents | slides | built-in synths |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md) | [✓](../PATTERNS.md) | [✓](../SYNTHS.md) |

<a id="duck_blur"></a>
## 8-Bit Game Theme: `duck_blur.yml`

A bright, fast 8-bit game theme with a square lead, chord stabs, a triangle
bass in octaves and MechaDrum, the drum machine, as a kit on one track. A busy
verse leads to a climbing pre-chorus with a snare roll. The chorus is over bVI,
bVII and I, and a stuttering bridge comes before the last two. The
[Chords](../generators/CHORDS.md) generator moves the chords and the bass.

[`examples/synth/duck_blur.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/duck_blur.yml)
· G major · 156 BPM · 1:57 · 11 scenes · 4 tracks

| progressions | built-in synths |
| :---: | :---: |
| [✓](../generators/CHORDS.md) | [✓](../INSTRUMENTS.md) |

<a id="cartridge_quest"></a>
## Chip Adventure Theme: `cartridge_quest.yml`

A home-computer adventure theme in D minor, with every sound on
[SID](../synths/engines/SID.md), the 8-bit chip. In the Mod Matrix, one LFO
sweeps the lead's pulse width and another adds vibrato. SID's Arpeggio turns
single notes into chords. Triangles play the bass and the kick, noise plays the
snare and hats, and Ring makes a bell that answers the lead.

The verse is low and soft with no snare. The pre-chorus climbs while a noise
roll speeds up. The chorus is an octave higher, louder and brighter. The
[Phrasing](../generators/PHRASING.md) generator shapes the lead's lines.

[`examples/synth/cartridge_quest.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/cartridge_quest.yml)
· D minor · 150 BPM · 1:37 · 11 scenes · 7 tracks

| arpeggio | mod matrix | built-in synths |
| :---: | :---: | :---: |
| [✓](../synths/engines/SID.md) | [✓](../synths/MOD_MATRIX.md) | [✓](../SYNTHS.md) |

<a id="side_pocket"></a>
## Chip Funk: `side_pocket.yml`

Chip funk in E dorian, with every sound on
[Pocket](../synths/engines/POCKET.md), the 4-bit chip. The parts are short, with
many rests, ghost notes and a light swing. It also shows MIDI CC sources in the
Mod Matrix. A CC 74 row makes a wah on the stabs and opens the bass's filter. In
the solo, CC 1 adds late vibrato to long notes.

[`examples/synth/side_pocket.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/side_pocket.yml)
· E dorian · 104 BPM · 1:49 · 8 scenes · 7 tracks

| CC rows | mod matrix | built-in synths |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md) | [✓](../synths/MOD_MATRIX.md) | [✓](../SYNTHS.md) |

<a id="machine_room"></a>
## Drum Machine Jam: `machine_room.yml`

A jam with ten drums of [MechaDrum](../synths/engines/MECHADRUM.md), the drum
machine, and no lead or chords. The sixteenths swing a little. A Hard kick
doubles the kick on the one, the rim plays a clave, and the Karplus plays
a conga part. The hats share a choke group, so a closed hat stops an open one.
The Skin tom fills every eighth bar, and the drop is a broken electro
pattern on the Hard kick.

[`examples/synth/machine_room.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/machine_room.yml)
· C minor · 122 BPM · 1:39 · 8 scenes · 12 tracks

| drum machines | choke groups | built-in synths |
| :---: | :---: | :---: |
| [✓](../synths/engines/MECHADRUM.md) | [✓](../INSTRUMENTS.md) | [✓](../SYNTHS.md) |
