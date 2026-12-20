# Texture Space

An enormous space, far larger than any room, for turning a simple sound into
an ambient wash. Its tail can last for minutes, rise like a reversed reverb
before it falls, climb in octaves, or hold still for as long as wanted. It
makes the instrument stereo. Each instrument's space moves a little
differently.

![Texture Space in FX 1 on the FX tab](../../screenshots/effect_texture_space.png)

| Setting | What it does |
| --- | --- |
| Decay | To the right of the middle, how long the tail takes to die away, from 0.5 s to 120 s. To the left, a swell that rises from nothing and peaks after its time, from 0.1 s to 4 s, then falls quickly. The middle is short and dense. By default it is 10 s. |
| Sync | When on, a swell's time is a division of the beat, and its peak lands on the beat. It is off by default. |
| Size | How large the space is. Small sizes ring like a metal can, and large ones spread their echoes far apart. By default it is 70%. |
| Pre-delay | How long the space waits before it answers, up to 2000 ms |
| Damping | How much sooner the highs die than the rest of the tail. By default it is 20%. |
| Low | The level of the tail's lows, under 350 Hz, from -12 dB to +12 dB |
| High | The level of the tail's highs, over 2 kHz, from -12 dB to +12 dB |
| Motion | How far the tail drifts in pitch, as a slow chorus does, from 0 to 8 ms. By default it is 1 ms. |
| Pace | How quickly the drift and the space's turning move, from 0.05 Hz to 5 Hz. By default it is 0.3 Hz. |
| Shimmer | How much of the tail is moved up or down by Interval on each pass, so that it climbs in octaves. Each pass is darker than the last, so the climb fades. By default it is 0%. |
| Interval | What Shimmer moves the tail by: +1 octave, the default, +2 octaves, a fifth up, or an octave down |
| Hold | When on, the tail stops dying away and nothing new enters, so the sound already there goes on, still moving, until Hold is switched off. A [Mod Matrix](../MOD_MATRIX.md) route can switch it. |
| Kill | When on, nothing new enters the space, and the tail dies away as set. A Mod Matrix route can switch it. |
| Mix | How much of the space is heard. By default it is 30%. |

Shimmer is part of the tail, so it never makes the sound louder. However the
settings are set, the space never runs away into feedback.

When a song ends while Hold is on, the exported file goes on for at most 10
seconds after the song's end, fading to nothing.
