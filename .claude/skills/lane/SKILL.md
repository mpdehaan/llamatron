---
name: lane
description: Start the next run of llamatron's work lane, or take in a run's hand-back. Use whenever there is code work to do (a queue item, a fix or request from the user, a review's finding), after a run hands back, and when the user types /lane. The coordinator (the main conversation) never changes code itself; every code change goes through a run started by this skill.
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
