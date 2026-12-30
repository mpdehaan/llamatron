---
paths:
  - "src/**"
  - "development/**"
---

# Testing

How each check works, and which tests run at which level, is in `development/developer_docs/TESTING.md`; the check and the landing run them.

## Every test

**MUST**
- Tests MUST describe ideal behavior and proper error handling. They MUST NOT test that things are not an old way that was changed or removed.
- A test MUST check something the program must go on doing for a person, and be named for that behavior. A rule with many cases (what an edit stores, where a note ends, which choices a list offers) MUST be tested with every case in the crate that decides it, and through the window with one case, which shows that a key or a click reaches it.
- The cases of one rule MUST be one table, a row a case, with the expected value written in the row; a test MUST reach its start through the one table of starts.
- Claude MUST NOT add a test unless the user said yes to that test, in a design or in the conversation. Claude says what fault it would find.
- A part gets one test for each thing that can go wrong with it, never one for each case or setting of it. Whether the strings of the Guitar ring when they should, and stop when they should, is one test, however many settings change how they ring. Before asking for a test, Claude MUST look for the one that covers that problem already, and change that one instead.
- A test of a sound MUST check only what is wrong in any sound: silence, a wrong pitch, a click, a note that never ends, a level that runs away, or a setting that does nothing. The tests that go through every instrument and effect check this, and a new one is added to their lists.
- Whether a sound is good, or true to what it models, is for the user's ear. Claude MUST NOT write a test of it. Claude says what it changed and gives the user a file to listen to.
- A test of the window MUST check what a key, a click or a setting does, never where a thing is or how it looks.
- A test that fails because of a change the user asked for is changed or deleted in that change.
- A test MUST check what a person hears, sees or gets, not a number inside the code. A test that compares the program's result with the same code's own result (a picture with the function that draws it) MUST NOT be the only test of that result.
- Where a test checks the same thing for every item of a list in the code, such as every effect, every filter or every preset, it MUST be written once and go through that list, and each item MUST be shown as a test of its own, with the name of the item. A test of one item alone MUST be in the folder of that item.
- A test MUST start from a test scenario built through the model's own operations, as a person's edits are; only a test of reading or writing a file MAY start from a file's data.
- A new test MUST go to the model, the session or the window.
- Claude MUST work out what a failing test protected before changing it.
- A tool under `development/` MUST have a test only where a mistake in it would go unseen and let a fault into the program or lose work. Nothing MUST test how the tests themselves are run or timed.

**MUST NOT**
- A test MUST NOT be written to show that a removed thing, an old fault or an unlikely behavior is not there. A thing that moved is tested where it is now, never where it was.
- Test data MUST NOT live in `examples/`.
- A test, capture or tool MUST NOT open a window or show in the Dock.

## The kinds of test

**MUST**
- A window test MUST press keys, click and read the page through `UiDescriptionReader`, adding to the reader any question it cannot answer yet.
- A window test MUST reach its place by what is under the cursor, and assert on a named part (a field's shown value, a dialog's title).
- A tour MUST picture layout and looks only: each page kind and tab, each state that changes the look, and each built-in component, once.
- A test that visits every page MUST be a check of the page walk, or MUST visit one page of each kind.
- A test of a picture MUST say what a person reads from it: what it shows, which axis does not change, and the least change a person can see.
- A written file MUST be checked by reading it back.
- A recorded answer MUST change only through `make -f Makefile.dev check RECORD='STEP ...'`, in the commit that makes the change the user asked for.

**MUST NOT**
- A unit test MUST NOT reach beyond its own module's private parts.
