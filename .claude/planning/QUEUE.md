# Work Queue

The order of work, and nothing else: not a master file, since the ideas files decide what is wanted. Each line names an
idea by its ID and bold name; the ID's prefix names its ideas file in `../llamatron_designs/` (SYN for SYNTH_IDEAS, GEN for
GENERATOR_IDEAS, WIZ for WIZARD_IDEAS, DEM for DEMO_IDEAS, UX for UX_IDEAS, OTH for OTHER_IDEAS), where what it is lives.
Before starting a line, check its idea is still in its file; if it is gone, it was likely done on another computer: check
`git log` and drop the line.

## Now: the song wizard

- OTH-115 A silent sound output for tests, first, before all other work, the settings refactoring's included.
- UX-74 The window reads the objects' layouts, first after the settings refactoring and the window spike are both
  merged into main, before any other window work.
- OTH-111 Crates that earn their keep: its development tools as two programs with modes first, before the rest of
  OTH-109.
- OTH-109 The file format only behind the API, as self-sufficient objects, before any other work, with OTH-108 in it:
  first the objects, then the pages described by them (declarative).
- OTH-111 Crates that earn their keep, straight after OTH-109.
- UX-70 A graphical front end built with Tauri: its mockup of Arrange and the pattern editor first, as soon as every
  refactoring is done.
- OTH-112 The push times its steps, once the refactoring is done.
- OTH-113 Profiling an export, straight after OTH-112.
- WIZ-1 The wizard in Rust, in the order of WIZ-59.58, each step in full, except that everything a person can edit
  and every page's layout come first: every choice the wizard makes given a field, the Form tab's step (its form
  questions, endings, joins, fades, Outro and Drum solo kinds, each working in the made song) and the Composition
  tab's step. Refinements of what the wizard writes that add no field and change no page come after.

When a question about the wizard waits on the user, go on with the wizard's other steps, or synth work that needs no
mockup.

## Next: the synths (finish the outstanding synth work, then the other engines with their demos)

