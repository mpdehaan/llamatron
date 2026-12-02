# How llamatron's Code Is Written

For all the code, in any language: the program in `src/`, and the tools in `internal_tools/` and `python/`. The code
MUST be easy for people to maintain without AI: plain code, comments that explain why, tests that read clearly.
Every tool, script and test is held to exactly the program's standard; no rule here, in `RUST.md` or in
`TESTING.md` is relaxed for them, and the checks read them as they read the program.

## Before and after a change

| Id | Rule | |
| --- | --- | --- |
| S1 | Rules before nearby code | Before changing code, Claude reads every rule for it (this file; `RUST.md` for Rust; `TESTING.md` for a test; `UX.md` for a page; `SYNTHS.md` for a sound) and checks a line modeled on nearby code against them before writing it. Nearby code that breaks a rule shows how the program works, never how to write: the new line follows the rule, and the old one is fixed where its function is touched or named in the recap. |
| S2 | The entire function touched | A function is touched when any line of its body or signature changes, except by a change that only renames things or moves a line break, which leaves the function as it was; then all of it, never only its changed lines, meets every rule (`S4` to `S9`, `S13`, `S15`, documented). Too large: it is brought up first in a commit of its own, every export unchanged, then the change follows. Where that would change an export or cost time on a timing path, it is left and named in the recap. Held for the numbers by `check-touched-functions`, which passes over a rule a function's `#[expect]` of the matching lint exempts it from. |
| S3 | The timing allowance | Only the functions of the five timing paths themselves (the synthesis, the audio callback, the sender, the player's tick, the render's per-note loop) MAY break a rule here where the rule would cost time, never the rest of their file. Each rule broken says, in a comment, what the plain way cost when it was measured; an allowance with no measurement is taken away when its function is next touched. Names, constants and documentation are never traded for time. |

## The shape of a function

