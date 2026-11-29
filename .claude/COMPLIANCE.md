# Compliance

Licenses, credits and names. These come before the other rules where they meet.

| Id | Rule | |
| --- | --- | --- |
| L1 | GPLv3 | Every commit MUST be strictly compliant with GPLv3, the license of llamatron (`LICENSE`): only code and work under a license compatible with it enter the repository. Code that is not open source is never consulted; code examples are sought among GPLv3-compatible projects. |
| L2 | File header | Every Rust, Python and shell file, new and empty ones included, MUST start with the three-line header copied from any source file (`llamatron: a music program`, the copyright line, `SPDX-License-Identifier: GPL-3.0-or-later`), as `//` comments in Rust and `#` elsewhere, above the module's documentation and below a `#!` line. |
| L3 | Open models first | Where an open emulator or synthesizer already models a sound (a chip's tables, a circuit's measured behavior) under a compatible license, the built-in synths use its work rather than a model of our own. The credit, with the work's license, is a comment directly above each algorithm taken from it, besides the module's header, and in `docs/CREDITS.md`. The implementation may be our own, read from theirs. |
| L4 | Credits current | `docs/CREDITS.md` MUST list every open-source project whose code or work is used, with its authors and license, in the same change that uses it. |
| N1 | No trademarks | A file MUST NOT hold a copyrighted term, a trademark or brand information, such as a product's or a maker's name, unless the user waives it for an explicit reference. |
| N2 | The waivers | (a) a file format llamatron writes or reads, named even after a product ("Ableton Live set", `--to ableton`); (b) llamatron's inspirations, Ableton's Session View, the Elektron Monomachine and the Sequentix Cirklon, in `README.md`, the introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and `CLAUDE.md`; (c) a program people open llamatron's files in, where the documents say which programs read an export (GarageBand); (d) open-source projects, named freely, credited when their code is used; (e) the General MIDI standard's own names for its sounds. |
| N3 | Notices | Where a waived trademark is named, its notice stands in `docs/CREDITS.md`. |
| N4 | Program text | No text the program shows or raises, its help included, names a maker or a product beyond the waivers; an instrument, an engine or an effect is named and described by what it does. |
| N5 | Synthesis notes | `.claude/notes/synthesis/` records algorithm research from papers and open-source code only, each open project named with its license; no commercial reference of any kind. |
| N6 | Synth designs | Name no product or maker: every engine, effect and modulator is described by what it does and how it sounds. A design is never held to a past instrument, nor made to copy one's design or sound; new ideas are the aim. |
