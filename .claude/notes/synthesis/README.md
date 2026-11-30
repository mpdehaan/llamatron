# Synthesis Notes

Research for the built-in synths and effects, written like a textbook: principles, algorithms and open
implementations, from papers and open-source code only, each open project named with its license, and no commercial
reference of any kind.

| Chapter | Subject |
| --- | --- |
| `LADDER.md` | the transistor ladder filter: circuit, solvers, spread, drift, oversampling, the parts round the core, other responses, pairs of ladders, costs |
| `DELAYS.md` | delay lines, fractional reads, moving times, feedback, a comb as a filter, the bucket-brigade device |
| `TAPE.md` | magnetic tape: hysteresis, bias, head losses, hiss, wow and flutter, dropouts, costs |
| `ADDITIVE.md` | additive synthesis for the Spectral engine: making partials, envelopes, morphing, costs |
| `QUALITY_RESEARCH.md` | the virtual-analog building blocks: anti-aliasing, hard sync and linear FM, drift and spread between voices, zero-delay-feedback filters, Newton solves and wave digital filters, the diode ladder and other filter circuits, pole mixing, oversampling and half-band filters, drive, glides and envelopes, the low-pass gate, drum circuits, loudness matching |
| `EFFECTS_RESEARCH.md` | modulation effects, the rotary speaker, reverbs and their density, tape echo, equalizers and matched designs, the resonator bank, variance, compressors, tube, transformer and class-A stages, pan, width and summing |
| `ENGINES_RESEARCH.md` | FM, unison, wavetables, organs, strings and brass, divide-down polyphony, voices, physical models, chip voices, drums (FM, plucked-loop, mesh and physical), drones and coupled oscillators, risers and impacts, speech and song from written words |
| `MODULATORS_RESEARCH.md` | chaotic and random modulators with each system's measured ranges, random loops read at several speeds, function generators, coupled oscillators, the modulation matrix |
| `SYNTHESIS_KINDS_RESEARCH.md` | waveguide, scanned, formant and granular synthesis, tape-replay keyboards |
| `BITCRUSHING.md` | digital degradation: rate reduction, quantizers, converters, folding, waveshaping, costs |
| `HARD_DIGITAL.md` | shift-register noise, bytebeat, bit-wise oscillators, chaotic maps, glitch, harsh noise |
| `WAVETABLES.md` | wavetables and stacked saws: mip levels, interpolation, morphing, warps, unison, costs |
| `CHIP_TABLES.md` | three sound chips' measured data from open emulators, with their licenses |
