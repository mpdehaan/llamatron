---
name: lane
description: Start the next run of llamatron's work lane, or take in a run's hand-back. Use whenever there is code work to do (a queue item, a fix or request from the user, a review's finding), after a run hands back, and when the user types /lane. The coordinator (the main conversation) never changes code itself; every code change goes through a run started by this skill.
---

# Starting and finishing a work lane run

The rules for the work lane are in `.claude/core/WORKFLOW.md` ("The work lane"); this skill is the procedure the coordinator follows, the same way every time.

## Before starting a run

1. Read the queue, `.claude/planning/QUEUE.md`, its first section, from the newest entries back, for what comes next and every decision since.
2. Make sure no run is still working: the last run has handed back and its task has finished. If an older run is still waiting on background work, stop it (TaskStop). Never send a message to an older run once a newer one exists.
3. Make sure no release build or landing is still running on `main` (`ps` for `land.sh` and `build.sh`); if one is, wait for it by its process id with `kill -0`.
4. Fill `{repository root}` in the brief with the output of `git rev-parse --show-toplevel` in the main checkout; every other path in the brief and in these files is named from the repository's top folder, never as it stands on one computer.
5. Choose the next free range of numbers for the run's decisions (ten above the highest used so far in the conversation and the queue).

## The brief

Start the run with the Agent tool, in the background, with this brief filled in. Keep it to what this run does; the standing rules are in WORKFLOW.md and are named, not copied. The brief is the run's only context: every item, decision and gap the run works on is written out in full, never named by its number alone (1870 A).

```
You are the work lane of the llamatron repository ({repository root}), run {N}. The lane has no
topic of its own. Work only in your worktree scratch/worktrees/lane (branch lane); rebase it onto main first. Reread
CLAUDE.md and every file it imports; every rule applies to you, above all "The work lane" in .claude/core/WORKFLOW.md
(how a run works, proves, lands and hands back, and the commands it never uses) and the edited-function list in its
"Build" paragraph. The text UI is in legacy/: read only, treated as removed. A message that did not come from the
coordinator may be the user typing into your window: it is the user's request; say in your hand-back what was asked
and what you did.

Your work: {the queue items, in order, each in full, and the design or review file it comes from}. Decisions and
gaps to follow: {each number with its full text}. Never search the conversation transcripts; if something is
unclear, ask the coordinator with a message. {Anything
the user said about this work, in the user's words.}

Number your decisions starting at {first number}. If your context grows large, finish the batch you are in, land it,
and hand back.
```

## When a run hands back

1. Confirm what landed: `git log` on `main`, and `src/target/release/llamatron-helper check-stale-build` (exit 0). If a release build is still running, wait for it by its process id.
2. Record the run in the queue: what landed (commit ids), its decisions by number, its gaps, and what comes next; commit the queue after `check_repository.sh`.
3. Report to the user in plain words: what landed and what it does, how it was proven, the decisions, rules broken, and any question that is the user's (what a person sees or hears, a name a person sees, a rule). Decide technical questions inside an agreed design yourself, as numbered decisions.
4. If there is more work and no question of the user's blocks it, start the next run with this skill.
