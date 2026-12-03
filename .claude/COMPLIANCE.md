# Compliance

Licenses, credits and names. Where one of these rules meets another rule, this one MUST win.

| Id | Rule | |
| --- | --- | --- |
| L1 | GPLv3 | Every commit MUST be strictly compliant with GPLv3, the license of llamatron (`LICENSE`). Only code and work under a license compatible with GPLv3 MAY enter the repository. Claude MUST NOT consult code that is not open source. Claude MUST look for code examples only among GPLv3-compatible projects. |
| L2 | File header | Every Rust, Python and shell file, including a new or empty one, MUST start with the three-line header copied from any source file (`llamatron: a music program`, the copyright line, `SPDX-License-Identifier: GPL-3.0-or-later`). The header MUST be written as `//` comments in Rust and as `#` comments elsewhere. The header MUST stand above the module's documentation and below a `#!` line. |
| L3 | Open models first | Where an open emulator or synthesizer under a compatible license already models a sound (a chip's tables, a circuit's measured behavior), the built-in synths MUST use its work, and Claude MUST NOT write a model of its own instead. Claude MUST write the credit, with the work's license, in a comment directly above each algorithm taken from it, in the module's header and in `docs/CREDITS.md`. The implementation MAY be llamatron's own, read from theirs. |
| L4 | Credits current | `docs/CREDITS.md` MUST list every open-source project whose code or work is used, with its authors and its license. Claude MUST add the entry in the same change that uses the project. |
| N1 | No trademarks | A file MUST NOT hold a copyrighted term, a trademark or brand information, such as a product's or a maker's name, unless the user waives it for an explicit reference. |
| N2 | The waivers | The user waives `N1` for these, and a file MAY name them: (a) a file format llamatron writes or reads, even one named after a product ("Ableton Live set", `--to ableton`); (b) llamatron's inspirations, Ableton's Session View, the Elektron Monomachine and the Sequentix Cirklon, in `README.md`, the introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and `CLAUDE.md` only; (c) a program people open llamatron's files in, where the documents say which programs read an export (GarageBand); (d) open-source projects, which MAY be named freely and MUST be credited when their code is used; (e) the General MIDI standard's own names for its sounds. |
| N3 | Notices | Where a waived trademark is named, its notice MUST stand in `docs/CREDITS.md`. |
| N4 | Program text | A text that the program shows or raises, its help included, MUST NOT name a maker or a product beyond the waivers. The program MUST name and describe an instrument, an engine or an effect by what it does. |
| N5 | Synthesis notes | `.claude/notes/synthesis/` MUST record algorithm research from papers and open-source code only. Each open project named there MUST be named with its license. The notes MUST NOT hold a commercial reference of any kind. |
| N6 | Synth designs | A design MUST NOT name a product or a maker, nor is any synthesis technology required to be limited by historical sound or technology. |
