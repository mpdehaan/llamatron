# Synthesis Notes

Research for the built-in synths and effects, written like a textbook: principles, algorithms and open
implementations, from papers and open-source code only, each open project named with its license, and no commercial
reference of any kind.

| Chapter | Subject |
| --- | --- |
| `LADDER.md` | the transistor ladder filter: circuit, solvers, spread, drift, oversampling, costs |
| `DELAYS.md` | delay lines, fractional reads, moving times, feedback, the bucket-brigade device |
| `TAPE.md` | magnetic tape: hysteresis, bias, head losses, hiss, wow and flutter, dropouts, costs |
| `ADDITIVE.md` | additive synthesis for the Spectral engine: making partials, envelopes, morphing, costs |
| `QUALITY_RESEARCH.md` | the virtual-analog building blocks: anti-aliasing, drift, zero-delay-feedback filters, drive, the low-pass gate, drum circuits |
| `EFFECTS_RESEARCH.md` | modulation effects, the rotary speaker, reverbs, tape echo, equalizers, variance |
| `ENGINES_RESEARCH.md` | FM, unison, wavetables, organs, strings and brass, voices, physical models, chip voices, drums |
| `MODULATORS_RESEARCH.md` | chaotic and random modulators, function generators, coupled oscillators, the modulation matrix |
| `SYNTHESIS_KINDS_RESEARCH.md` | waveguide, scanned, formant and granular synthesis, tape-replay keyboards |
| `BITCRUSHING.md` | digital degradation: rate reduction, quantizers, converters, folding, waveshaping, costs |
| `HARD_DIGITAL.md` | shift-register noise, bytebeat, bit-wise oscillators, chaotic maps, glitch, harsh noise |
| `WAVETABLES.md` | wavetables and stacked saws: mip levels, interpolation, morphing, warps, unison, costs |
| `CHIP_TABLES.md` | three sound chips' measured data from open emulators, with their licenses |
