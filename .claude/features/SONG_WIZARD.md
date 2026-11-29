# The song wizard

The user's rules for the song wizard, the user's name for the tool that makes a set from structured data that says what
to play. Read it before working on the song wizard or its port to Rust; `.claude/notes/wizard/RETIRED_WIZARD.md` tours
the retired program's wizard, for the port.
What is agreed and not yet built is in `.claude/planning/WIZARD_DESIGNS.md`. `.claude/features/GENRES.md` holds the genre
library's rules and `.claude/format/EXAMPLES.md` the rules for the sets in `examples/`.

## The User's Rules

- **The Rust port is not bound to the Python's way.** Porting the wizard to Rust is a chance to make its music better:
  how the Python builds a song is no argument for building it the same way. Each part of the wizard is designed from
  the notes in `.claude/notes/music_theory/` (HARMONY, MELODY, PHRASING, SONG_STRUCTURE, RHYTHM_AND_GROOVE and the
  rest), read before it is built, and the rock findings and other ideas in `WIZARD_IDEAS.md` go in as it is built;
  where the notes and the Python disagree, the notes win, and a change of how the music sounds is named for the user.
- **It fetches nothing and looks nothing up.** No code of the song wizard reads the internet, searches for lyrics or tablature,
  lists sites that have them, or finds a song or an artist for someone. It may read the corpus files for the mashups. No test
  holds this; it is kept by reading.
- **No melody of an existing song is recorded anywhere in the tree**, and no lyrics. Chord progressions, forms and the like may
  be given as input.
- **A style template comes from clean research alone**, Claude's own understanding of the style, never from memory of the
  homages and never from the user's books, of which nothing goes into the tree. A template names no band, artist or work.
- **The players are always imaginary**, and no real player is cited.
- **A homage's or a mashup's players are picked by how its inspiration's players play**, once the engine is good enough to make
  one: Claude uses what it knows of how skilled or showy each instrument's player was to choose each instrument's complexity,
  so a band with a plain drummer and a virtuoso bassist is made with those numbers. Only the numbers are written; no real
  player is named, as ever.
- **The existing examples and homages are not rewritten** by it, and nothing it makes is promoted to `examples/` until the user
  says. Trial songs live in `output/previews/song_wizard_design/`, ignored by git.
- **The song wizard decides nothing.** A song's picks decide every trait; the song's own material is kept apart from the
  picks, so that a song can be made again with other picks. The theme is full control, with randomness offered when a person
  is unsure, and an input Claude writes may override a great deal.
- **Structured data, never a string to be parsed**: a bar is a list of named things (`.claude/rules/STYLE.md`, "Arrays stay
  arrays").
- **Easy to change afterwards**: every chord goes through the Progression generator, a strummed guitar through Guitarify, and
  electronic styles use the arpeggiator. Every track is made with a Rush and a Drag, doing nothing until set.
- **A made song's tracks** are ordered chords first, then the lead and the backing, the bass, and the drums last, for new songs
  only (`.claude/format/EXAMPLES.md`).
- **A wizard in the tracker is to use it later.** Files hold numbers and plain names; the names people see, such as a player's,
  are made for people where they are shown.
- **The drums are always split into tracks**, in every genre: the kick, the snare or clap, the hats and each other drum a track
  of its own, so that each can enter, leave and be shaped alone (the user's rule).
- **The floor is a genre's idea, not every genre's**: the kick and bass switched on and off as one belongs to the dance genres
  that have it, and is researched genre by genre before it is given to one, drum and bass above all, where on and off may be too
  simple; a genre unlike those, such as an early synthesizer novelty piece or a baroque piece on synthesizers, may want no
  drums at all, and is never given a floor or a kick by default (the user's rule).
- **Timing can be tight**: how closely a part sits on the grid is tunable by a person and defaults by genre, exactly on the
  grid where the genre is locked in, looser where the genre has a groove. The user values tight, on-the-grid timing in the
  genres that have it, and others will want otherwise, so neither is forced (the user's rule).
- **The hook is vital** (the user's rule, about how Claude designs and never about what a person is told): a song has a hook,
  a short phrase a listener remembers, and the song keeps bringing the listener back to the hook. Every default is built around
  that: every ready-made form, melody engine, modifier and amount of variance, as it arrives, puts the hook early, returns to
  the hook often, and returns recognizably after anything that departs, a solo, a bridge, a change of key, a section of high
  variance; where a song changes partway, the defaults carry a hook into the new part, in that part's rhythm and sound; and the
  design supports hooks well, several of them where wanted. None of this is enforced on a person: the wizard never warns,
  notes or refuses when a person's choices make a hook rare or leave a song without one, since a bad choice in music is the
  person's to make. In a song with several hooks, a theme may be marked a hook, and what other parts quote is the hook theme
  most recently played, with nobody saying so; a section's changes also hold a Main hook field in a closed Advanced section,
  for a person who wants another hook quoted on purpose (the user's choice).
