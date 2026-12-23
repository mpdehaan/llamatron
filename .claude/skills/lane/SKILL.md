---
name: lane
description: Start the next run of llamatron's work lane, or take in a run's hand-back. Use only when the user asks for a lane (or types /lane), and after a run hands back. Otherwise code work is done in the main conversation itself.
---

# Work lanes

A *lane* is one agent at a time working in its own git worktree, `scratch/worktrees/{lane}` on the branch `{lane}`; the lanes are `lane`, `lane2` and `lane3`. A *run* is one agent's work in a lane. The *coordinator* is the main conversation. Every rule of `CLAUDE.md` and the files it loads applies to a run.

## The coordinator

**MUST**
- Before a run, the coordinator MUST read the queue, `../llamatron_designs/QUEUE.md`, from its newest entries back.
- The coordinator MUST treat the three lanes as one pool, none with a subject of its own, and give each lane that comes free the next item of the queue that touches none of another running lane's files.
- An item in the queue is approved unless it is marked as a question or as a scan's finding. The coordinator MUST start an approved item without asking. The coordinator MUST NOT start an item marked as a question or a finding until the user has answered it. Where the queue and the designs do not say enough, the coordinator MUST ask the user, and go on with the other items.
- The coordinator MUST give all code work to runs: writing and changing code, testing, committing, landing, joining finished changes, and finding why a check or a landing failed. Work that comes while every lane is busy waits in the queue.
- The coordinator MUST do only what the conversation needs: answer the user, read what an answer needs, write the queue, the ideas files and the designs, start runs and take in their hand-backs, and commit the rule changes the user agreed to.
- The coordinator MUST make a lane's worktree the first time with `git worktree add -b {lane} scratch/worktrees/{lane} main`.
- The coordinator MUST have at most three lanes open for work on code, open each with `llamatron-helper open-lane` before its run starts, and close it with `llamatron-helper close-lane` once its run has handed back. A lane that is paused MUST leave its commits and changed files in its worktree and write what remains in `scratch/reviews/{lane}_left.md`. An agent that only reads MUST NOT build or test.
- The coordinator MUST go to a lane's worktree, in a call of its own, before starting or resuming its run, since a run works in the folder the coordinator is in then.
- The coordinator MUST give each run its cores (15 for one lane, 7 each for two, 5 each for three) and send every running lane its new number when a lane starts or stops.
- The coordinator MUST see that a lane's last run has handed back and its task finished, stop (TaskStop) an older run still waiting on background work, and never message an older run once a newer exists, since a message starts it again.
- The coordinator MUST give each run a whole job, a list of like changes being one job; where a run's context runs out, the lane's next run goes on from `scratch/reviews/{lane}_left.md`.
- The coordinator MUST give each run a free range of numbers for its decisions, ten above the highest used in the conversation and the queue.
- The coordinator MUST start a run with the Agent tool, in the background, with the brief below, every item, decision and gap written out in full.
- The coordinator MUST quote the user's exact words for each request in every brief and message to an agent, whether a lane's run, a review or a study.
- The coordinator MAY elaborate on the user's words, and add things for the agent to look for. The coordinator's words MUST NOT reduce the meaning of the user's words.
- The coordinator MUST bring the user every question about what a person sees or hears, a name a person sees, or a rule, and decide technical questions inside an agreed design itself, as numbered decisions.
- On a hand-back, the coordinator MUST confirm what landed: `git log` on `main`, and `src/target/release/llamatron-helper check-stale-build` exiting 0.
- The coordinator MUST record each run in the queue: what landed (commit ids), its decisions by number, its gaps, and what comes next.
- The coordinator MUST report to the user in plain words: what landed and what it does, how it was proven, the decisions, rules broken, and the user's questions.
- The coordinator MUST start the next run while work remains that no question of the user's blocks, also while the user is away, bringing the user's questions together afterwards.
- While lanes run, the coordinator MUST send a bug to a worktree at once: a new lane's, or any lane's that reaches a stopping point.
- The coordinator MUST run reviews, audits and scans as separate read-only agents that write to `scratch/reviews/`, and treat an agent's account as unchecked until its work is checked.
- The coordinator MUST write a design in the main conversation and bring it to the user unchanged.
- A subagent MAY write a design when the user asks.

**MUST NOT**
- The coordinator MUST NOT run two runs in one worktree.
- The coordinator MUST NOT build, run the check, land, or edit a file under `src/`, `development/` or `examples/`.
- The coordinator MUST NOT commit to `main` while a landing holds the landing lock.

## A run

**MUST**
- A run MUST work only in its worktree, rebase it onto `main` first, and reread the rule files.
- A run MUST take its work from the brief, the queue, the designs and its messages with the coordinator, and work its items in order.
- A run MUST build and test on the cores the coordinator gave it (`CARGO_BUILD_JOBS`, `NEXTEST_TEST_THREADS`).
- A run MUST prove each step changed nothing a person sees but what it requires, by every export comparison byte for byte and by its record of the window (`llamatron-helper record-window`) compared with a fresh one of `main` (`compare-records`), stored only as `scratch/records/{lane}/main` and `scratch/records/{lane}/branch`, written over on every run.
- A run MUST check with `pwd` that it is in its worktree, then commit with a call that starts with `development/scripts/commit.sh` and has the path of each file typed out, with no `$(...)`, variable or `*` and nothing joined to it; if it is elsewhere, it MUST hand back without committing. A run MUST look up every number and name in a commit message before that call.
- A run MUST wait for another lane's landing lock.
- A run MUST set aside an item a question for the user blocks, and go on with the next.
- A run that stops before its item is done MUST commit what passed, leave unfinished work in the worktree as it is, and write in `scratch/reviews/{lane}_left.md` what is done, what is written but unchecked, which records still apply (their paths and commit), and the next command to run.
- A run MUST continue from that file where it says a step is part done.
- A hand-back MUST give what landed (commit ids, measured lines), how it was proven, numbered gaps, decisions, questions with A recommended, and rules caught broken.
- A run MAY build an agreed design without showing it again.

**MUST NOT**
- A run MUST NOT start agents of its own.
- A run MUST NOT have a topic of its own: every new fix and request joins the queue.

## The brief

```
You are the work lane {lane} of the llamatron repository ({repository root}), run {N}. Work only in your worktree
scratch/worktrees/{lane} (branch {lane}); rebase it onto main first. Build and test on {cores} cores
(CARGO_BUILD_JOBS, NEXTEST_TEST_THREADS) until the coordinator sends another number. Reread CLAUDE.md, every file it
loads, .claude/rules/SYNTHS.md, .claude/rules/DOCS.md and .claude/skills/lane/SKILL.md: every rule applies to you,
above all "A run" in the skill.

Your work: {the queue items, in order, each in full, and the design or review file each comes from}. Decisions and
gaps to follow: {each number with its full text}. {Anything the user said about this work, in the user's words.}

The words quoted from the user are the request. The coordinator's words may elaborate on them and add things to look
for, and never reduce their meaning. Where the coordinator's words, a plan or a design ask for less than the user's
words do, follow the user's words and report the difference.

Number your decisions starting at {first number}.
```

`{repository root}` is the output of `git rev-parse --show-toplevel` in the main checkout; every other path is named from the repository's top folder.