- SYN-156 Asheville, OH3 and the filters made warm and alive.
- SYN-157 The reverbs closer to their units.
- SYN-129 Ultrasawrus evolved into a wavetable synth.
- SYN-158 MultiTap's Analog mode closer to the device.
- SYN-159 Tape as glue.
- SYN-169 BoxBlaster (its settings' names and mockup with the user first).
- SYN-171 Shimmer (a scratch model, then its settings' names and mockup with the user).
- SYN-172 Texture Space (its settings' names and mockup with the user first).
- SYN-168 A germanium fuzz (designed with the user first).
- SYN-146 Glitch1 made its own.
- SYN-145 Stereo Enhancer (designed with the user first).
- SYN-106 An ensemble effect.
- SYN-128 SyncDrum.
- SYN-124 The Mod Matrix redesigned.
- SYN-31 Drone; SYN-37 The talking-toy voice; SYN-111 Glitch2; SYN-115 Glitch3.
- SYN-130 A phase distortion synth.
- SYN-117 Kick; SYN-113 Harmonics; SYN-107 Bucket Brigade Delay.
- SYN-108 The open low-pass gates and vactrols read.
- SYN-105 A wavefolder and a waveshaper; SYN-120 A wave multiplier; SYN-118 Better drive effects; SYN-119 Better amp models.
- SYN-52 Bitcrush rebuilt as an 8-bit converter.
- OTH-29 The declarative widget set: OTH-29.35, .30, .31, .23, .24, .26, .25, .27, .28, .32, .33, .29, .36, .37, .34.
- OTH-29 The Rust testing strategy: OTH-29.1, .2, and its page tests.
- OTH-105 The testing of gauges.
- SYN-1 A synth component in one place (designed with the user first).
- OTH-1 Each oscillator its own implementation; OTH-2 The settings pages' shared trait narrowed; OTH-3 The readers on
  their objects, and the Realizer by subject.
- OTH-93 No bare yes or no, and no tuple parameters.
- OTH-104 Named structs for three returned values.
- OTH-94 Settings pages say what each field writes (designed with the user first).
- SYN-50 The rest of the instruments on several cores.
- SYN-73 Steps, a per-frame table for every engine; SYN-74 Glissando and LFO extras.
- OTH-29 Page tests that read the page.
- SYN-48 Stereo.
- OTH-30 The coverage report.
- OTH-32 The tracker's tables named for what they are.
- OTH-33 No YAML in strings.
- OTH-38 One source for each rule of the code; OTH-39 Undo recorded only when the set changed.
- OTH-40 Checked writes and a lock-free sender; OTH-41 Dead code and comments.
- OTH-42 Settings pages by field.
- UX-1 New names without a dash.
- SYN-26 The table oscillators' level and bands; SYN-27 SID closer to its chip; SYN-28 Pocket closer to its chip.
- DEM-1 Engines and effects under each synth demo.
- SYN-6 Figures; SYN-7 MultiLFO; SYN-5 Snail's faster mode; SYN-2 New-instrument choices
   (mockup).
- SYN-21 The drum instruments (mockup)
- SYN-55 Spectral; SYN-56 Variance.
- SYN-33 A riser synth; SYN-102 MechaDrum's crash.
- SYN-41 The agreed engines' designs, each with its demo from DEMO_IDEAS (log_garden first, with ComplexOsc).
- SYN-25 Asheville's polyphonic mode; SYN-3 The Engine tab's rest; SYN-4 The Mod Matrix's destinations.
- SYN-160 A gentle bus compressor (designed with the user first).
- OTH-11 Drum-kit sequencing, at the end of all synth work.

When a question waits on the user, do synth work that needs no mockup.

## Then

- GEN-2 A generator as a self-contained plugin.
- UX-6 The wording of everything shown, then the small ones in the file's order.
- OTHER_IDEAS' sections Export, Import and Playback, then The Code.
- OTH-9 Transposition; GEN-8 ChordToNote; GEN-7 Math.

## Bottom

- SYN-36 A Choir engine; SYN-34 A brass synth; SYN-35 Brass and wind.
- DEM-18 The concept examples on the built-in generators; DEM-19 The homages rewritten.
- OTHER_IDEAS' section The Documents and the Tools.
- UX-14 Listening to a drum-track pattern.
- UX-16 Drawing only what changed; UX-17 Smoother gauges; UX-18 Cheaper visualizers.
- UX-60 J for Jump, everywhere.
- UX-61 FluidSynth chosen as a person expects.
- UX-62 Drum pages saying so.
- UX-63 A DRUM column on the Instruments page.
- SYN-68 The envelopes let go of the LPG.
- SYN-69 Sine first on the Basic oscillators.
- UX-64 Drum engines first for a drum instrument.
- SYN-23 Asheville's later-version features; SYN-24 Asheville-Poly.
- SYN-72 The Mod Matrix names each destination by its block.
- Each file's More Ideas section, in the order it stands, alongside the work above where an idea fits it.
- OTH-6 The documents' third concise pass, last of all.
- SYN-100 The 1982 chip's envelope allocating nothing; SYN-81 The drums at a high rate; SYN-83 The Diode's
  nonlinear circuit; SYN-84 Asheville's mixer, Ring and Feedback; SYN-89 Bitcrush rounding at the tick; SYN-90 The 1982
  chip's Ring and synced triangle; SYN-92 Smooth controls; SYN-93 The Ladder at 16x when
  driven; SYN-94 Oversampling from what can be reached; SYN-95 A cleaner band-limited step; SYN-96 The oscillators'
  character; SYN-97 The low-pass gate's own filter; SYN-98 The tone control's circuit; SYN-99 The bucket brigade's
  short delays.
- OTH-31 The development tools in Rust.
- UX-68 The play head in a preview pattern.
- SYN-71 New filter characters.
- SYN-125 A noise synth of two oscillators that write each other's tune.
- SYN-135 The costliest oscillators measured and made faster; SYN-136 The costlier effects reviewed for speed.
- OTH-106 Release builds fully optimized.
- SYN-143 Drive's Fold anti-aliased in closed form.
- OTH-107 Each component's strings its own.
- OTH-108 The importer through the model's API.
- GEN-24 A note pushed before its clip's start (discussed with the user first).
- OTH-114 A test of controller sweeps through MIDI.
- UX-72 Icons of llamatron's own.
