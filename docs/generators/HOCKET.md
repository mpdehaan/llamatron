# Hocket

A hocket shares one track's melody among several tracks, which take turns
playing its notes. Try four tracks with four sounds trading a lead line.

![A hocket's settings, naming its source
track](../screenshots/hocket_editor.svg)

## Applying the Generator

1. Make a track that plays the melody. Turn on its Mute in the track editor,
   so that only the other tracks are heard.
2. Make the tracks that will share it, and give each a pattern of rests.
3. On the Generators page, add a Hocket and choose the melody's track with
   Source track.
4. Add the hocket to a chain, and add the chain to the clips on the sharing
   tracks.

Open `examples/learning/17_hocket_shanty.yml` to hear four voices.

## Turn Order

Tracks take turns from left to right, as they are in the song. With four
tracks, each plays every fourth note. Rests do not count as turns. A chord
goes to one track.

Notes keep their pitch, timing, length and velocity. The sharing track's
groove, Rush and Drag move them. Its Transpose, and generators after the
hocket in its chain, do not change them.

A sharing track also plays the notes of its own pattern, so use a pattern of
rests to hear only the hocket.

## Settings

| Setting | What it does |
| --- | --- |
| Name | Renames the hocket, with `ENTER` |
| Source track | The track whose notes are shared |
| Restart | When the turns start again with the first track. "every clip" is the default, and starts again with each clip of the source track. See [Restart](../GENERATORS.md#restart). |
