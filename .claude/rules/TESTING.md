---
paths:
  - "src/**"
  - "development/**"
---

# Testing

How each check works, and which tests run at which level, is in `development/developer_docs/TESTING.md`; the check and the landing run them.

## Which test a change gets

A *behavior* is one thing the program does for a person, which the guide says or could say in one sentence: what a key or a click does, what a setting changes, what a pattern plays, what a file contains.

**MUST**
- For each change, Claude MUST answer these four questions in order and stop at the first that applies.
  1. Does the change add or alter a behavior? Where it does not (a look, a place, a word, a color, a tuned value of a sound, a thing removed), it gets no test. A look is judged from a picture, and a sound by the user's ear.
  2. Is the behavior one item of a list in the code that a test already goes through (an engine, an effect, a setting, a page, a preset)? Then the item is in that list, and Claude adds nothing.
  3. Does a test already ask about this behavior or one beside it (the other keys of the same page, the other choices of the same setting)? Then Claude changes that test in the same commit: a row added, altered or removed, or an assertion added to a walk that already passes that place.
  4. Otherwise the behavior is new and nothing tests anything near it. Claude writes one test of it, named for the behavior, and names it in the design or the hand-back with the fault that it would find.
- The reason for a test or a row MUST be the behavior. That the user asked for something, corrected something, or that a fault was fixed is never the reason. After a fault, Claude asks which behavior had no row and adds that row. It does not test the circumstances of the fault.
- A row MUST be added only where the rule gives a different kind of answer from every row there is: the first, the last and one between of a range, each branch of a choice, and a value that is refused. Never a row for each value.
- A rule's cases MUST be tested in the crate that decides the rule, as one table. Through the window, one row shows that the key or the click reaches it.
- A part gets one test for each thing that can go wrong with it, never one for each case or setting of it. Whether the strings of the Guitar ring when they should, and stop when they should, is one test, however many settings change how they ring.
- A check that Claude makes by pressing keys, clicking and reading the page MUST be written as rows or assertions of a window test or a walk. A list of steps whose result is read once and thrown away is not written.
- A test passes or fails by what it asserts. No test's result depends on Claude looking at a picture.
- Claude MUST say for each new test and each new row how long it takes where that is over a second.

## Every test

**MUST**
- Tests MUST describe ideal behavior and proper error handling. They MUST NOT test that things are not an old way that was changed or removed.
- The cases of one rule MUST be one table, a row a case, with the expected value written in the row; a test MUST reach its start through the one table of starts.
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
- A window test or a walk MUST find each thing it uses by the words a person reads on it (a field's label, a row's words, a button's name, a dialog's title), through one finder that fails with those words where the thing is not on the page. It MUST NOT reach a thing by a counted number of arrow presses or by a position, except in a test of the arrows themselves. It asserts on what the thing found shows.
- A tour MUST check the layout rules at every stop. It MUST take a picture only at a stop that the table of the guide's screenshots names, or that shows a kind of look that no other picture shows. Things that one piece of code draws (the panel of every drum, every size of type) get one picture, of the one where the room is least.
- A test that visits every page MUST be a check of the page walk, or MUST visit one page of each kind.
- A test of a picture MUST say what a person reads from it: what it shows, which axis does not change, and the least change a person can see.
- A written file MUST be checked by reading it back.
- A recorded answer MUST change only through `make -f Makefile.dev check RECORD='STEP ...'`, in the commit that makes the change the user asked for.

**MUST NOT**
- A unit test MUST NOT reach beyond its own module's private parts.
