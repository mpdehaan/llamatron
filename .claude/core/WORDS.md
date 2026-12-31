# Exact words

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
- **A lane:** one worktree with its branch, where code work is done apart from `main`. At most one lane is open at a time.
- **A run:** one agent's work in one lane, from its start to its hand-back. A lane has at most one run at a time.
- **The coordinator:** the main conversation, which starts runs and talks with the user.
