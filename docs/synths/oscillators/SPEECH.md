# Speech

Speech says words, one line of them each time a pattern plays, in the voice
of the talking toys of the late 1970s or of a formant synthesizer. A pattern holds the words, so a vocal
hook, a countdown or a robot's chant plays in time with the music, and the
pattern's notes set its pitch.

> [!TIP]
> Speech sounds better with no filter in its chain. Set the Filter tile to
> (none).

![Speech on the Oscillators tile](../../screenshots/osc_speech.png)

## Words

Click Words, at the right over the notes of the
[pattern](../../PATTERNS.md#pattern-page), and type one line to each row. Each time
the pattern plays, Speech says its next line, spread over the whole pattern.
"lorem ipsum dolor sit amet" in a long pattern is likely said whole, and
the next time round the pattern says the line written after it.

- Each repeat says the next line, both the clip's repeats and the scene's.
- After the last line, the next repeat says the first line again.
- Launching a scene again starts its voices from the first line.
- A line is said at its own speed, set by Pace. A line too long for the
  pattern is said faster to fit it, and a shorter one ends early, silence
  until the pattern plays again.
- The notes only steer the pitch. While a note sounds, the voice moves to its
  pitch, mid-word where it falls there, as fast as Pitch glide sets. Between
  notes the voice stays on the last note's pitch.
- No note cuts a word or starts a line again, however busy the pattern,
  unless Note trigger is on.
- A blank line says nothing, so the pattern is silent that time round.
- A new pattern says "test 1 2 3 4" until other words are typed. `Bksp` on
  the Words button gives that line back.
- A pattern with no words is silent on Speech, and its Words button is not lit.

### Note Trigger

With Note trigger on, each note says the next word instead of each pass
saying a line, so a pattern of four notes over "count from three" says
"count", "from", "three" and then the next line's first word.

- Each word is said at its note's pitch, at its own speed set by Pace, never
  squeezed to fit its note.
- A note arriving before a word ends cuts it and starts the next word.
- A rest says nothing.
- The words run line after line and start over after the last word.
- A pattern's next pass goes on from the word the last pass stopped at, and
  launching a scene again starts from the first word.
- A word starts with its note where a groove or a nudge moves the note.

Only Speech says the words. Another instrument playing the same pattern plays
its notes and ignores them.

### Words From a MIDI Keyboard

Each key of a MIDI keyboard says the first line of the instrument's
[preview words](../../INSTRUMENTS.md#preview-words) from its beginning, at the
key's pitch, wherever the keys
[play the instrument](../../MIDI_INPUT.md#trying-instruments). By default the
line is "danger danger will robinson". Press `P` on the track's page, or
click Preview words, to type others.

- The line is said whole, at its own speed set by Pace, however soon the key
  is let go.
- With Note trigger on, each key says the next word, and after the last word
  the first again. The keys start from the first word once Stop is pressed,
  the words change or Note trigger is changed.
- `L` on the track's page says the preview words on C3, over and over.

## Spelling

Speech reads ordinary spelling by the letter-to-sound rules of NRL Report
7948, which are right for about nine words in ten. A short list of common
words the rules get wrong is said as listed instead, such as about, done,
gone, heart, hey, number, oh, people, seven, yeah and zero. A final y after a
vowel and a consonant is said as in "body".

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

The Oscillators tile has Speech's settings in groups: VOICE, WORDS and the
chosen Mode's own, COMPUTER or TOY. Pitch glide, the first of them, sets how long the
voice takes to slide to each note's pitch, from 0 to 2000 ms. At 0 ms, the
default, it jumps. Speech says one line at a time, so it has no Voices setting.

| Setting | What it does |
| --- | --- |
| Mode | How the voice is made. Computer is a formant synthesizer, a clean, smooth voice of resonances moving every sample. Toy is the talking toys' grainy voice. The default is Computer. |
| Pitch | Note says each line at the pitch of the notes. Spoken gives each line a speaking melody around them, rising on each stressed word and falling toward its end. The default is Note. |
| Size | Moves the voice's resonances up to an octave either way, in half steps, so that it sounds smaller above +0 and larger below, while the pitch stays the note's. The default is +0. |
| Glide | On, the voice moves smoothly from each sound into the next. Off, it jumps at the start of each sound, as the toys did. It is not a glide in pitch. The default is on. |
| Pace | How fast the lines are said, from 25% to 400% of their own speed. The default is 100%. |
| Consonants | How long and loud the hissing and popping consonants are against the vowels. Lower values shorten and soften them, and at 0% their noise is silent. Higher values make words clearer in a dense mix. The default is 60%. |
| Note trigger | On, each note says the next word of the Words, as [Note Trigger](#note-trigger) describes. Off, each time the pattern plays says the next line. The default is off. |
| Buzz | Toy only. How loud the voice's buzz is in the voiced sounds. The default is 50%. |
| Voice | Computer only. Plain is the voice as its sounds are written, with the spoken rise and fall of Pitch and stressed syllables longer and louder. Robot 1 moves the voice's resonances, says every syllable alike in length and loudness, and stays on one pitch. The default is Plain. |
| Source | Computer only. What buzzes in the throat: Glottal, a vocal fold's pulse, Saw or Pulse. Saw and Pulse sound more synthetic and brighter, Glottal softer and darker. The default is Saw. |
| Formants | Computer only. How many of the voice's resonances sound, from 3 to 5. Fewer is duller, more is brighter and clearer. The default is 4. |
| Width | Computer only. How the folds open. Low values are pressed and bright, high values breathy and dark. With Pulse it sets the pulse's width, and with Saw it does nothing. The default is 40%. |
| Breath | How much breath noise sounds under the voiced sounds, in both modes. At 0% the toy's voice is the toys' own. In Computer it is heard with Glottal, and barely under Saw's brighter buzz. The default is 20%. |
| Grain | Toy only. 4-bit rounds every sound to the few values the toys' chip held, and lets a loud sound break up as theirs did. Fine keeps the same voice smooth. The default is 4-bit. |
| Clock | Toy only. How fast the toys' chip runs, from 4 to 16 kHz. Lower is duller and grainier, higher is brighter. The default is 8 kHz. |

Size, Pace, Consonants and Breath can each be moved by the
[Mod Matrix](../MOD_MATRIX.md), also while a line is being said, and so can
Buzz and Clock with Toy, and Width with Computer. A move of Clock speeds the
voice up or slows it down as it moves the resonances, as turning a real toy's
clock does.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Computer voice, Toy
voice, Robot voice, Spoken voice and Low voice.
