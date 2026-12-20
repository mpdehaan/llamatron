# Chorus

Thickens one sound into several by mixing copies of it whose delays sway, as
the bucket-brigade chorus and ensemble units of the 1970s and 1980s do. It
makes the instrument stereo.

![Chorus in FX 1 on the FX tab](../../screenshots/effect_chorus.png)

| Setting | What it does |
| --- | --- |
| Circuit | Which circuit the copies follow. Ensemble is the three-line ensemble of the divide-down string machines. Slow is the two-line chorus of the polysynths in its slow mode. |
| Speed | How fast the copies sway. By default it is 50%, the circuit's own speed. At 0% the copies sway at half that speed, and at 100% at double it. |
| Depth | How far the copies sway. By default it is 50%, the circuit's own depth. At 0% the copies hold still, and at 100% they sway twice as far. |
| Tone | How dark the copies are. By default it is 50%, the circuit's own filters. At 0% the copies are much darker, and at 100% brighter. |
| Age | How worn the circuit is, which sets its hiss, how far its lines stray from one another and how much their clocks wander. By default it is 50%, the circuit's own. At 0% there is none of them, and at 100% twice as much. |
| Width | How the copies spread between the speakers. By default it is 50%, the circuit's own. At 0% the copies are the same on both sides. At 100% the copies above the bass cancel when the two sides are summed to mono. |
| Mix | How much of the circuit is heard against the dry sound. By default it is 100%, the circuit as built. Less Mix fades the copies toward the dry sound. |

Ensemble makes three copies, each with a slow drift and a quicker shimmer of
its own, and spreads them between the speakers. At full Mix no dry sound is
heard, as on the string machines. It suits chords and bright, rich sounds
best. On a single held note it thickens and thins as the copies move against
each other.

Slow keeps the dry sound on both sides and adds one copy on each side. One
copy's delay grows while the other's shrinks, over a sweep of about two
seconds, so that each copy sits a few cents flat and then a few cents sharp
while the two sides move in opposite ways. Its copies are darker than the dry
sound and carry a faint hiss while the sound plays. Slow thins a bass line a
little, as the hardware does, because each copy cancels part of the dry
sound's low end once a sweep.

> [!NOTE]
> With Width at 100%, the copies above the bass vanish when the set is played
> on a single speaker.
