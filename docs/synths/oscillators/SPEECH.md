# Speech

Speech says words, one line of them on each note, in the voice of the
talking toys of the late 1970s. A pattern holds the words, so a vocal hook, a
countdown or a robot's chant plays in time with the music and at the pitch of
its notes.

## Words

Type the lines into Words, on the Details tab of the
[pattern](../../PATTERNS.md#pattern-page), one line to each row. Each note
the pattern plays says the next line. "3", "2", "1" and "go" on four rows,
played by four notes, count down one word to a note.

- After the last line, the next note says the first line again.
- Notes that start together, such as the notes of a chord, say one line
  between them.
- The lines start again from the first each time the pattern starts again.
- A blank line says nothing, so its note is silent.
- A pattern with no lines is silent on Speech.

Only Speech says the words. Another instrument playing the same pattern plays
its notes and ignores them. A new Speech instrument's
[preview pattern](../../INSTRUMENTS.md#preview-pattern) plays C on each beat
of one bar, each a quarter note long, saying "3", "2", "1" and "go".

## Spelling

Speech reads ordinary spelling by the letter-to-sound rules of NRL Report
7948, which are right for about nine words in ten. A short list of common
words the rules get wrong is said as listed instead: about, done, gone, heart,
hey, number, oh, people, seven, yeah and zero.

- A digit is read as its word, one digit at a time, so "42" says "four two".
- A letter alone on a line is read as its name, so "B" says "bee".
- A word typed in capitals, such as "GO", is said longer, for emphasis.
- A comma, full stop, question mark or exclamation mark inside a line makes a
  short pause.
- A line ending in a question mark rises at its end when Pitch is Spoken.

## Sounds Between Slashes

Where the spelling is said wrongly, type the sounds themselves between
slashes. `/h EH l OW/` says "hello", and a line may mix both, as in
`say /h EH l OW/`. Spaces between the sounds may be left out, since each run
of letters is read as the longest names that fit. An apostrophe before a
vowel stresses it, as in `/b AX l'UW n/`. Words refuses a line with a name
that is not a sound, or a slash left open, and says at which character.

The names are written exactly as below, the vowels in capitals.

| Sound | As in | Sound | As in |
| --- | --- | --- | --- |
| `IY` | beet | `l` | let |
| `IH` | bit | `m` | met |
| `EY` | bait | `n` | net |
| `EH` | bet | `NG` | sing |
| `AE` | bat | `f` | fat |
| `AA` | hot | `v` | vat |
| `AO` | bought | `TH` | thin |
| `AH` | but | `DH` | then |
| `OW` | boat | `s` | sat |
| `UH` | book | `z` | zoo |
| `UW` | boot | `SH` | shoe |
| `ER` | bird | `ZH` | measure |
| `AY` | bite | `CH` | chin |
| `AW` | bout | `j` | jam |
| `OY` | boy | `p` | pat |
| `AX` | about | `b` | bat |
| `w` | wet | `t` | tap |
| `y` | yet | `d` | dip |
| `r` | red | `k` | cat |
| `h` | hat | `g` | go |
| `WH` | which | `,` | a short pause |

## Settings

Speech's settings stand on the Oscillators tab in three columns: VOICE, WORDS
and TOY.

| Setting | What it does |
| --- | --- |
| Mode | How the voice is made. Toy, the talking toys' voice, is the one mode. |
| Pitch | Note says each line at the pitch of its note. Spoken gives each line a speaking melody around its note, rising on each stressed word and falling toward its end. The default is Note. |
| Size | Moves the voice's resonances up to an octave either way, in half steps, so that it sounds smaller above +0 and larger below, while the pitch stays the note's. The default is +0. |
| Note end | What a line does when its note ends. Stop goes silent with the note. Finish says the line to its end, the default. Hold holds the line's last vowel while the note is held. Loop says the line again and again while the note is held. |
| Glide | On, the voice moves smoothly from each sound into the next. Off, it jumps at the start of each sound, as the toys did. It is not a glide in pitch. The default is on. |
| Voices | How many lines sound at once, from 1 to 4. The default is 1. |
| Pace | How fast the lines are said, from 25% to 400% of their own speed. The default is 100%. |
| Consonants | How long and loud the hissing and popping consonants are against the vowels. Lower values shorten and soften them, and at 0% their noise is silent. Higher values make words clearer in a dense mix. The default is 60%. |
| Buzz | How loud the voice's buzz is in the voiced sounds. The default is 50%. |
| Breath | How much breath noise sounds under the voiced sounds. At 0% the voice is the toys' own. The default is 20%. |
| Grain | 4-bit rounds every sound to the few values the toys' chip held, and lets a loud sound break up as theirs did. Fine keeps the same voice smooth. The default is 4-bit. |
| Clock | How fast the toys' chip runs, from 4 to 16 kHz. Lower is duller and grainier, higher is brighter. The default is 8 kHz. |

Size, Pace, Consonants, Buzz, Breath and Clock can each be moved by the
[Mod Matrix](../MOD_MATRIX.md), also while a line is being said. A move of
Clock speeds the voice up or slows it down as it moves the resonances, as
turning a real toy's clock does.
