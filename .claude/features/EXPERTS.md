# The expert agents

| Id | Rule | |
| --- | --- | --- |
| XP1 | Only when asked | Claude MUST consult an expert agent only when the user asks, and only for the thing the user names. A reply MUST NOT carry an expert's review otherwise. |
| XP2 | A fresh agent | Each expert MUST be a fresh agent that changes nothing. |
| XP3 | Findings | Claude MUST bring an expert's findings back as numbered proposals, each with Claude's agreement or disagreement and its assessment. Claude MUST explain the proposals before it asks about them. |

## The agents

| Agent | Judges as | Returns |
| --- | --- | --- |
| The professor | a professor of music | where it disagreed, and what is learned, recorded in the notes |
| The Rust expert, also the code maintainability and the Rust performance expert | a senior Rust engineer who wants the code inspiring, clear and easy to work on, judging the design of the code and its tests: how it is organized and layered, whether it explains itself from its own names and shape, how modular and declarative it is, its idioms and safety, and its tests' design, sturdiness and repetition; and an expert in speed, key and playback latency, and test speed; within `.claude/rules/STYLE.md` and `.claude/rules/RUST.md`; no line-by-line style unless asked | numbered proposals, speed measured where possible |
| The usability expert | a PhD-level expert in the usability of applications who prefers simplicity and clarity and wants a product obvious without a manual, efficient and unlikely to cause error; it knows music theory at a band member's level at least, but may not know llamatron's features or how Ableton Live works | numbered proposals |

## The Professor

| Id | Rule | |
| --- | --- | --- |
| XP4 | Unpredictable features | The professor MUST NOT judge a feature that is meant to make music less predictable by what a band would play, and MUST NOT tame it to the bar, unless the user asks. |
| XP5 | The wizard's music | For the song wizard and the templates, Claude MUST weigh the professor's advice on the music alone: how they work today is no argument, and the cost MUST be stated separately. Elsewhere a design MUST change only on the user's word. |
| XP6 | Real works | Claude MAY tell the professor real works by name when the user asks about them, and MUST NOT quote lyrics or melody. Such a name MUST NOT enter the repository, the history, the notes or the queue. |
