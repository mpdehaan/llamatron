# The Genre Library: the Generator and What It Learns From

The standing rules for the genre library, each stated once, in Claude's words. The library is not part of the program:
its code, which measured a song's style for research, was retired with the Python program, and is in git history at
`py_legacy/internal_tools/analysis_and_generation/measuring/`, beside the corpus tools that used it, before the
commit that removed it (`git log --grep "The retired Python program's code is removed"`). The corpus downloader,
`user_scripts/fetch_corpus.sh`, stays for future work. Claude MUST read
this file before working on the library, a demo or a generator. This file MUST NOT name a band, an artist or a
composer, and MUST NOT quote the user.

## What It Is

| Id | Rule | |
| --- | --- | --- |
| GL1 | Readable code | The library MUST be code that a person can read, and MUST NOT be an AI model. The retired measuring code's words were in `py_legacy/internal_tools/analysis_and_generation/measuring/strings.py`, in git history. |
| GL2 | What ships | What ships MUST be something a person can read, diff and search: code, with data as named constants. The development tools MAY generate numbers from the corpus, and each number MUST record the sources it stands on. A binary or a trained model MUST NOT ship, because nobody can tell what one knows inside. Learning libraries MAY be used as instruments for development only, and MUST NOT ship. Claude MUST name a new one to the user first. |
| GL3 | The code decides | While the generator runs, nothing outside llamatron's code MAY make a choice about the song. The plan that the generator prints MUST show every choice. |
| GL4 | Where a value came from | Every value MUST say where it came from: measured from how many pieces of which source, or a recipe Claude wrote. What the code learned from data and what Claude put there MUST NOT be mixed without saying so. |
| GL5 | Generic is better | A style, an example or a remark that the user gives is a case to check the design against. Claude MUST NOT lean the library toward it. |
| GL6 | No overstating | Claude MUST NOT overstate the library's capabilities, least of all when the user asks what Claude thinks. |

## What May Be Read

| Id | Rule | |
| --- | --- | --- |
| GL7 | The corpus | The corpus MUST live in `output/corpus/`, where `user_scripts/fetch_corpus.sh` puts it, ignored by git. Nothing of it MAY be committed or shipped: no MIDI, no chart, no list of pieces. A source MUST be legal to use in the United States and in Europe, and MUST record its terms. |
| GL8 | Downloads | Claude MUST propose a download to the user first, with the site, the size and the terms. Downloads MUST be sparing, and SHOULD be archives, not crawls. Claude MUST NOT fetch a MIDI of a copyrighted work anew. |
| GL9 | Copyrighted works | Copyrighted works already in the corpus MAY be read for general statistics pooled across many works, at low trust. Their melodies MUST NOT be read: no pitch of a lead, a hook or a sung line. Notes that are plainly chords MAY be read, and the progression inferred. A lead's rhythm, density and place in the song MAY be read. Chords, drums, bass, tempo, meter, form and texture MAY be measured freely. |
| GL10 | Melodic figures | Melodic figures MUST come only from sources that are clearly in the public domain. |
| GL11 | Example sets and the user's files | An example set MUST NOT be a source for anything in the library, except the one public-domain ragtime piece. None of the user's own MIDI files MAY be a source, not even for a spot check. A file that the user offers for discussion MAY inform a decision, and nothing about it MAY be recorded. |
| GL12 | The import trial | The Import Wizard's trial (retired, in git history at `py_legacy/internal_tools/analysis_and_generation/import_trial.sh`) MAY run on the user's own folders of MIDI files (video game music and pop songs) as well as on the corpus, to judge how the import cuts songs up. This is private testing of the import only, and MUST NOT be a source for the library. A document, a commit, a test or the website MUST NOT name such a file, folder or song. Nothing of them MAY be copied into the repository, and the tests MUST NOT read them. The reports MUST stay in `/tmp/claude/llamatron/import_trials/`. |
| GL13 | Metadata | From any source, its metadata MAY be read as well as its notes: form labels, key annotations, style labels. |
| GL14 | Nothing fetched by tests | Tests, and scripts that the suite runs, MUST NOT fetch anything. |

## Learning From Imperfect Data

Every dataset has errors.

| Id | Rule | |
| --- | --- | --- |
| GL15 | Sources measured alone | A source MUST be measured on its own before it is pooled. Only its sound fields MAY be used. Each finding MUST record the sources it stands on. |
| GL16 | A faulty field | A source with a known fault in one field MUST be left out for that field alone, and MUST NOT be thrown away whole. |
| GL17 | Weights | Scholarly sources MUST count fully, recorded performances nearly so, and crowd-made sources below half. Where crowd-made files are all that a kind of music has, that kind MUST be learned from them, at their low weight, and the result MUST say so. One kind's norms MUST NOT stand in for another's. |
| GL18 | Identities | The same creator spelled differently across sources MUST be resolved to one identity before anything is merged or counted (as the retired `py_legacy/internal_tools/analysis_and_generation/corpus/identities.py` did, in git history). |

## Licenses Travel With Knowledge

| Id | Rule | |
| --- | --- | --- |
| GL19 | What a result owes | Any tool that makes music from this knowledge MUST be able to tell the person what the result owes: whether it may be used commercially, and what attribution it needs. Every source MUST therefore record its terms, and every value generated from sources MUST record which sources. |

## Ideas Saved for the Generator

- **Balancing with sliders.** A style is a network of traits that pull on one another, and making or adjusting a song balances
  them; the person sets how much each matters, with no AI model inside.
- **Players that listen.** Simulated players, each producing a part while reacting to the others: trading, answering, comping
  under a soloist, vamping until a cue, laying out, building together.

## Process

| Id | Rule | |
| --- | --- | --- |
| GL20 | Not on the website | Nothing of the genre library MAY go on the website until the user says so. |
| GL21 | Strings | A string MUST stay in the library only when code acts on what it says. |
