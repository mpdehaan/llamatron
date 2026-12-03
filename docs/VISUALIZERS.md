# Visualizers

A visualizer is a moving picture drawn from the notes as a song plays. It
shows on Arrange in place of the clips, and can be recorded as a video
([Recording](RECORDING.md)).

[A video of the visualizers playing a
song](https://www.youtube.com/watch?v=yt9NffJ1HF4) is on YouTube.

## Visualizer Controls

At least one track has to be able to sound. On Arrange:

| Key | What it does |
| --- | --- |
| `Z` | Shows the first visualizer, then the next, then the clips |
| `[`, `]` | Shows the previous or next visualizer |
| `ESC` | Shows the clips |

Play the song with `Space` on the corner before or after showing one.

Choose which visualizer is first, and hide any of them, on the File/Global
page. A song can choose its own first one on the Song page.

## Modes

| Mode | What it shows |
| --- | --- |
| Lava lamp | A drifting blob of color for each track, which ripples with its notes |
| Piano roll | Each note as a bar rolling to the left, with a color for each track and lanes for drums |
| Spectrum | A bar for each band of pitches, low notes at the left, as high as the notes are loud |
| Plasma | Waves of color blended from the colors of the playing tracks |
| Cycle | Each of the others in turn, every fifteen seconds |

These are coming back in a later version: Llamas, Hypercube, Pipes, Maze,
Mystify, Laser Llama, Mandelbrot and Digital rain.

Each track has the same color in every mode. A larger window shows more
detail. Full color needs a terminal that supports it, and other terminals show
the nearest colors.

## Launching and Recording

Start a set playing with a visualizer:

```
./llamatron.sh examples/by_genre/electronic/edm_density.yml --visualizer lava_lamp
```

The names are `lava_lamp`, `piano_roll`, `spectrum`, `plasma` and `cycle`. Run
`./llamatron.sh --list-visualizers` to list them.
