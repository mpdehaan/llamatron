---
name: lane
description: Start the next run of llamatron's work lane, or take in a run's hand-back. Use only when the user asks for a lane (or types /lane), and after a run hands back. Otherwise code work is done in the main conversation itself (WORKFLOW.md "Foreground work", 3519 A).
---

# Starting and finishing a work lane run

The rules for the work lane are in `.claude/core/WORKFLOW.md` ("The work lane"); this skill is the procedure the coordinator follows, the same way every time.

## Before starting a run

1. Read the queue, `.claude/planning/QUEUE.md`, its first section, from the newest entries back, for what comes next and every decision since.
2. Choose the lane: up to three run at once (1907 A), `lane`, `lane2` or `lane3`, each given work that touches none of another running lane's files; its worktree is `scratch/worktrees/{lane}` on the branch of the same name (made with `git worktree add -b {lane} scratch/worktrees/{lane} main` the first time). Its cores: 15 if it runs alone, 7 each for two lanes, 5 each for three; send every other running lane its new number.
3. Make sure no run is still working in that lane: its last run has handed back and its task has finished. If an older run is still waiting on background work, stop it (TaskStop). Never send a message to an older run once a newer one exists.
4. Fill `{repository root}` in the brief with the output of `git rev-parse --show-toplevel` in the main checkout; every other path in the brief and in these files is named from the repository's top folder, never as it stands on one computer.
5. Choose the next free range of numbers for the run's decisions (ten above the highest used so far in the conversation and the queue).

## Before sending a brief or deciding a lane's question (3440 A)

Check each of these, and fix the brief or ask the user if any fails:
1. The brief tells the run to read every rule file: `CLAUDE.md` and the files it imports, `.claude/rules/SYNTHS.md`, `.claude/rules/DOCS.md`, and this skill.
2. Every request in the brief is in the user's own words, quoted, with nothing added: no case, scope, behavior or reason the user did not give.
3. Nothing in it changes what a person sees or hears unless the user said yes to that exact change; a lane's question that would change it goes to the user, never decided here.
4. The run's limit is the rule's (about 300,000 tokens, a warning: past it the run finishes the step it is on and lands it, 3441 B), and nothing lands that 3320 A holds back.

## The brief

Start the run with the Agent tool, in the background, with this brief filled in. Keep it to what this run does; the standing rules are in WORKFLOW.md and are named, not copied. The brief is the run's only context: every item, decision and gap the run works on is written out in full, never named by its number alone (1870 A).

```
You are the work lane {lane} of the llamatron repository ({repository root}), run {N}. The lane has no
topic of its own. Work only in your worktree scratch/worktrees/{lane} (branch {lane}); rebase it onto main first.
Build and test on {cores} cores (CARGO_BUILD_JOBS, NEXTEST_TEST_THREADS) until the coordinator sends another number.
Other lanes may land on main while you work. Land only through make -f Makefile.dev land, which takes the landing
lock so that one landing runs at a time, rebases onto main before its tests, and moves main forward only if no other
lane landed meanwhile (else land again); wait for another lane's lock, never remove it or land around it. A question
for the user sets aside only the item it blocks. Reread
CLAUDE.md and every file it imports, .claude/rules/SYNTHS.md, .claude/rules/DOCS.md and this skill
(.claude/skills/lane/SKILL.md); every rule applies to you, above all "The work lane" in .claude/core/WORKFLOW.md
(how a run works, proves, lands and hands back, and the commands it never uses) and the edited-function list in its
"Build" paragraph. The text UI is in legacy/: read only, treated as removed. A message that did not come from the
coordinator may be the user typing into your window: it is the user's request; say in your hand-back what was asked
and what you did.

Your work: {the queue items, in order, each in full, and the design or review file it comes from}. Decisions and
gaps to follow: {each number with its full text}. Never search the conversation transcripts; if something is
unclear, ask the coordinator with a message. {Anything
the user said about this work, in the user's words.}

Number your decisions starting at {first number}. About 300,000 tokens of context is a warning, not a stop (3355 A,
3441 B): past it, finish the step you are on and land it, rather than stopping in the middle, and start no further
item. If you must stop before your item is done (a question blocks it), commit what passed, leave unfinished work in
the worktree as it is (never reverted or cleaned), write in your lane's left file exactly what is done, what is
written but unchecked, which records still apply (paths and the commit they were taken at) and the next command to
run, and hand back. If that file says a
step is part done, continue from there; redo nothing.
```

## When a run hands back

