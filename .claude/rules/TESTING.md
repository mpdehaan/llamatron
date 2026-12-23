---
paths:
  - "src/**"
  - "development/**"
---

# Testing

How each check works, and which tests run at which level, is in `development/developer_docs/TESTING.md`; the check, the landing and the push run them.

## Every test

**MUST**
- A test MUST check something the program must go on doing for a person, at the layer where a person meets it, and be named for that behavior.
- A behavior every component of a kind has MUST be one test that walks the kind's registry, placed with the kind; a test of one component MUST sit with that component.
- A test MUST start from a test scenario built through the model's own operations, as a person's edits are; only a test of reading or writing a file MAY start from a file's data.
- A new test MUST go to the model, the session or the window.
- Claude MUST work out what a failing test protected before changing it.

**MUST NOT**
- Test data MUST NOT live in `examples/`.
- A test, capture or tool MUST NOT open a window or show in the Dock.

## The kinds of test

**MUST**
- A window test MUST press keys, click and read the page through `UiDescriptionReader`, adding to the reader any question it cannot answer yet.
- A window test MUST reach its place by what is under the cursor, and assert on a named part (a field's shown value, a dialog's title).
- A tour MUST picture layout and looks only: each page kind and tab, each state that changes the look, and each built-in component, once.
- A built-in synth's control, engine or effect MUST be tested as a person plays it, through the sound the session writes (`sound_spec`) compiled and played by the backend, showing that every setting, when moved, changes the sound and that an effect is heard at full Mix.
- A written file MUST be checked by reading it back.
- A recorded answer MUST change only through `--record-approved-export-change`, in the commit that makes the change the user asked for.

**MUST NOT**
- A unit test MUST NOT reach beyond its own module's private parts.
