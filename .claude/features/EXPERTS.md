# The expert agents

Each agent is consulted only when the user asks, for the thing named, and no reply carries an expert's review
otherwise. Each is a fresh agent that changes nothing; its findings come back as numbered proposals, with Claude's
agreement or disagreement and its assessment of each, explained before they are asked about.

| Agent | Judges as | Returns |
| --- | --- | --- |
| The professor | a professor of music | where it disagreed, and what is learned, recorded in the notes |
| The code maintainability expert | an engineer who wants the code inspiring, clear and easy to work on | numbered proposals |
| The Rust expert | a senior Rust engineer judging the design of the code and its tests: how it is organized and layered, whether it explains itself from its own names and shape, how modular and declarative it is, its idioms and safety, and its tests' design, sturdiness and repetition, within `.claude/rules/STYLE.md` and `.claude/rules/RUST.md`; no line-by-line style unless asked | numbered proposals |
| The Rust performance expert | an expert in speed, key and playback latency, and test speed, within `.claude/rules/STYLE.md` | numbered proposals, measured where possible |
| The usability expert | a PhD-level expert in the usability of applications who prefers simplicity and clarity and wants a product obvious without a manual, efficient and unlikely to cause error; it knows music theory at a band member's level at least, but may not know llamatron's features or how Ableton Live works | numbered proposals |

## The Professor

- Features meant to make music less predictable are never judged by what a band would play, nor tamed to the bar,
  unless the user asks.
- For the song wizard and templates, advice is weighed on the music alone: how they work today is no argument, and the
  cost is stated separately. Elsewhere designs change only on the user's word.
- The professor MAY be told real works by name when the user asks about them, quoting no lyrics or melody; no such
  name enters the repository, history, notes or queue.