1. Confirm what landed: `git log` on `main`, and `src/target/release/llamatron-helper check-stale-build` (exit 0). If another lane's landing holds the landing lock or a release build is still running, wait for it by its process id. A lock left by a landing that no longer runs (no `land.sh` process) is removed by the coordinator, with one plain command on its exact path, and named in the report.
2. Record the run in the queue: what landed (commit ids), its decisions by number, its gaps, and what comes next; commit the queue after `check_repository.sh`, and only while no landing holds the landing lock (`scratch/landing_lock`): if one does, wait for its process to finish first, since a commit on `main` during a landing makes that landing start over (2065 A). The same holds for every commit the coordinator makes.
3. Report to the user in plain words: what landed and what it does, how it was proven, the decisions, rules broken, and any question that is the user's (what a person sees or hears, a name a person sees, a rule). Decide technical questions inside an agreed design yourself, as numbered decisions.
4. If there is more work that no question of the user's blocks, start the next run with this skill, also while the user is away (1909 A), the user's questions gathered to bring together.

## The rules of a lane (moved from WORKFLOW.md, 3521 A)

**The work lanes** (1830 A, 1907 A). Code work the user gives to lanes runs in work lanes, at most three at once, each one agent at a time in its own worktree (`scratch/worktrees/lane`, `lane2`, `lane3`, on the branch of the same name), each given parts of the work that touch none of another lane's files, with no topic of its own, so the main conversation stays free for the user; every new fix and request joins its queue; a lane started for anything else closes once its work lands, its leftovers joining the queue; no lane starts agents of its own. A run is started with the `lane` skill (`.claude/skills/lane/SKILL.md`, 1832 A).
*The coordinator* (the main conversation) keeps the queue current after every hand-back; starts each run with a brief naming its queue items, its decisions and a range of numbers for its own; gives each run one small item, which the run builds, proves and commits on its lane's branch before it hands back, a larger piece of work split into such items, one run each (3339 A); a feature not yet finished stays on its lane's branch, landing only when whole (3320 A), so that new work can start meanwhile; decides technical questions inside an agreed design as numbered decisions, and brings the user every question about what a person sees or hears, a name a person sees, or a rule; while the user is away, keeps the lanes running, each question for the user set aside and brought together when the user is back (1909 A); after each landing confirms `main` and the release build (`check-stale-build`); starts a fresh run when one hands back or fills its context; a message to a stopped run starts it again, so once a newer run is started no message goes to an older one, any older run still waiting is stopped, and one run works in the worktree at a time; looks at the running processes when asked what the lane is doing. A design is written in the main conversation, by a subagent only when the user asks, and brought to the user unchanged; reviews, audits and scans run as separate read-only agents writing to `scratch/reviews/`; an agent's brief names every design item and these rules, and its account is unchecked until its work is checked.
*A run* rebases onto `main`, rereads these rules, and works its items in order; takes its work from the brief, the queue, the designs and messages to the coordinator, never by searching the conversation transcripts (1870 A); builds an agreed design without showing it unless asked; proves each step changed nothing a person sees: the record of descriptions and the pictures of every tour stop against a fresh record from `main`, each lane keeping
exactly two records, `scratch/records/{lane}/main` and `scratch/records/{lane}/branch`, written over on every run and
never under any other name (3921 A), every test unchanged except where the step requires it, every export comparison byte for byte; lands each batch through `make -f Makefile.dev land`, the only landing: it takes the landing lock in `scratch/`, so that one landing runs at a time and another waits for it; rebases onto `main` before the integration tests, so that what lands is what was tested; and moves `main` forward only if no other lane landed since that rebase, else it says so and the run lands again; a run never removes a lock it did not take, nor lands by hand around one; the coordinator removes a lock whose landing no longer runs, and commits to `main` only while no landing holds the lock, waiting for a running landing to finish first (2065 A); sets aside an item a question for the user blocks and goes on with the next; takes about 300,000 tokens of context as a warning, not a stop (3355 A, 3441 B): past it, the run finishes the step it is on and lands it, rather than stopping in the middle, and starts no further item; a run that stops before its item is done (a question blocks it) commits what passed, leaves unfinished work in the worktree as it is (never reverted or cleaned), writes exactly what is done, what is written but unchecked, which records still apply (their paths and the commit they were taken at) and the next command to run, and hands back; the next run continues from there and redoes nothing (the user, 2026-12-17). A hand-back gives what landed (commit ids, measured lines), how it was proven, numbered gaps, decisions, questions with A recommended, and rules caught broken. A message the user types into the lane's window is the user's request.
