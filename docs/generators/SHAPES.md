# Shapes

Shapes changes how many notes play, how loud they are and how long they sound,
over a section. Use it for builds, crescendos and breakdowns.

![A Shapes generator's settings](../screenshots/shapes_editor.svg)

## Applying the Generator

Set Density and Articulate for one scene or clip on its Shapes tab. To use the
same shapes in several places, add a Shapes generator to their
Generators fields.

| Demo | What it shows |
| --- | --- |
| `examples/by_genre/electronic/edm_density.yml` | Builds and breakdowns with Density |
| `examples/learning/14_bolero_swell.yml` | Harder downbeats with Swell accent |
| `examples/learning/13_acid_articulate.yml` | Short to long notes with Articulate |

## Settings

Each shape has Start, End, Over and Then, described in
[Generators](../GENERATORS.md#shapes). `Space` or `ENTER` opens a shape's
section, which is closed by default. Restart stands above the sections and is
always shown.

| Shape | What it changes | Range |
| --- | --- | --- |
| Density | How many notes play. The weakest notes of the bar are removed first. At 50% the sixteenths are gone, and at 25% only beats are left. | 0% to 100% |
| Swell | How loud notes are | 0% to 200% |
| Articulate | How long notes sound. A longer note stops where the next one starts. | 10% to 200% |

| Setting | What it does |
| --- | --- |
| Swell accent | Makes beats louder, up to 50% |
| Restart | When the shapes start over. See [Restart](../GENERATORS.md#restart). |

A shape with no Start or End changes nothing. Swell multiplies with the
Velocity of the scene and the clip. To fade one scene, use its
[velocity ramps](../SCENES.md#velocity-and-velocity-ramps).
