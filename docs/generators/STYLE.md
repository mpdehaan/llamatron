# Style

Style is the generator that plays chords the way a player would. On paper a
chord progression is only a row of block chords, and what makes it sound like
music is how it is played: a guitarist strums it or picks through it, a
pianist splits it into a bass note and an answering chord, a bassist walks
from one root to the next. Style does the same. The pattern has only the
chords, one where each should start, the Style has a way of playing them, and
when a chord is changed later the whole played part changes with it.

Style works on notes and not on sound, so any instrument can play the result:
a guitar strum on an electric piano, or a walking bass on a synth.

![The window Style of a track](../screenshots/style.png)

## Using Style

1. Write the chords in the clip, one chord where each should start. Single
   notes work too, with [Chords](CHORDS.md) turned on to make chords of them.
2. Open Style on the clip or on its track
   ([Generators](../GENERATORS.md#using-a-generator)), and turn on Enabled.
3. Choose a Mode.

| Mode | What it does |
| --- | --- |
| guitar | Fingers each chord as a guitarist would, and plays it in a rhythm of strums, bass notes and picked strings. See [Guitar](#guitar). |
| keys/band | Plays each chord as a figure, such as stride or a walking bass. See [Keys/Band Styles](#keysband-styles). |
| strum | Strums each chord as it is written. See [Strum](#strum). |
| voice leading | Plays each chord in the inversion and octave nearest to the chord before. See [Voice Leading](#voice-leading). |

Style plays the chords that reach it from [Chords](CHORDS.md), which runs
before it. With Chords in the mode Follow Progression, a part therefore
follows another track's chords and is then strummed or played as a figure.

Single notes between the chords play as written, so a lick or a fill can stand
between chords in any mode.

`examples/learning/21_guitarify.yml` has twenty guitar styles, which
[Settings by Genre](#settings-by-genre) lists.

## Guitar

A chord played on a guitar is not the chord as a keyboard plays it. The notes
are spread over six strings in whatever shape the hand can reach, and they are
sounded by a strumming or picking hand that has a rhythm of its own. The mode
guitar does both halves of this. Its box **Chords** turns each written chord
into a shape that a guitarist could finger, and its box **Strokes** plays that
shape in a repeating bar of strums, bass notes and picked strings. Each box
can be on without the other, for a fingered chord that is simply held, or for
a hand-written voicing played in a guitar's rhythm.

<a id="presets"></a>
The quickest way in is a **Preset**, such as travis pick, gallop or four to
the bar, which sets up the bar and, for many presets, the tuning, the chord
position and the other settings that suit it. Let the clip play and step
through the presets with `[` and `]` until one suits the song. Any setting can
then be changed to fit the part. The preset as written is the exception: it
turns both boxes off, and the chords play exactly as they are written.

On the track of a built-in [Guitar](../synths/oscillators/GUITAR.md), Style
goes further and tells the Guitar how each string is played, not only which
notes sound, and a preset that has a tuning, such as open g strum, retunes the
Guitar itself.

## Guitar: Chords

These settings choose the shape, one note to a string. With them, the three
notes C, E and G become the open C chord that every guitarist learns first: C,
E, G, C and E across five strings.

| Setting | What it does |
| --- | --- |
| Tuning | Standard, half step down, whole step down, drop D, drop C sharp, drop C, open G, open D, open E or DADGAD. See [Tuning on a Guitar](#tuning-on-a-guitar). |
| Capo | The fret of a capo |
| Chord position | Where the hand is as it shapes a chord. "open" uses open strings and the first three frets. A number from 1 to 12 uses that fret and the three above. |
| Strings played | How many strings are played, from 3 to 6, counted from the highest |
| Single notes | What to do with a step of one note. "leave", "power chord", "scale chord", "octave", "third above" or "double stop", which adds the note a fourth below. |
| Color | How chords are voiced. "as written", "add 9", "sus 2", "sus 4" or "no third". |

With too few strings for a chord, the fifth is left out first.

A track of the built-in Guitar has two positions. Chord position is the hand's
place for the chords that the Style shapes, and the Guitar's own
[Position](../synths/oscillators/GUITAR.md#where-each-note-is-played) is its
place for the notes that are written by hand. So a guitar can strum open
chords and play a tune around the fifth fret between them.

### Tuning on a Guitar

On a track of the Guitar, the track's Style has no Tuning of its own. It plays
in the Tuning of the Guitar's Hardware tab, and its shapes change with it.

A clip's own Style does have a Tuning, which is the Guitar's until another is
chosen. The clip is then played on strings tuned that way, its chords and the
tune written in it alike, so that one section of a song can be in drop D while
the rest stays in standard tuning.

## Guitar: Strokes

These settings do the work of the strumming hand. They have one bar of
strokes, which plays over and over on whatever chord the clip has reached, the
way a guitarist keeps one strumming pattern going through the changes.

Two things keep the changes of chord clear. Where a new chord starts on a
muted bass stroke of the bar, the whole chord is struck there instead, so that
every change is heard: C to F in a gallop is the C chord, muted notes, the F
chord, muted notes. And a bar that only picks single strings begins again at
each new chord, so that the chord's bass note comes first, as it does when a
guitarist fingerpicks.

Single notes between the chords are not strummed. Each plays where it is
written, with the accent and the direction of the stroke it falls on, so a
tune, a fill or a riff can stand between chords while the chord rings on under
it.

| Setting | What it does |
| --- | --- |
| Bar | The rhythm, written in the [bar editor](#bar-editor) |
| Let ring | Lets strings ring until they are played again or the chord ends. When it is off, every string stops at the next stroke. |
| Spread | The time between strings in a strum, in milliseconds |
| Fade | How much quieter the last string is, up to 50% |
| Loose timing | How much the timing varies, up to 50% |
| Upstroke strings | How many strings an upstroke plays, or "all" |
| Approach | Slides into each new chord. "off", "from below" or "from above". |

## Keys/Band Styles

The mode keys/band covers what the rest of a band does with a chord chart.
Each chord of the clip becomes a figure that lasts as long as the chord does:
stride or an Alberti bass on a keyboard, a walking line or pumping eighths on
a bass, stabs for a horn section. With one track of chords and a few clips
that [follow](CHORDS.md#follow-progression) it, each in a different style,
four bars of chords become a whole rhythm section.

A figure starts again at each bar line and at each change of chord, and it
plays around the register in which the chord is written, so moving the chord
up an octave moves the figure too. Where a style strikes a chord, it plays
every note that the chord has and no other, so a chord written as C E G A is
played with its A.

The box Chords sets how the chords themselves are voiced before the figure is
made of them:

| Setting | What it does |
| --- | --- |
| Voice leading, Keep root in bass | The same as in [Voice Leading](#voice-leading). Off, every chord starts on its root. |

The box Style chooses the figure and how it is played:

| Setting | What it does |
| --- | --- |
| Style | The figure each chord becomes. Short beat chords is the default. |
| Figure length | How many bars the figure plays before it starts over: 1, 2 or 4. A figure of two or four bars can be cut short. For ostinato, this is how many of the clip's first bars repeat. |
| Lowest note, Highest note | The range of the figure. A note outside it moves by an octave or more. |
| Subdivision | The steps the figure plays in: eighths, sixteenths or triplets. In sixteenths, a figure of eighths plays twice as fast. |
| Lead-in | What the figure plays just before the root of the next chord: nothing, one note a half step or a scale step from it, or a run of two or three notes of the scale. |
| Follow by | For ostinato, how the first bars move to each chord. See [Follow Progression](CHORDS.md#follow-progression). |

A single note plays as it is written, so a lick can stand between the chords.
With a bass's chord written for three beats and a run on the fourth, the
walking bass walks until the run and starts again with the next chord.

> [!TIP]
> The walking bass, the two-feel, the pumping eighths and the roots with runs
> lead into the next chord's root, so they sound best over chords that change.
> A keyboard figure with a low root, such as stride or oom-pah, can clash with
> a bass part: raise Lowest note.

### Keyboard

| Style | What is heard |
| --- | --- |
| 3+3+2 | The triad on 1, the and of 2, and 4 |
| accented eighths | The triad on every eighth, loudest on 1 and 3, with soft offbeats |
| alberti bass | Lowest, highest, middle, highest note of the chord, in eighths |
| anticipated | The triad on 1 and on the and of 3 |
| arpeggio down | The chord's notes falling from the octave to the root, in eighths |
| arpeggio up | The chord's notes rising from the root to the octave, in eighths |
| arpeggio up and down | The chord's notes rising to the tenth and falling back, in eighths |
| beat 1 | A short triad on 1, then silence |
| boom-chick | The low root on 1, the triad on 2, the low fifth on 3, the triad on 4 |
| charleston | The triad on 1 for a beat and a half, then short on the and of 2 |
| chord and echo | The triad on 1, and softly again on the and of 3 |
| fifths and sixths | Root and fifth twice, root and sixth twice, in eighths |
| fourth to third | The chord on 1 with a fourth in place of its third, and with its third on 3 |
| funk stabs | The third and seventh together, very short, on three sixteenths of the bar |
| half notes | The triad on 1 and 3 |
| hammered eighths | The triad with the root doubled on top, struck on every eighth |
| high eighths | The triad an octave up on every eighth, louder on the beats |
| high whole notes | The triad an octave up, held for the bar |
| low beats, high offbeats | A soft root and third on every beat, and a short triad an octave up between the beats |
| neighbor chord | Over a low root, the triad on 1, the fourth and sixth in place of its third and fifth on the and of 2, and the triad again on 4 |
| octave walk | A two-bar bass walk in eighths, each note low and then an octave up |
| offbeat stabs | A short triad on the and of every beat |
| oom-pah | The low root on 1, the low fifth on 3, a short triad on every offbeat |
| ostinato | The clip's first bar, repeated under every later chord and moved onto it |
| quarter notes | The triad on every beat, louder on 1 and 3 |
| quarter-note chords | The triad on every beat, held, with the root an octave lower on 1 and 3 |
| rocking broken chord | The triad's lower two notes, then its fifth, in eighths, over a low root and fifth |
| rolling sixteenths | Lowest, middle, highest, middle note of the chord, in sixteenths |
| shell voicing | Root, third and seventh, held for the bar. The seventh is the one the key gives. |
| short beat chords | The triad and its octave together, short, on every beat |
| single notes | A riff of the root, its octave, the root, the third and the fifth, with a gap after beat 1 |
| sixteenth stabs | Short triads in sixteenths, grouped 3+3+2, twice a bar |
| split hands | The low root on 1 and 3, and the triad on 1, the and of 2, and 4 |
| stride | Low roots in octaves on 1, the triad on 2, low fifths in octaves on 3, the triad on 4, played straight |
| triplet chords | The triad on every triplet, louder on 2 and 4 |
| whole notes | The triad, held for the bar |
| wide arpeggio | Root, fifth, octave, tenth and back, in triplets |
| with chord answer | A riff of the root and its octave, and the triad on the and of 4 |

### Bass

| Style | What is heard |
| --- | --- |
| 3+3+2 | The root on 1, the fifth on the and of 2 and on 4 |
| accented eighths | The root on every eighth, louder on 1 and 3 |
| after the kick | The root on the three sixteenths after each beat, and nothing on the beat |
| anticipated bass | Nothing on 1, the fifth on the and of 2, and the octave on 4 |
| ascending quarters | Root, third, fifth, sixth |
| ballad | The root on 1 and 3, then the third and the fifth in eighths |
| descending quarters | Octave, lowered seventh, sixth, fifth |
| dotted quarters | The root on 1 and the fifth on 3, each a beat and a half long |
| eighths up and down | Root, third, fifth, sixth, octave and back, in eighths |
| eighths with octave | The root on every eighth, but its octave on 4 |
| even octaves | The root and its octave by turns, in even eighths |
| funk | The root on 1 and the and of 2, its octave on 3, the fifth on the and of 4 |
| gallop | An eighth and two sixteenths on the root, on every beat |
| half notes | The root on 1, the fifth on 3 |
| locked to kick | The root on 1, the and of 2, and 3 |
| low whole notes | The root an octave lower, held for the bar |
| octave bass | The root on each beat and its octave, short, on each offbeat |
| octave riff | The root on 1, its octave on the and of 2, the lowered seventh on 3, the fifth on 4 |
| offbeat eighths | The root, short, on the and of every beat |
| pumping eighths | The root on every eighth, the last before a new chord a half step from its root |
| quarter notes | The root on every beat, louder on 1 and 3 |
| rising to octave | The root, then the fifth on 3 and 4, then the octave on the and of 4 |
| root, fifth, sixth | The root, the fifth on 3, the sixth on 4, then the fifth |
| roots with runs | The root held, then a run along the scale into the next chord |
| run in bar 4 | The half notes for three bars, then root, third, fifth and sixth in the fourth |
| sixteenths | The root on every sixteenth, louder on the beats |
| sixteenths with octaves | Sixteenths on the root, an octave up for the second half of 2 and of 4 |
| triplet walk | Root, third, fifth and sixth, each struck again on the last triplet of its beat |
| two-bar funk | The root on 1, then octave, lowered seventh and fifth late in the bar, with soft roots in the second bar |
| two-bar walk | Root, third, fifth, sixth, then lowered seventh, sixth, fifth, third, in quarters |
| two-bar walk in eighths | The two-bar walk with every note struck twice |
| two-feel | The root on 1 and the fifth below on 3 in half notes, with a pickup on 4 into the next root |
| up to fifth | The root twice, the third, the fifth on 3, the sixth, the fifth |
| up to octave | The root, the fifth, the sixth, the octave on 3, the sixth, the fifth |
| walking bass | Root, third, fifth and sixth in quarters, the last beat before a new chord a half step from its root |
| whole notes | The root, held for the bar |
| with pickups | The dotted quarters, with a soft repeat on the and of 2 and of 4 |

In a line, the sixth or the lowered seventh changes to a note of the chord
where it would clash with one. Over a major seventh chord, a line plays the
major seventh.

### Horns and Strings

| Style | What is heard |
| --- | --- |
| background riff | The triad on the and of 1, then held from 2 |
| call and response | Nothing for two beats, then the triad on 3, the and of 3, and 4 |
| high note | The root alone, two octaves up, held for the bar |
| high octaves | The root and its octave, an octave above the chord, held for the bar |
| into beat 3 | The triad on the and of 2 and on 3 |
| into beat 4 | The triad an octave up on the and of 3 and on 4 |
| repeated 3+3+2 | The triad in short eighths, louder on 1, the and of 2, and 4 |
| root and fifth | The root and its fifth, held for the bar |
| two-bar riff | Fifth, sixth and octave, then sixth and fifth in the second bar |
| two-bar stabs | The triad short on 1 and the and of 2, then on the and of 2 and of 4 in the second bar |

### Lead

| Style | What is heard |
| --- | --- |
| end of phrase | The octave on 4 |
| falling | The octave on 3, the fifth on 4 |
| rising | The fifth on 3, the octave on 4 |
| short pickup | The fifth and the sixth in eighths from 3, the octave on 4 |

## Strum

The mode strum plays each chord with exactly its written notes, strummed
across them in place of all at once. Use it when the voicing is already right
and only the hand should be a guitarist's. Single notes are not strummed. The
box Strokes sets how the strum goes:

| Setting | What it does |
| --- | --- |
| Direction | "by the beat" strums down on beats and up between them. The others are "down", "up" and "down up". |
| Spread, Fade, Loose timing, Upstroke strings | As for a guitar's [Strokes](#guitar-strokes) |

The box Chords of this mode has the switch and the settings of
[Voice Leading](#voice-leading), for chords that should also move smoothly.

## Voice Leading

When every chord is written from its root upward, each change of chord makes
all of its notes leap together, which sounds more like a row of separate
chords than a progression. A keyboard player avoids this by choosing, for each
chord, the inversion that lies closest under the hand. Voice leading does the
same: each chord plays in the inversion and octave that moves its notes the
least from the chord before. After a C chord, for example, G plays with its B
at the bottom, a half step under the C that was just there. Single notes do
not change.

The mode voice leading does this and nothing else. The modes strum and
keys/band can do it too, with the switch Voice leading in their box Chords.

| Setting | What it does |
| --- | --- |
| Lowest note, Highest note | The range that the chords are played in. A note outside it moves by an octave or more. |
| Keep root in bass | Leaves the lowest note of each chord where it is and moves only the notes above it |

`examples/learning/05_voice_leading.yml` plays the same chords three ways, in
root position, inverted by hand and with voice leading, to make the difference
plain to hear.

## Bar Editor

When no preset has the right rhythm, the bar of the strumming hand can be
written by hand. A bar is a row of up to 32 cells of equal length, and each
cell has one stroke, such as a downstroke, a muted strum or a single bass
note, and may have an accent. Accented cells play louder than the others, and
an upstroke is always a little lighter than a downstroke, as it is under a
real hand, so even a bar of plain down and up strokes does not sound
mechanical.

Press `ENTER` on Bar to open the bar on a page of its own. There `[` and `]`
change the stroke of a cell, `Space` gives it an accent or takes it away, `S`
changes the length of the cells, for a bar in eighths, sixteenths or triplets,
and `R` starts from the bar of one of the [presets](#presets), which is often
quicker than starting from nothing.

These are the strokes a cell can have:

| Stroke | Drawn | What plays |
| --- | :---: | --- |
| nothing | `—` | Nothing new. Ringing strings continue. |
| down | `↓` | Every string, low to high |
| up | `↑` | The top strings, high to low |
| mute | `x` | Every string, short and quiet |
| stab | `!` | Every string, loud and cut short |
| bass | `B` | The lowest string |
| muted bass | `b` | The lowest string, short and softer |
| alt bass | `A` | The chord's fifth, or the second lowest string |
| squeal | `^` | A short, loud note two octaves above the lowest; on the [Guitar](../synths/oscillators/GUITAR.md#techniques), a pinched harmonic at the lowest note's fret |
| string 1 to string 6 | `1` to `6` | One string, counted from the highest |
| sixth | `S` | Every string, low to high, the chord's fifth raised to its sixth |

Choosing a ready-made bar with `R` replaces the bar and changes no other
setting, unlike a preset. For a rolled chord, use the bar roll up or roll down
with Let ring on.

## Settings by Genre

These are the examples in `examples/learning/21_guitarify.yml`, one to a
scene after the first, which strums the chords as written. Settings not
listed are at their defaults.

| Genre | Example Name | Guitar | BPM | Preset | Chords | Strokes |
| --- | --- | --- | --- | --- | --- | --- |
| country | porch | steel | 100 | boom-chick | | Bar: boom-chick, 8 cells of 1/8 |
| country | thumb and fingers | steel | 92 | travis pick | | Bar: travis pick, 8 cells of 1/8<br>Let ring: on |
| bluegrass | crosspick | steel | 121 | crosspick | | Bar: crosspick, 8 cells of 1/8<br>Let ring: on |
| jazz | four to the bar | jazz | 127 | four to the bar | Chord position: fret 3<br>Strings played: 4 | Bar: four to the bar, 4 cells of 1/4<br>Spread: 4 ms |
| blues | open g | steel | 81 | open g strum | Tuning: open G | Bar: folk strum, 8 cells of 1/8<br>Let ring: on<br>Spread: 14 ms |
| rock and roll | backbeat eighths | clean | 146 | backbeat eighths | Single notes: power chord | Bar: backbeat eighths, 8 cells of 1/8<br>Spread: 2 ms |
| surf | tremolo | clean | 144 | tremolo | Chord position: fret 5 | Bar: tremolo, 16 cells of 1/16 |
| folk | campfire | steel | 92 | folk strum | | Bar: folk strum, 8 cells of 1/8 |
| folk rock | chime | clean | 112 | chime | | Bar: chime, 8 cells of 1/8<br>Let ring: on |
| soul | backbeat | clean | 100 | backbeat | Chord position: fret 4<br>Strings played: 4 | Bar: backbeat, 8 cells of 1/8<br>Spread: 3 ms |
| funk | scratch | muted | 96 | scratch | Chord position: fret 6<br>Strings played: 4 | Bar: scratch, 16 cells of 1/16<br>Spread: 2 ms |
| singer-songwriter | harp | nylon | 77 | roll up | | Bar: roll up, 8 cells of 1/8<br>Let ring: on |
| hard rock | arena | overdriven | 115 | arena | Single notes: power chord | Bar: arena, 8 cells of 1/8<br>Let ring: on<br>Spread: 2 ms |
| punk | three chords loud | distortion | 177 | all down | Single notes: power chord | Bar: all down, 8 cells of 1/8<br>Spread: 2 ms<br>Fade: 0 |
| metal | gallop | distortion | 144 | gallop | Single notes: power chord | Bar: gallop, 16 cells of 1/16<br>Spread: 2 ms<br>Fade: 0 |
| metal | thrash | distortion | 183 | thrash | Single notes: power chord | Bar: thrash, 16 cells of 1/16<br>Spread: 2 ms<br>Fade: 0 |
| metal | low and slow | distortion | 67 | whole notes | Tuning: drop D<br>Single notes: power chord | Bar: whole notes, 4 cells of 1/4<br>Let ring: on<br>Spread: 2 ms<br>Fade: 0 |
| alternative | quiet loud | overdriven | 106 | pick, then strum | | Bar: pick, then strum, 32 cells of 1/8<br>Let ring: on |
| blues | shuffle | clean | 115 | shuffle | Strings played: 4 | Bar: shuffle, 12 cells of 1/12<br>Spread: 4 ms |
| finale | last chord | steel | 88 | | | Bar: custom, 32 cells of 1/8<br>Let ring: on |

A bar listed as custom was written in the bar editor, and is no preset's.
