# Chain

A chain runs several generators in order. Use one to put the same generators
on several clips, scenes or tracks. Changing the chain changes all of them.

![The chain editor](../screenshots/chain_editor.svg)

## Applying the Generator

1. On the Generators page, press `A` and choose Chain.
2. Press `ENTER` on it, then `A` to add each generator. Make the generators
   first, on the Generators page.
3. Add the chain to the Generators field of a clip, a scene or a track.

Open `examples/learning/15_complex_gifts_chain.yml` to hear chains of
arpeggiators.

## Order

Generators run from top to bottom, and each one works on the result of the one
before. A Chords generator before an arpeggiator moves the chords, then
arpeggiates them. Two arpeggiators turn each arpeggiated note into a figure of
its own.

A chain in a list of generators runs where it is in the list. A generator that
is used twice runs twice. A chain cannot hold another chain.

## Chain Editor

| Key | What it does |
| --- | --- |
| `A` | Adds a generator |
| `ENTER` | Changes it to another generator |
| `C` | Copies it |
| `M` | Moves it. `↑↓` carry it and `ENTER` drops it. |
| `Bksp` | Removes it |
| `N` | Renames the chain |