| Id | Rule | |
| --- | --- | --- |
| S4 | Flat | Three blocks deep at most. An early end returns early, with `let ... else` or a guard. A loop body that would need a fourth level is a function named for one turn of the loop. A closure holds one expression. |
| S5 | Plain, never | A closure called where it is written; a tuple matched to test two things at once, except a `match` on a pair of enums or options; a chain of more than three adapters; a closure inside a closure; a thing recognized by the spelling of its name; a tuple standing for parameters. |
| S6 | Reads like a book | A reader follows a function from its names, order and shape, without its comments. One thing a line: a chain is named first (`let band = choices.band();`), then used. One level per function, top to bottom. Statements over expressions where plainer. Names read as English as a programmer writes it (`S30`), without repeating the type's name. A helper MUST mean something: a name a reader would use, a plain body. |
| S7 | Shape by naming | A rule about shape is met by naming the thing a person would name, never by cutting code into pieces or a clever line. Three or four near-repeats get a helper named for what the shape means. Values traveling together are a missing type, proposed to the user. |
| S8 | A call names its values | At most four arguments, `self` among them as clippy counts it. Past that: one plain struct named for what the values describe, each field named at the call, a value left at its default through `..Default::default()`. No chain of builder calls is written (`X::new(..).with_a(..).with_b(..)`); a small constructor named for what it makes (`TableColumn::right(heading, width)`) is fine. A yes or no is never passed bare: a named field, or a two-value enum named for its meaning (`Blank::Allowed`); a named `let` passed as one carries the parameter's own sense (`not_ready`, never `ready`). A tuple holds only an obvious pair (`(lowest, highest)`), never a parameter standing for several arguments; three returned values or more are a named struct. A parameter every caller gives the same value is removed. |
| S9 | Steps that go together | Two or more steps that always run together, where leaving one out is a bug (storing a scene's new name and following it in the crumbs), are one function named for the whole act, which every caller uses. |
| S10 | Stepping | Moving through a list goes through the one stepping helper, which handles an empty list. A direction is a value (up, left), never a key's name compared as text. |
| S11 | A table's order | The order of a table's entries is the table's own; every list drawn from it follows it rather than repeating it. |
| S12 | Comments | Give the reason, for a maintainer: never whose choice it was or when. |

## Names, values and text

| Id | Rule | |
| --- | --- | --- |
| S13 | Every value with a meaning is named | In the entire program: a number other than 0 and 1 in their plain sense, and every name used as a value (a file key or value, a setting, a kind, a mode, a note name, a chord symbol, a key name, an exporter tag, a sound's setting, a Mod Matrix source or destination, a key the tracker sends the backend), is a named constant or a named `let` (`let shown_rows = 7;`, `const PREVIEW_CHANNEL: i64 = 15;`). A list of names is built from the constants, never retyped. A closed set of values (a direction, a pattern order) is an enum, which is its named value, knowing its word in the file and its shown name. Exempt: the empty text; a number defined in exactly one place as a field of a description's struct (`highest`, `default`). Several values are named on one line only as a pair that belongs together (`let (lowest, highest) = ...`); three or more take a line each. Held by `check-named-values` and `internal_tools/check_named_values.py`, which pass over test files and the comparison tool: a test's values are held by `T18`. An exemption needs the user's yes. |
| S14 | Where names live | Every name used as a value is defined once, in the names crate (`src/names`), and imported, never redeclared locally. A synth or effect part's own keys and limits are defined once in its own folder of `src/backend/src/parts/`; only names shared beyond one part live in the names crate. A development tool's own names, which the program never uses, are defined once in that tool's crate under `src/development/` (`rust_names.rs`, `screen_names.rs`), so that the names crate holds only the program's. Unused constants are removed. No list of sections or settings is kept by hand where the schema holds it. Different meanings are different constants even where their values agree. A long name is shortened by importing its group (`Shape::DENSITY`), never by a constant standing for it; a second constant for one meaning is a duplicate even under another name, and a constant whose whole value is another is written only for a meaning of its own, which its comment says (`check-named-values`). |
| S15 | Every text is a template constant | Every shown or raised text lives in `src/strings/src/texts/`, filled by name: `ERR_` for anything saying what went wrong, dialog titles too, in `errors.rs`; `MSG_` for all else, in the module of its use (labels, legends, messages, marks, names, the command line). A synth or effect part provides its own texts in its own folder of `src/backend/src/parts/`. Comments and documentation stay where they are. |
| S16 | Data is built as data | No code or data format is typed in a string, in any language, tests included: every format llamatron writes (YAML, JSON, MIDI or any other) goes through its library or the module that serializes it. Code a test reads is a file beside the tests, read by name; a tool that writes code uses a template. One waiver: `src/tracker/src/screen/svg.rs` fills the names crate's `svg` templates by name. |
| S17 | Look before saying it is missing | Before code that reads or writes a format, or does what a library might, the workspace's own modules and the crates its manifests name are checked first; a claim that nothing fits says what was checked. |
| S18 | Arrays stay arrays | List-like data is stored as real values (sixteen booleans, never `'x...x...'`), in files and in memory; display strings are made where shown. |
| S19 | Keys | Every binding is in one table, `src/tracker/src/keys/bindings/`, a class for each page, dialog and component, each binding its keys, the name the legend shows and what it does; a page binds only its class's bindings. A key is written only as a constant of the names crate's `keys`. Keys that do the same job on many pages — moving the cursor, stepping a value with `[` and `]`, turning a true-or-false setting on or off, opening or closing a section, choosing with ENTER, clearing with Bksp — are written once in the key table, together with the word the legend shows beside them (`move`, `more`, `toggle`, `open`, `choose`, `clear`). Every page and dialog uses that one entry, so a change to it reaches them all. A page writes its own key only for something no other page does, such as the Patterns page's `N` to rename a pattern. The commit check fails on a page's own copy of a shared key. |

## Structure

| Id | Rule | |
| --- | --- | --- |
| S20 | Everything offered is registered | Every component (engine, oscillator, filter, envelope, Amp, effect, LFO, Mod Matrix source and destination) and every page is an entry in its kind's registry, the one place the program builds it from and lists it from; no other list of them is written anywhere. A name no registry holds builds nothing, never falling through to another. |
| S21 | No part names another | A part's type is named only in its own folder and its kind's own files, which register it, and nowhere in the tracker but its tables of ready-made sounds. A part or a page asks a part what it does or offers, through its description or its kind, never whether it is a type by name; what two parts share lives in a place both use. Held by `src/backend/tests/no_part_names_another.rs`. |
| S22 | Self-contained from the start | All work is laid out as self-contained components before its first line is written: everything a component is (data, defaults, names, texts, layout, behavior) lives in its own folder or file, so that changing it changes that place alone; the one line registering it is the only edit elsewhere. Only what several components truly share lives outside them. Existing code spread thin is not copied. |
| S23 | Behavior with its data | Everything about a pattern is on the pattern. The exception is musicianship: what a musician does to a pattern (inverting, developing, voice leading) lives apart from its storage and works through its methods. |
| S24 | Types | A type is a thing a reader would name (a player, a cursor, a run of passes), with a visible contract and a name unique across the program. Before adding a function, name the thing it belongs to. A file holds one subject in a sensible order. |
| S25 | One door | Data changes only through the methods that check it, with the setting's one check from the schema. Musical values (a note, a chord, a scale, a time signature) never change once made. Pages change the set only through the document. |
| S26 | Function names | A method that hands back what is held is the bare noun (`setlist()`); one that stores it is `set_x`; anything else is named for what it works out. Yes or no: `is_x`, `has_x`, `can_x`, or a verb (`loops()`). |
| S30 | Names a programmer would choose | A function that builds, reads, converts or acts is a verb and its object (`build_mode`, `parse_arguments`, `cache_steps`); a type is a noun for the thing (`KeyOutcome`, `LayoutMetrics`), never a lone participle or gerund (`Made`, `Shown`, `Moving`); a yes or no is as `S26` says. A participle names a function only where it returns the same type changed (`sorted`, `trimmed`). No name ends in a preposition or leans on an article (`laid_over`, `ends_a_list`). The ordinary technical word is used where one exists: `index`, `row`, `height`, `width`, `is_selected`, `cache`, `label`, `text`, `callback`. One word has one meaning: `cache` for a value worked out once and reused, `session` for what lasts until quit, `saved` or `stored` for what is in a file, `clamp` for holding a value in a range, `hold` only for music and sound; `keep`, `kept`, `held`, `shown`, `written`, `made`, `said`, `asked`, `place` and `room` are never a whole name. A type is never named for the verb its owner does to it (`Offer` for what a page offers, `Given` for what a part gives): it is named for the thing it is, such as an entry, a table, a choice, a list or a builder. A noun made from a verb stands only where programmers already use it as a noun (`request`, `edit`, `export`, `update`, `selection`). Before writing a name, Claude asks what a programmer who had never seen this code would call the thing, and uses that. A comment opens with the kind of thing it describes, never "What a page keeps of ...". |
| S27 | One word, one thing | `move_cursor` an arrow moves a cursor; `pick_up` takes the row under the cursor into Move mode, `carry` moves it, `put_down` leaves it where it is; `advance` time moves on; `remove_step` and `insert_step`; `step_count` a count, `steps` the steps; `remarks` a settings page's lines under its settings (`notes` is only music, or the set's Notes); `toggle`; a refusal is text or nothing. |
| S28 | One conversion, one place | Turning a stored value into a number, a yes or no, a name or a list is a method of its type, written once (`Data::as_i64`, `Data::is_true`, `Data::whole`, `Data::map_of`); a helper found in two files with one body moves to its type in the same change. |
| S29 | Kinds act | Asking a value its kind is a design smell where the kinds could share a trait and be asked to act. |

## Performance

| Id | Rule | |
| --- | --- | --- |
| P1 | Exact time | Lengths and times are rationals, never decimals, except inside the render's hot loop, where a length is a pair handled in one place. |
| P2 | Fewer operations | Build each note once; keep steps as per-row arrays; work out what can be without playing; skip passes that do nothing. Each shortcut is proved with every export byte for byte the same, and tested on both paths (`T12`). |
| P3 | Once | Work out an answer once and keep it until what it came from changes; what a generator's settings alone decide is worked out once. A cache nothing can see going stale MUST NOT be added. |
| P4 | Late binding | A degree stays a degree until the clip knows its scale; a groove is chosen at render. |

## The set file

| Id | Rule | |
| --- | --- | --- |
| SF1 | Defaults | Every setting has a default, so that older files load and a new setting needs no migration. |
| SF2 | Renames | A rename MUST update every reference by name. A key rename or structural change moves every shipped set and test set to the new layout in the same change, exports unchanged; migrations and the version: `.claude/reference/COMMANDS.md`, "The Version". |
| SF3 | Removed settings | Get no migration: the reader passes over unknown names, and the next save drops them. |

## Files and scripts

| Id | Rule | |
| --- | --- | --- |
| FS1 | Dot folders | No new folder whose name starts with a dot is committed, since one is easily missed in what a commit adds; `.claude/` is the one there is. Caches and other working files go in git-ignored dot folders, such as `.cache/`. |
| FS2 | Scripts | Plain `sh`, `#!/bin/sh`, named with underscores. A script that installs something offers to install what it needs first and installs nothing without a yes. |
| FS3 | Documents travel | Every change carries its documentation and moves every path naming what it moved (`DOCS.md`). |
