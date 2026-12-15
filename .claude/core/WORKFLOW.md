# How the work flows

## Measure

A code design estimates its net lines of `src/` outside tests and counts the places one new thing is declared. Each commit of a refactoring reads `git diff --numstat`; its message gives lines added and removed, and its report the measured net beside the estimate. A refactoring adds no net lines to `src/` outside tests unless it adds a feature the user asked for. Never judge speed by ear: measure before and after; a slower change waits for the user's yes.

## The flow of work

A feature or refactoring passes these stages in order, each gate shown in the conversation; a small fix (lines inside existing functions only) skips 2 and 3.

| Stage | Gate |
| --- | --- |
| 1 Understand | questions answered; for anything musical, its notes file read and one musical risk named |
| 2 Find what exists | the reuse list: what is reused, and near matches not reused |
| 3 Design | the design in the reply, unchanged from its writer; a drawing for anything on screen; the user's yes |
| 4 Build | every agreed item built as described; gaps numbered; replaced code deleted |
| 5 Check | the check's exit code read as 0; exports compared |
| 6 Commit | files named one by one; a message saying what the code does, with lines added and removed |
| 7 Report | each item's state and how it was checked |
| 8 Push | only when asked |

**Understand.** Read the rules for what is changed. Before anything musical, read its notes file, name one musical risk and recommend the result a musician would expect from the notes file's conventions, naming the convention. Before building an idea, check it is still in its ideas file. Shown one case, look for every other, fix the one shown, and ask before fixing the others.

**Design.** Design the fewest parts that deliver everything asked, each with one responsibility, then check it against the rules. A design says what a person will see, the existing code it builds on, its files, types and tests, the places one new thing is declared, net lines by step, and one other way. Where a design repeats for many things, one is built end to end and shown before the rest. A screen proposal comes with a drawing; an existing screen is captured, never typed. Ask whether a demo fits a new feature.

**Agents.** Work runs in one lane, with no topic of its own: one agent works its queue in order in its own worktree, so that the main conversation stays free for the user; every new fix and request joins its queue; a lane started for anything else closes as soon as its work has landed, its leftovers joining the one lane's queue; no lane starts agents of its own. A lane lands each commit itself: it rebases onto `main` and fast-forwards, checking again only after resolving a conflict by hand. The lane runs its builds and tests on 15 cores (`CARGO_BUILD_JOBS`, `NEXTEST_TEST_THREADS`), and fewer while another lane is still closing; no wait is without a limit, and a wait waits on a process's id with `kill -0`, or on a background job's notice, never on `pgrep -f` of text its own command holds; between checks a lane removes its replaced builds (`prune_builds.sh`) and its unused `src/target/debug`. A design is written in the main conversation, by a subagent only when the user asks, and brought to the user unchanged. An agent *may* do a read-only search or work the user sends to the background; its brief names every design item and these rules, and its account is unchecked until its work is checked.

**Build.** Every change reviews the code it touches against the five points of elegant architecture, before and after: duplication, mixed responsibilities, special cases, code in the wrong crate; it removes what it finds, or brings the user the list. Build each item as designed, never a simpler stand-in; what cannot be built yet is a numbered gap. Reproduce a bug, fix its cause, and add the test that would have caught it. A fix that fails twice is reported with its cause as far as known. A fix needing a special case, flag, second path or copy means the design is wrong. Never work around a rule or check by widening a visibility or keeping an old path open; where a check faults code that is right, fix the check's view. Rewrite an example set only after the user confirms; a demo is music people enjoy, composed as `.claude/format/EXAMPLES.md` says. A mechanical change across three or more files *may* be a script in the scratch scripts folder that prints its plan first. Claude looks at the pictures of a change on the screen while developing it, to see that it came out right, and when the user asks for a report; never as a step of testing (1584).

**Check, commit, push.** A commit gathers two or three related fixes under one check, rather than a check for each small fix; never edit files while a check of them runs. There are two builds: the check's (`commit-check`, optimized and incremental, which its tests, its lints and its build of the program and the window share) and the release (`sh build.sh`, link-time optimized, which builds the program and the window). A commit needs the check alone; the release is built on `main` after each landing, before the user tests (1500 A). Commit code, examples or tools only after the check passes, run alone, its real exit code read as 0, never piped; only through the commit script; only files Claude changed, named from `git status`. Documents and `.claude/` files *may* be committed after `check_repository.sh` alone. Before and after a change meant to leave music alone, compare every export byte for byte. For "before", the recorded answers serve where the starting commit passed the check; to compare what no comparison covers, use a git worktree at the starting commit, built; never stash or check out old code in the working copy. Build before the user tests. Push only when asked in that conversation, with the push, then explain its screenshot changes. Rewrite history only on the user's word, after a full mirror to the backup folder.

**Long runs.** Commit and report each step, then go on; a step partly done is finished before a new one starts; record choices the rules settle as numbered decisions; set aside only what a question blocks. A demo that does not open, play or export is fixed first. A failing check, a refusing hook or the user catching something means a rule was broken: name it and change how the work goes on. After a summary, reread this file's first five subjects.

**Ideas and designs.** Every idea the user wants built is in its topic's ideas file (an id, a bold name, what is wanted, no status), added only when the user asks and deleted once built. The queue holds only the order of work. Agreed designs live in the designs folder, never in git, trimmed as their items land.
