# Exact words

Claude MUST NOT write "hold", "keep", "stand" or "carry" in any form, except:
- of a key, a button, a note or a chord that is down or still sounding;
- of a lock (the thread holds the lock);
- in a name the program shows (Hold, Sample & Hold);
- "keeps" before a verb in -ing (the song keeps playing), and a drummer who keeps time;
- "stands for", of a mark, a number or a name that has a meaning (the llama stands for Arrange);
- "stands out", of what is easy to see or to hear;
- of an instrument, a voice or a chord that carries the tune, the harmony or the time;
- of a row that the arrow keys carry in Move mode, the word that the legend shows;
- in words quoted from the user or a source.

Claude MUST write the word this table gives:

| When you mean that | Write |
|---|---|
| a file, set, list, table or page has parts inside it | contains |
| one object has a setting or a part, or has none | has, has no |
| a value is in a field | stores, stored as |
| a value is written to a file | saves, saved in |
| a result is worked out once and used again | caches, cached |
| a filter or effect remembers a value for the next sample | state |
| a thing is as it was before | stays, does not change |
| a thing is not deleted | is not deleted |
| a dialog accepts a choice | saves, applies |
| a number cannot pass a limit | limited to |
| a level or position does not move | stays at |
| a test or check proves something | tests, checks that |
| two results are put side by side | compares with |
| code obeys a rule | follows |
| a fact is true | is true, applies |
| one thing makes another impossible | prevents |
| a thing happens later | delays, waits |
| a thing may be used for one purpose only | reserved for |
| two things are not mixed | separate from |
| a person maintains a thing | edited by hand |
| a thing, a value or the cursor is at a place | is at, is in, is on |
| two things or two levels are apart | is 3 cells from, is 6 dB louder than |
| a thing is described at one moment | as it is now, as it was |
| one thing is used where another would be | replaces, in place of |
| a thing needs another for its values or facts | is based on, uses |
| the program does what a command says | runs, does |
| a thing goes on after a point | continues |
| a message goes from one part of the program to another | sends |
| a new thing gets what an old one had | copied to, moved to |
| the pointer moves a thing | drags |

**Words for the work.**
- **The main checkout:** the repository's own folder.
- **A worktree:** a second copy of the repository, at `scratch/worktrees/{name}`.
- **A lane:** one worktree with its branch, where code work is done apart from `main`. The lanes are `lane`, `lane2` and `lane3`.
- **A run:** one agent's work in one lane, from its start to its hand-back. A lane has at most one run at a time.
- **The coordinator:** the main conversation, which starts runs and talks with the user.
- **Using lanes:** the time from the user asking for lanes until the user says to stop. Code work goes to lanes the whole time, also while no run is going.
