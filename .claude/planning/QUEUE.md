# Work Queue

The order of work, and nothing else: not a master file, since the ideas files decide what is wanted. Each line names an
idea by its ID and bold name; the ID's prefix names its ideas file in `.claude/features/` (SYN for SYNTH_IDEAS, GEN for
GENERATOR_IDEAS, WIZ for WIZARD_IDEAS, DEM for DEMO_IDEAS, UX for UX_IDEAS, OTH for OTHER_IDEAS), where what it is lives.
Before starting a line, check its idea is still in its file; if it is gone, it was likely done on another computer: check
`git log` and drop the line.

## Now: the synths (finish the outstanding synth work, then the other engines with their demos)

- SYN-1 A synth component in one place (designed with the user first).
- The widget model, its steps 1 to 3 (`.claude/notes/ui/WIDGET_MODEL.md`).
- OTH-4 Constants of one meaning defined once (after the editing pass of the rules).
- OTH-1 Each oscillator its own implementation; OTH-2 The settings pages' shared trait narrowed; OTH-3 The readers on
  their objects, and the Realizer by subject.
- OTH-106 The entire function brought up to standard.
- OTH-93 No bare yes or no, and no tuple parameters.
- OTH-5 Documentation comments on every item.
- OTH-95 Key handling as a list of keys.
- OTH-98 The realizer's caches as one type (designed with the user first).
- OTH-101 The Live exporter's texts named, and the named-values check widened.
- OTH-102 The shared screen reader.
- OTH-103 Test scenarios from named parts.
- OTH-104 Named structs for three returned values.
- OTH-105 The tools' longest functions broken up.
- OTH-94 Settings pages say what each field writes (designed with the user first).
- SYN-50 The rest of the instruments on several cores.
- SYN-73 Steps, a per-frame table for every engine; SYN-74 Glissando and LFO extras.
- OTH-29 Page tests that read the page.
- SYN-43 The mixer on each track; SYN-42 The Bus page; SYN-47 FluidSynth through the effects; SYN-48 Stereo.
- OTH-30 The coverage report.
- OTH-31 The development tools in a crate of their own; OTH-32 The tracker's tables named for what they are.
- OTH-33 No YAML in strings.
- OTH-38 One source for each rule of the code; OTH-39 Undo recorded only when the set changed.
- OTH-40 Checked writes and a lock-free sender; OTH-41 Dead code and comments.
- OTH-42 Settings pages by field.
- UX-1 New names without a dash.
- SYN-26 The table oscillators' level and bands; SYN-27 SID closer to its chip; SYN-28 Pocket closer to its chip.
- UX-15 Space on an empty drum Note step.
- OTH-18 The song wizard's screens comparison in Rust.
- DEM-1 Engines and effects under each synth demo.
- SYN-6 Figures; SYN-7 MultiLFO; SYN-5 Snail's faster mode; SYN-2 New-instrument choices
   (mockup).
- SYN-30 Durham (mockup).
- SYN-21 The drum instruments (mockup)
- SYN-55 Spectral; SYN-56 Variance; SYN-57 The professor's effect plans.
- SYN-20 Every engine and effect redesigned; SYN-38 The other engines and effects, each with its demo from DEMO_IDEAS
   (log_garden first, with ComplexOsc).
- SYN-25 Asheville's polyphonic mode; SYN-3 The Engine tab's rest; SYN-4 The Mod Matrix's destinations.
- OTH-11 Drum-kit sequencing, at the end of all synth work.

When a question waits on the user, do synth work that needs no mockup, or the song wizard.

## Then

- WIZ-1 The wizard in Rust, with Electronic genres on the built-in synths, then The Players, then the rest of the page, then The Music, then Genres.
- GEN-2 A generator as a self-contained plugin; OTH-8 A clip's list of
  patterns.
- UX-6 The wording of everything shown, then the small ones in the file's order.
- OTHER_IDEAS' sections Export, Import and Playback, then The Code.
- OTH-9 Shifts; GEN-8 ChordToNote; GEN-7 Math.

## Bottom

- SYN-36 A Choir engine; SYN-37 The talking-toy voice; SYN-34 A brass synth; SYN-35 Brass and wind; SYN-31 Drone.
- DEM-18 The concept examples on the built-in generators; DEM-19 The homages rewritten.
- OTHER_IDEAS' section The Documents and the Tools.
- UX-14 Listening to a drum-track pattern.
- UX-16 Drawing only what changed; UX-17 Smoother gauges; UX-18 Cheaper visualizers.
- SYN-52 Bitcrush rebuilt as an 8-bit converter; SYN-53 Bitcrush's Jitter and mu-law converter.
- UX-60 J for Jump, everywhere.
- UX-61 FluidSynth chosen as a person expects.
- UX-62 Drum pages saying so.
- UX-63 A DRUM column on the Instruments page.
- SYN-68 The envelopes let go of the LPG.
- SYN-69 Sine first on the Basic oscillators.
- SYN-32 A speech synth; SYN-33 A riser synth.
- SYN-70 NoiseBuster.
- SYN-71 New filter characters.
- UX-64 Drum engines first for a drum instrument.
- SYN-23 Asheville's later-version features; SYN-24 Asheville-Poly.
- SYN-72 The Mod Matrix names each destination by its block.
- SYN-9 Waveguide, scanned, formant and granular synthesis discussed.
- Each file's More Ideas section, in the order it stands, alongside the work above where an idea fits it.
- OTH-6 The documents' third concise pass, last of all.
- SYN-100 The 1982 chip's envelope allocating nothing; SYN-81 The drums at a high rate; SYN-82 The Diode decimated
  cleanly; SYN-83 The Diode's nonlinear circuit; SYN-84 Asheville's mixer, Ring and Feedback; SYN-86 The OTA and
  Sallen-Key solved; SYN-88 The amps anti-aliased; SYN-89 Bitcrush rounding at the tick; SYN-90 The 1982 chip's
  Ring and synced triangle; SYN-91 Coefficients every sample; SYN-92 Smooth controls; SYN-93 The Ladder at 16x when
  driven; SYN-94 Oversampling from what can be reached; SYN-95 A cleaner band-limited step; SYN-96 The oscillators'
  character; SYN-97 The low-pass gate's own filter; SYN-98 The tone control's circuit; SYN-99 The bucket brigade's
  short delays.
