# Variety in the Song Wizard: Research, Model, Data, Tests and Moods

A report for the design of llamatron's song wizard, written as a professor of music would advise it. Nothing in the
repository was changed. Every share and number here is a starting value to be tuned by ear, as the design says of its
own. Statements are marked as the theory notes mark theirs: **(m)** measured, as recorded in the notes; **(p)**
practice, as recorded in the notes; **(j)** judgment, mine, to be tested by listening. No artist, band, maker, product
or work is named. Names a person would see (of moods, kinds of song, subgenres) are plain working descriptions; the
user names them.

What was read: `.claude/planning/WIZARD_DESIGNS.md`, `.claude/features/WIZARD_IDEAS.md`, `SONG_WIZARD.md`,
`GENRES.md`; `.claude/notes/music_theory/` (the general files in full; of the genre files, ELECTRONIC, ROCK, POP,
SOUL_FUNK, BLUES, COUNTRY, JAZZ, SIXTIES_POP, EXPERIMENTAL and SOUNDTRACK in full, and BAND_INTERPLAY, LEADS,
KEYBOARDS, TECHNIQUES, METAL, JAM, TV_THEMES and MUSIC_BOX by their headings and opening lines only);
`.claude/notes/wizard/RETIRED_WIZARD.md` by search; and the six retired style templates in
`development/py_legacy/src/llamatron/wizards/create_song/style_templates/`, whose lists were counted by a script that only read
them. Nothing was run from the wizard; every statement about the templates is "read in the file".

Contents: 0. The finding in short. 1. Research plan. 2. A model of variety. 3. Populating it, with two subgenres
written out. 4. Tests against sameness. 5. Moods. 6. The retired templates judged, subgenre by subgenre. 7. Musical
risks. 8. Cost. 9. The proposals, numbered, with where they disagree with the design.

-----------------------------------------------------

## 0. The Finding in Short

1. The user's fear is well founded for the retired templates and half answered by the new design. In the retired
   templates a subgenre is one row of picks: one drum beat, one bass figure, one guitar figure, one plan of energy.
   What is drawn afresh is a progression from a list shared by the whole genre, one of two to four forms, and a tune
   made on three to five rhythm rows shared by the whole genre. Two songs of one subgenre therefore share their
   groove, their parts and their shape, and differ in chords, fills and the tune's pitches. That is "subbing in
   different fills", very nearly.
2. The new design has the right frame for variety: a kind of song drawn whole (WIZ-56.6), families of form (WIZ-57.1),
   harmonic families (WIZ-16.1), hook families of shape and rhythm (WIZ-28.6), states of different vocabulary
   (WIZ-21.2), player types (WIZ-21.4), arcs (WIZ-47.4). What it does not yet have is (a) a floor for each list, (b) a
   rule for which draws are bundled and which are free, (c) any measure that two songs differ, and (d) a mood that
   moves more than the mode.
3. A list's length is not its variety. What counts is its **effective number**: one divided by the sum of the squared
   shares. Shares of 35, 25, 20, 20 have an effective number of 3.8. A list of twenty entries with one at 60 percent
   has 2.7. Floors are therefore set on effective numbers.
4. With floors of 4 for groove, 12 for the main idea, 6 for harmony and 4 for form, two songs drawn independently
   differ in at least two of those four in 98 percent of pairs, and in at least three in 84 percent (worked in
   section 2). Below those floors the numbers fall fast.
5. The retired templates need drastic work: they are to be rebuilt as data to the new lists, not extended. What
   survives is a seed for the plainest state of the plainest kind in each subgenre (section 6).

-----------------------------------------------------

## 1. Research Plan

### 1.1 What is researched for each subgenre: the dossier

One dossier a subgenre, under the same fourteen headings every time, so that two dossiers can be laid side by side and
a missing heading is seen at once.

| # | Heading | The questions it answers |
| --- | --- | --- |
| 1 | What it is, and its tells | Three sentences a player would nod at. What gives a machine away in it (ARRANGING_ADVICE, Q23). |
| 2 | Kinds of song | Four to six kinds a listener would call different songs of the style: who leads (riff, chords, tune, groove, a looped cell), sung or not, with what band. How common each is. |
| 3 | Moods it has | Which moods are common, rare or foreign; what each does here (its brightest mode, its darkest; which marker chords). |
| 4 | Forms | Families, whole shapes with shares, section lengths in bars and seconds, where the first chorus or first drop falls, the middle it favors, how it starts and ends. |
| 5 | Harmony | Family; loops for verse, chorus, bridge, by mode, with shares and a long tail; rate of change; chord colors; how a section ends and the approach chords; borrowed chords; keys that suit the band; key plans. |
| 6 | Tempo and feel | The range, cut into bands; straight, swung, shuffled, half time; swing in percent by subdivision; how tight. |
| 7 | Groove | Kick bars, backbeat variants, time-keeping surfaces by section size, percussion layers, ghost notes, fills by size, what a fill may not be; how the style rises (WIZ-26.5). |
| 8 | The bass | Its home way and neighbors, by state; lead-ins; its bond with the kick. |
| 9 | Chord players | Each instrument's states and figures; who chops and who holds; voicing habits. |
| 10 | The main idea and the tune | Its kind; shapes and rhythms favored; where lines start; how loose the verse, how tight the chorus; syllable layouts; the blues mixture or not; who carries it; the solo's shape. |
| 11 | Answers, colors and voices | Who answers, with what; horns, strings, backing voices; when they are silent. |
| 12 | Joins and things done together | Joins that belong and that sound wrong; pushes, stops, struck chords, stop time; the one silence; the one surprise. |
| 13 | The arc and how it grows | Arcs with shares; Size against Busy; what is added at returns. |
| 14 | Sound and production habits | What each part's sound is like, described by what it does; register; dry or wet; exact or loose; what a notes-only program can carry of it and what it cannot. |

Each statement in a dossier carries its certainty, measured, practice or judgment, and each list its source. A dossier
also carries a short "not this" list: the three or four habits of neighboring subgenres that must stay out, since a
style is known as much by what it leaves out.

### 1.2 From what sources

| Source | Good for | Limits and rules |
| --- | --- | --- |
| The theory notes as they stand | Principles; the measured shares already recorded (chords by genre, structure by genre and by decade, drum kits by style, rock harmony and tunes) | They run ahead of the code and are thin for electronic styles: almost nothing there is measured. |
| Clean research: public searching on a style (lessons, histories, players' and makers' accounts of method, published analyses) and general theory | Kinds of song, grooves, parts by instrument, production habits, tells | Paraphrased as principles in Claude's own words; no name, no melody, riff, bass line or lyric written down (notes README). A style template comes from clean research alone and never from the user's books (`SONG_WIZARD.md`). |
| The chord and section transcriptions of chart singles already on this computer (about 740, by decade) | Forms, section lengths, bars before the first chorus, loops by section, endings | All chart genres pooled: a tendency of popular song, not a style. |
| The open chord dataset with genre tags already on this computer | Shares of loops, modes, borrowed chords, section labels, by subgenre tag; **the effective number of loops and of whole shapes a real subgenre has**, which is the target for the wizard's own | Crowd-made, below half weight (`GENRES.md`); keys guessed; tags are the performer's. Trust differences between tags more than any one number. No pre-chorus label. |
| The published corpus of classic rock already on this computer | Chord-by-chord habits, where home falls, section endings; a lead's rhythm, density and place | Canonical rock of two decades. Its melodies' pitches are not read (`GENRES.md`). |
| The recordings of drummers as MIDI already on this computer | Kick, snare and hat occupancy by sixteenth and by style; ghost shares; fill length and make-up; **how much the kick moves from bar to bar** | Blues, country, gospel and punk are small samples. No electronic styles. |
| The public-domain corpus fetched by `user_scripts/fetch_corpus.sh` (traditional dance and song tunes in two large collections, a folk-song collection, ragtime, chorales, sonatas and other scores) | Everything melodic that may lawfully be measured: line lengths, contour classes, rhythm cells and their effective number within one tune type, interval shares, where peaks fall, how a second strain differs from a first. **The baseline for the distance tests of section 4**: how far apart are two human tunes of one narrow type. | It holds no rock, soul or electronic music. It measures melody in general and the spread within a narrow style; it cannot give a subgenre's vocabulary. Melodic figures may come only from here. |

One thing found in passing: the script's comment says the corpus goes to `output/corpus/`, while `GENRES.md` and this
computer have `output/library/`. Worth a look before the measuring is planned; nothing was changed.

The honest gap: for the electronic subgenres nothing but the dance drum occupancy and one line on chords is measured.
Their vocabulary will be practice and judgment, and their listening sets carry more of the weight than their numbers.

### 1.3 How findings are recorded

- In the notes, by subgenre: the genre's file in `.claude/notes/music_theory/genres/` gets a section for each subgenre
  with the fourteen headings in order. No new file is needed for this. `ROCK.md` is already long; splitting a genre's
  file into a folder with a file a subgenre is a proposal for the user (a new `.claude/` file needs the user's yes).
- A principle stays in the notes; a list with shares becomes data in the subgenre's file of the wizard (WIZ-1.8), and
  the note shrinks to a line pointing at it (notes README, last rule).
- Every list in the data says where it came from: measured from how many pieces of which source, or a recipe Claude
  wrote (`GENRES.md`, "Every value says where it came from").
- Research and reviews never go into a design (I6); a dossier is a note.

### 1.4 How much is enough

A subgenre's research stops when all five hold, and not before:

1. **Floors.** Every list meets its floor in entries and in effective number (section 2.4), checked by a program.
2. **Kinds that are kinds.** Each kind of song differs from every other kind of its subgenre in at least three of: who
   leads, form family, groove family, the part of the harmonic family, the band, the tempo band.
3. **Saturation.** Two further sources add no habit the dossier lacks.
4. **Numbers.** The sameness tests of section 4 pass on thirty songs.
5. **Ears.** The listening reel of section 4.4 passes: twelve songs told apart, and all twelve taken for the subgenre.

Two tiers keep the cost in hand. A **full** subgenre meets every floor with lists of its own. A **leaning** subgenre
meets the floors by inheriting its genre's or its harmonic family's pools with its own shares, and owns only its
kinds, its grooves and its states; the page need not say which is which, but the report of section 4 does.

-----------------------------------------------------

## 2. A Model of Variety

### 2.1 What a listener notices, in order

(j, on practice) Within two seconds: the tempo, the feel and the sound. Within ten: who opened the song and with
what. Within thirty: the main idea, by its rhythm first and its shape second. Within a minute: the harmony's color
(bright or dark, how often it moves, whether it circles or travels) and how the chorus differs from the verse. Over
the whole song: the form and the arc. Last and least: fills, voicings, a changed pickup.

The retired templates vary the last and least. The model below spends its draws from the top of that list down.

### 2.2 The draws of one song

| # | Draw | Drawn from | Bundled with | Noticed |
| --- | --- | --- | --- | --- |
| 1 | The kind of song | the subgenre's kinds, 4 to 6 | fixes who leads, the main idea's kind, the form family, the band's line-up, the part of the harmonic family, and which tempo bands and grooves are allowed | first |
| 2 | Mood | the mood list (section 5) | leans mode and marker chords, tempo band, harmonic rhythm, register, density, articulation, syncopation, arc and ending, each inside the kind's window | first |
| 3 | Tempo band and feel | the kind's bands and feels | with groove | first |
| 4 | Groove | kick bar, backbeat variant, time-keeping ladder, percussion layer | kick with the bass's way (WIZ-26.2); with the riff where one leads | first |
| 5 | The opening and the sound | intro shape; sound palette | intro shape with the main idea's kind; the ending mirrors it (WIZ-58.11) | first ten seconds |
| 6 | The main idea | shape family, rhythm family, start, the one odd detail, ending, carrier | rhythm family with the feel | by thirty seconds |
| 7 | Line layouts | a layout for each kind of section; a syllable plan | verse layout the chorus's opposite | with the tune |
| 8 | Harmony | verse loop, how the chorus relates to it, bridge opening, rate of change, approach chords | all on one side, flat or sharp (WIZ-16.1); with mood's mode | by a minute |
| 9 | Form | whole shape within the family; length; the middle; a pre-chorus or not | with the kind | over the song |
| 10 | Arc and Contrast | the subgenre's arcs | with mood | over the song |
| 11 | Key and key plan | keys that suit the band; a plan: none, a lift for the last chorus, verse in the relative minor, a flatward bridge | lift only where the subgenre has it | late |
| 12 | The players | type for each; states' figures; two or three signature figures each | types never all "busy" | throughout |
| 13 | Things done together and the one surprise | pushes, stops, struck chord, stop time; the one silence; the one irregular bar | placed where the form wants an event (WIZ-56.10) | as events |

**The rule of bundling (j).** Bundle what fights when mixed; draw freely what does not. Mixing fights in four places,
each already in the notes: flat-side with sharp-side chords; a feel with a bass way and a tune's rhythm of another
feel; who leads with a form that has no place for it; a band with states it does not have. Everything else is drawn
independently, each from its own named source (WIZ-56.7). A kind of song that fixes more than its bundle becomes four
fixed songs; a kind that fixes less becomes mud. That is the line.

**Not like the last one (j).** A draw left on "any" or "(from subgenre)" should avoid what the set's other
wizard-made songs of that subgenre already drew, in the first-noticed draws only: kind, groove, main idea's shape
and rhythm family, verse loop. The songs' choices are already kept in the set (WIZ-40.16), so this reads nothing new
and stays the same for the same set. It is the cheapest cure for "each run sounds the same", and it is a hidden
behavior under `U1` until the user says yes, so it is proposal 4, not a decision.

### 2.3 How many audibly different songs

Call two songs audibly different when they differ **in class** in at least two of the four things the user named:
melody, harmony, form, groove. A class is coarse on purpose: for melody, the main idea's shape family and rhythm
family; for harmony, mode and verse loop; for form, the whole shape; for groove, feel, tempo band and kick family.
Songs in one class on all four still differ in their notes, so every figure below is a floor.

With class counts g, h, m, f:

- Songs differing in at least one: g x h x m x f.
- The largest set in which every two songs differ in at least two of four: the product of the three smallest counts.
- In at least three of four: the product of the two smallest.

| | Groove | Harmony | Melody | Form | At least one | Every pair in two | Every pair in three |
| --- | --- | --- | --- | --- | --- | --- | --- |
| The retired templates, a typical subgenre | 1 | about 4 effective | 5 rhythm rows, 1 shape | 3 | about 60 | about 12 | about 3 |
| The floors of 2.4, by entries | 8 | 12 | 42 | 9 | 36,288 | 864 | 72 |
| The floors of 2.4, by effective number | 4 | 6 | 12 | 4 | 1,152 | 96 | 16 |

Read honestly: a subgenre at its floors yields on the order of a thousand songs a listener would not call the same,
about a hundred of which are different in the way two songs by different writers are different, and about sixteen
that have almost nothing first-noticed in common. The retired templates yield about a dozen and three.

Two songs drawn at random, with the chance of a match on each of the four being one over its effective number (1/4,
1/6, 1/12, 1/4):

| They differ in | Chance |
| --- | --- |
| all four | 43% |
| at least three | 84% |
| at least two | 98% |
| one only, or none | 2% |

In a set of ten songs of one subgenre there are 45 pairs, so about one near-twin pair is expected even at the floors.
"Not like the last one" removes it.

### 2.4 The floors

For each subgenre; "eff." is the effective number of the shares in use for one kind of song and one mood.

| List | Entries at least | Eff. at least | No share above |
| --- | --- | --- | --- |
| Kinds of song | 4 | 3.5 | 40% |
| Moods with a mapping of their own | 5 of the 8 | 3 | 45% |
| Tempo bands | 3 | 2.5 | |
| Kick bars (or the dance kick's variants) | 8 | 4 | 30% |
| Backbeat variants | 4 | 2 | |
| Time-keeping ladders | 4 | 2.5 | |
| Percussion layers | 4 | 2.5 | |
| Fills: markers, medium, big | 6, 6, 5 | 4 each | |
| Intro shapes | 4 | 3 | 45% |
| Endings | 4 | 3 | 45% |
| Verse loops, a mode | 8 | 6 | 25% |
| Chorus loops, a mode | 6 | 4 | 30% |
| How the chorus relates to the verse | 4 | 2.5 | |
| Bridge openings | 4 | 3 | |
| Rates of change | 3 | 2 | |
| Main idea: shape families in use | 5 of 7 | 4 | 35% |
| Main idea: rhythm families in use | 4 of 6 | 3.5 | 40% |
| Main idea: odd details in use | 6 of 12 | 4 | |
| Line layouts, verse and chorus | 3 each | 2.5 | |
| Syllable plans | 6 | 4 | |
| Whole forms, a kind and a length | 3 | 2.5 | 50% |
| Arcs | 3 | 2.5 | 50% |
| Bass ways | 4 | 2.5 | |
| Figures, each state of each player | 3 | 2.5 | |
| Things done together | 4 | 3 | |
| The one surprise | 6 | 4 | |
| Sound palettes | 3 | 2.5 | |

Where a style is narrow by nature the floor is lowered in the open, with the reason: a twelve-bar blues has one form
family; four-on-the-floor has one kick; punk has two tempo bands. The floor then moves to where that style really
varies (the blues: feel, turnaround, stops, the answering partner, the lead's manner; house: the stab's rhythm, the
bass's way, the layer schedule).

### 2.5 Where rhythm rows should not be a list at all

(j) The retired templates pick a tune's rhythm from a list of rows. A list of rows is the surest road to sameness: a
listener learns five rows in an afternoon. The design already says rhythm comes first as a count of syllables and a
pattern of stresses (WIZ-28.2). So the main idea's and the lines' rhythms should be **made**, from a syllable plan, a
rhythm family, a start and the early-note pass (WIZ-28.3), and only then checked; the floors above then count families
and plans, not rows. A subgenre's data holds the idiom (three plus three plus two is at home here; sixteenth pushes
are not), not the rows.

-----------------------------------------------------

## 3. Populating It

### 3.1 The pipeline, a subgenre at a time (eight steps)

1. **Dossier.** Clean research under the fourteen headings, into the genre's note. Ends with the kinds of song and the
   "not this" list.
2. **Measure.** Pull what the datasets on this computer can give for the subgenre's tag: loop shares and their
   effective number, mode shares, section labels and whole shapes, kick and snare occupancy. Record each with its
   source and count. Where nothing can be measured, say so in the dossier.
3. **The professor's review** of the dossier (WIZ-38, as WIZ-1.14 already asks), before any data is written: are the
   kinds really kinds; is anything a neighbor's habit; what is the tell.
4. **Write the vocabulary as data**, list by list, in the order of section 2.2, each list with shares and source,
   inheriting the genre's and the family's pools where the subgenre has nothing of its own to say.
5. **The floor check**: a program counts entries and effective numbers and names each list under its floor.
6. **Thirty songs**: the sameness tests of section 4, and the style bands (the same thirty must still sit inside the
   subgenre's measured shares).
7. **The listening set** for the user: the reel, the twins, the mood ladder, the hooks bare (section 4.4).
8. **Correct by ear**, record what was learned in the note, and only then start the next subgenre (WIZ-60.13).

The two examples below are step 4 written out. Both are first drafts by judgment on the notes' practice and measures;
they have had no dossier research, no review and no listening, and their names are descriptions.

### 3.2 A band subgenre written out: folk rock

Chosen because it is chord-led and sung, as step 1 of the build wants. From the notes: strummed or picked guitar
first, light drums, a sparing lead, held endings (p); I IV and IV I, bVII in a third of songs, ii and vi each in four
or five in ten (m); every verse a full verse, no halved second verse (p); "comes home quiet" among its arcs (p); a
solo that paraphrases the tune (p); a pre-chorus rare (m, for roots styles).

**Frame.** Meter 4/4 (92%), 6/8 (8%). Tempo 72 to 144, in bands slow 72-92, middle 96-120, quick 122-144. Feel:
straight eighths (80%), a light sixteenth lean of 54 (12%), swung eighths 58 for the two-beat kind (8%). Timing a
little loose; the drummer behind the beat, the strummer on it. Keys: G, D, A, E, C (guitars lead). (j, on p)

**Kinds of song** (effective number 4.6). (j, on p)

| Kind, described | Share | Leads | Main idea | Form family | Band | Tempo | Harmony's part |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A picked chiming figure and a sung chorus | 30 | chords and the figure | sung hook; the figure opens the song | verse and chorus, a middle | picked guitar, strummed guitar, bass, drums, harmony voices | middle | I IV, bVII |
| Verses with a refrain line | 22 | the tune | the refrain line that closes each verse | verses in a row with a break | strummed guitar, bass, light drums, a reed or organ for the break | slow, middle | I IV V, ii, vi |
| The strummed engine | 18 | the strum's rhythm | sung hook over a strum that is itself a figure | chorus first, or verse and chorus | two strummed guitars, bass, drums, tambourine | quick | I IV, I V, IV I |
| Two chords and a ringing note | 15 | a drone and a slow tune | an instrumental theme or a refrain | verses in a row, one long climb | picked guitar, bass on long notes, soft snare, a pad | slow | I bVII, i IV |
| The two-beat, country-leaning | 15 | the tune and its answers | sung hook answered by a second guitar | verse and chorus, two verses first | strummed guitar, answering guitar in double stops, two-beat bass, brushed snare | middle | I IV V, the major II before V |

**Moods here.** Common: bittersweet 26, bright 24, tender 20, dreamy 12. Less common: playful 8, defiant 5, dark 3,
tense 2 (effective number 5.3). Brightest mode: major. Darkest: minor with a major IV. Section 5 gives what each
leans. (j)

**Whole forms**, by kind; "single" length shown, each with a short and an extended relative. (j, on m and p)

| Kind | Form | Share |
| --- | --- | --- |
| Chiming and chorus | intro, verse, chorus, verse, chorus, bridge, chorus, ending | 40 |
| | intro, verse, chorus, verse, chorus, solo over the verse, chorus, ending | 35 |
| | intro, verse, verse, chorus, verse, chorus, chorus, ending | 25 |
| Refrain line | intro, verse, verse, break, verse, verse, tag | 45 |
| | intro, verse, verse, middle eight, verse, break, verse, tag | 30 |
| | verse, verse, verse, break, verse, ending | 25 |
| Strummed engine | chorus, verse, chorus, verse, chorus, bridge, chorus, chorus | 40 |
| | intro, verse, chorus, verse, chorus, chorus, ending | 35 |
| | intro, verse, chorus, verse, chorus, break, chorus, ending | 25 |
| Two chords | intro, verse, verse, theme, verse, theme, ending | 45 |
| | intro, verse, theme, verse, theme, verse, ending | 30 |
| | theme, verse, verse, theme, verse, ending | 25 |
| Two-beat | kickoff, verse, verse, chorus, break, verse, chorus, tag | 40 |
| | kickoff, verse, chorus, verse, chorus, break, chorus, tag | 35 |
| | kickoff, verse, chorus, verse, bridge, chorus, tag | 25 |

Lengths: verse 16 bars at middle and quick tempos, 8 when slow; chorus 8; bridge 8; break 8 or a full verse.
Pre-chorus in the default form: 8% of songs.

**Starts with** (effective number 4.6): the figure alone for four bars and then the band on it 34; one strummed
guitar alone, then the band 22; the main idea stated by an instrument, then a drop to the verse 16; a count or a
pickup and straight in 12; the last line's chords as a kickoff 10; chorus first 6. (p for the shapes, j for shares)

**Ends with** (effective number 4.9): a held last chord 30; the opening figure alone once more 22; the last line
tagged two or three times, then held 18; a slowing into a held chord 14; players leaving one at a time 10; a fade on
the chorus with something still changing 6.

**Arcs** (effective number 3.7): rising in steps with a drop before the last rise 36; comes home quiet 26; one long
climb 22; a player added each section 16. Contrast: 4 of 10 by default; choruses lift by one or two things only.

**Verse loops, major** (effective number 10.5). One chord a bar unless noted. (m for the family, j for shares)

| Loop | Share | Loop | Share |
| --- | --- | --- | --- |
| I, IV | 16 | I, bVII, IV, I | 9 |
| I, IV, I, V | 12 | I, V, IV, I | 8 |
| IV, I, V, I | 10 | I, vi | 7 |
| I, bVII | 9 | I, ii, IV, I | 7 |
| I, vi, IV, V | 8 | I, IV, vi, V | 5 |
| I, V (two bars each) | 5 | I, iii, IV, I | 4 |

**Verse loops, minor and modal** (effective number 7.1): i, IV 20; i, bVII 18; i, bVII, bVI, bVII 14; i, bIII, IV, i
12; vi, IV, I, V heard as minor 12; i, iv 10; i, bVI, bIII, bVII 8; i, v 6.

**Chorus loops, major** (effective number 6.4): IV, I, V, I 20; I, IV, V, IV 18; IV, V, I, I 18; I, V, vi, IV 14;
bVII, IV, I, I 12; I, IV, I, V 10; vi, IV, I, V 8.

**How the chorus relates to the verse** (effective number 3.7): new loop starting on IV 36; new loop arriving home on
bar one 28; the verse's loop, marked in the chart (WIZ-16.8) 20; the verse's chords in another order 16.

**Bridge openings** (effective number 4.4): IV 32; vi 24; bVII 18; ii 14; bVI 12. All end on V, held; none uses the
chorus's loop.

**Rates of change** (effective number 2.7): one a bar 46; two bars a chord 34; one a bar quickening to two in the last
two bars 20.

**Approach chords** at open endings: V 30; IV (plagal) 24; bVII 16; V suspended and resolved 12; bVII then IV 10; a
walk in the bass 8. The plagal stop on a fourth bar as a chart mark: in 20% of songs.

**Key plan**: none 78; a verse in the relative minor with a major chorus 12; a flatward bridge 10; a lift for the last
chorus 0 (not this style).

**The main idea.** Carrier: voice 70; picked guitar 14; a reed or harmonica 8; organ 8.

| Shape family | Share | Rhythm family | Share | The one odd detail | Share |
| --- | --- | --- | --- | --- | --- |
| Falling line | 22 | Starts after beat one | 26 | A rest where a note is expected | 16 |
| Up to a peak and down | 20 | Starts before the bar line | 24 | One note an eighth early | 16 |
| Short notes into one long note | 16 | On the beat, long notes | 18 | The flat seventh in a major line | 14 |
| One note and a neighbor | 14 | Even eighths with one gap | 14 | An ending on 2 or 6 | 12 |
| A leap, then steps back | 12 | Anticipations before 3 and 1 | 12 | One wide leap in a stepwise line | 12 |
| Two notes rocking | 10 | Three plus three plus two | 6 | A long note off the chord, resolved late | 10 |
| A cell repeated a step higher | 6 | | | A repeat cut short | 10 |
| | | | | One note repeated past reason | 10 |

Effective numbers 6.2, 5.1 and 7.7. The hook in its chorus: first and last line 44; hook, other, hook, other 30; hook
three times and a closing line 26. Ending: settled 62, hanging 38. Blues mixture (a tune on 1, b3, 4, 5, b7 over
major chords): 12% of songs. Early notes: 12% of stresses in a verse, 20% in a chorus; no sixteenth pushes.

**Line layouts.** Verse: matched pairs 40; a long line and a tag 32; four lines with the third the only change 28.
Chorus: hook and answer, a running line, twice, then a tag 40; four lines with the hook first and last 36; short,
short, long 24. Bridge: a question and a lead-in 40; calls and answers 34; cells into a held note 26.

**Syllable plans**, a line each number (effective number 5.8): 8, 6, 8, 6 (22); 7, 7, 7, 5 (18); 9, 4, 9, 4 (16);
6, 6, 8, 6 (16); 10, 10, 10, 6 (14); 5, 5, 7, 5 (14).

**Kick bars**, eighths of one bar, `x` a kick (effective number 8.0). (m for the kick that moves, j for shares)

| Bar | Share | Bar | Share |
| --- | --- | --- | --- |
| `x..xx...` | 18 | `xx..x...` | 8 |
| `x...x...` | 16 | `x.x.x.x.` | 8 |
| `x...xx..` | 14 | `x..x.x..` | 8 |
| `x..x....` | 12 | `x.......` | 6 |
| `x....x..` | 10 | | |

A section draws one bar and a second as its fourth-bar variant, so the kick moves as measured kicks do.

**Backbeat**: full snare on 2 and 4, 50; rim click on 2 and 4 in verses and snare in choruses 26; brushed eighths with
accents on 2 and 4, 14; snare on 4 only 10.

**Time-keeping ladders**, from light to full: closed hat quarters, closed eighths, eighths with an open on the last,
ride 34; tambourine alone, closed eighths, half-open eighths, ride 26; shaker, closed eighths, ride on the bow, ride
with a crash each four 22; brushes throughout, growing by loudness alone 18.

**Percussion layer**: tambourine on 2 and 4 from the first chorus 36; none 28; tambourine in eighths in choruses 20;
shaker in sixteenths, soft 16.

**Fills.** Markers: an open hat on the and of four; one flam on four; two soft ghosts into one; a tom on the and of
four; the tambourine shaken through beat four; nothing but a harder beat one. Medium (a beat or two): two snares
before the bar; snare eighths from three; snare then one tom; a snare triplet on four; kick and snare trading eighths
on three and four; a bar's last half on the tambourine alone. Big (half a bar to a bar): snare eighths into two toms
down; snare sixteenths on four after eighths on three; toms down in eighths across the bar; a bar of kick alone; a bar
of silence with the strum carrying on. Not this: fast tom runs, crashes inside a fill.

**The bass**, by state; three figures each, described. (p for the ways)

| State | Way | Figures |
| --- | --- | --- |
| light | held roots | one note a chord; one note a bar; root on one and a soft fifth on three |
| medium | root and fifth, two-beat | root on one, fifth on three; the same with an eighth pickup into each new chord; root, fifth, octave over a bar |
| strong | roots with a lead-in and a climb | roots in the kick's rhythm with a step into each change; roots on the beats with a run up the scale in a phrase's last bar; a falling walk under a held chord |
| full | a second tune | a line moving when the singer holds; pumping eighths with an octave at each bar's end; a walk in quarters for the two-beat kind's chorus |

Lead-ins: a scale step 40; the new chord's fifth 26; a half step below 22; none, where the join is a ring-over 12.

**Guitar 1, picked**: light, single notes of the chord, one a beat; a two-note figure with an open string ringing; a
harmonic on the beat. Medium: the chiming arpeggio across three strings in eighths; the same with a suspended note
that resolves; an arpeggio that climbs one bar and falls the next. Strong: the arpeggio in eighths with a moving top
note; double stops between sung lines; the figure doubled an octave up. Full: ringing open chords let ring; the
figure over a strummed bed.

**Guitar 2, strummed**: light, one down stroke a bar, let ring; down strokes on two and four; a held chord. Medium:
down, down-up, up-down-up with the first stroke loudest; even eighths, low strings on the beats; a muted tick between
strokes. Strong: sixteenth strums with accents on a three-three-two; all six strings in eighths, ringing; pushes
ahead of beat three. Full: the strong figure with a second voicing higher on the neck.

**Who chops and who holds**: where both guitars are in, the picked one moves and the strummed one holds in verses,
and they swap in choruses. A pad (organ, soft) at most, from the second verse.

**Answers**: none in the first verse; the picked guitar in verse two; a reed or organ in the last verse; harmony
voices a third above the hook from the second chorus, on the hook alone. In the two-beat kind the second guitar
answers every second line in double stops.

**Player types by default**: drummer, the one who leaves most out 46, the one who anchors 38, the busy one 16;
bassist, the one who anchors 40, the melodic one 36, the one who leaves most out 24; picked guitar, the melodic one
50, the one who leaves most out 30, the busy one 20; strummer, the one who anchors 60, the busy one 40.

**Things done together** (effective number 4.3): a chord struck once and left to ring at a verse's last bar 30; a
push into the chorus 26; a stop on beat one with the voice running on 22; stops of two accents in a last bar 14; none
8. The one silence: a beat before the last chorus, in 40% of songs.

**The one surprise**: a bar added before the last chorus; the last verse sung over the bass and one guitar alone; the
minor iv once, in the last chorus's closing line; the bridge on one held chord; the tambourine alone for a bar; the
figure returning a third higher in the ending.

**Joins**: belong, a ring-over, a pickup, a snare pickup, a drop to one player, a tail and a breath, a re-intro on the
figure. Sound wrong: long builds, risers, stop and slam, tom cascades.

**Sound palettes**, by what each sounds like: a bright twelve-string-like picked guitar over a soft strum, round
bass, dry kit; two acoustic strums, a woody bass, brushes, a reed; a clean electric picked guitar with a soft organ
pad, a plain kit with tambourine.

**Style bands** the thirty songs must stay inside: major in 75 to 90%; bVII in 25 to 40% of major songs; vi in 35 to
50%; a chorus in 60 to 80% of songs; a solo or break in 30 to 50%; snare on 2 and 4 in 65 to 85% of bars.

### 3.3 An electronic subgenre written out: house

Chosen because the notes say one template is too broad for it (ARRANGING_ADVICE, Q23), which the kinds of song
answer. From the notes: a kick on every beat, an off-beat open hat, a clap on two and four, chords stabbing off the
beat (p); minor in six songs in ten, four chords at most for the whole track (m, for electronic dance as a whole);
straight or lightly swung, the swung kinds leaning the hats hard (p); parts enter and leave every eight or sixteen
bars; the hook is the rhythm of a stab or the bass line (p); exact repetition, one thing changing at a time (p).
Nothing below is measured but those lines.

**Frame.** 4/4. Tempo 116 to 130, in bands 116-120, 121-125, 126-130. Swing on the sixteenths: none 40; 54, 26; 58,
20; 62, 14 (the swung kind only above 58). On the grid, always; loudness in two or three levels with accents. Blocks
of 8 and 16 bars; a listening intro of 8 (WIZ-57.5).

**Kinds of track** (effective number 4.7). (j, on p)

| Kind, described | Share | Leads | Main idea | Harmony's part | Sounds like |
| --- | --- | --- | --- | --- | --- |
| Bright stabs and a voice-like hook | 28 | the stab's rhythm | a two-bar stab rhythm; a short hook of two or three pitches over it | four chords, major or minor | a percussive piano-like stab, a round off-beat bass |
| Deep: soft chords and a moving bass | 24 | the bass line | a bass figure of one or two bars under held sevenths and ninths | two chords, the brightest minor | a warm electric-piano-like chord, a soft low bass, a pad |
| The squelching line | 18 | one line | a sixteen-step line of few pitches made by accents, slides and octave jumps | one chord | a one-voice resonant bass whose brightness is played |
| Swung, with an organ-like bass | 15 | the bass and the hats' lean | a hollow bass figure that skips; chopped stabs | two or four chords, minor | a hollow organ-like bass, short bright stabs, shuffling hats |
| Drums and a one-bar figure | 15 | the drums | a one-bar figure on one or two pitches; a percussion figure of three against four | one chord | a dry kit with much percussion, a short low stab |

**Moods here.** The baseline is already minor and is not heard as sad. Common: bright 24, dreamy 20, playful 16,
tense 14, defiant 12, bittersweet 8, dark 4, tender 2 (effective number 6.0). Brightest: major, or minor with a major
IV and major sevenths. Darkest: natural minor on one chord with the semitone above home.

**The layer schedule (the form).** Sections in the style's words. "Single" length; each has a short and an extended
relative. (p for the shapes, j for the rest)

| Form | Share | Blocks, bars |
| --- | --- | --- |
| Two breakdowns | 30 | intro 8, groove 16, full 16, breakdown 8, build 8, drop 16, breakdown 16, build 8, drop 32, outro 8 |
| One long breakdown | 24 | intro 8, groove 16, full 32, breakdown 16, build 8, drop 32, outro 8 |
| Layers in and out | 22 | intro 8, plus bass 8, plus chords 16, plus the idea 16, full 32, minus the idea 16, minus chords 8, outro 8 |
| With a strip | 14 | intro 8, full 16, strip to drums and bass 16, full 16, breakdown 8, build 8, drop 32, outro 8 |
| A second idea | 10 | intro 8, groove 16, full 16, breakdown 8, drop 16 on the second idea, breakdown 8, drop 32 on both in turn, outro 8 |

Effective number 4.4. In the squelching kind and the drums kind there is no breakdown-and-drop drama by default:
"layers in and out" 60, "with a strip" 40.

**Order of entry** (effective number 4.6): kick, hats, bass, chords, the idea 30; kick and bass, hats, chords, the
idea 22; chords alone, kick, bass, hats, the idea 18; the idea filtered and alone, kick, hats, bass, chords 16; hats
and percussion, kick, bass, the idea, chords 14.

**Breakdowns** (effective number 3.9): the chords alone, held, the idea returning over them 32; the bass alone with
hats 24; the idea alone with its brightness closed and opening 24; a clap and the voice-like hook alone 20.

**Builds** (effective number 3.7): a snare roll doubling its speed over eight bars with the kick out for the last two
34; the kick out and the hats opening, a bar without drums before the drop 28; the idea's brightness opening over
eight bars, straight in 22; a beat of silence only 16. Never a tom fill; never a slowing.

**What the second drop adds** (effective number 4.9), one thing: a ride on the beats 24; the idea an octave up 20; the
bass's second variation 20; a percussion layer 18; the stab's notes held longer 18.

**The one thing that changes, each eight or sixteen bars**, drawn without repeating: the open hat enters; the hats
move from eighths to sixteenths; the clap gains a soft hit before it; a percussion layer enters; the stab's notes
lengthen; the stab gains its upper octave; the bass's second variation for four bars; the idea moved up a fourth for
a phrase and back; brightness opens a step; the kick drops its fourth beat on a phrase's last bar.

**Harmony, minor** (effective number 8.4). A chord lasts as the rate of change says.

| Loop | Share | Loop | Share |
| --- | --- | --- | --- |
| i alone | 18 | i, bVI | 9 |
| i, bVII | 14 | i, iv | 8 |
| i, bVI, bIII, bVII | 14 | bVI, bVII, i, i | 8 |
| i, IV | 12 | i, bIII, bVII, IV | 5 |
| i, v | 9 | i, bVII, bVI, bVII | 3 |

**Harmony, major** (effective number 6.1): I, IV 24; I, vi, ii, V 18; I, ii 16; IV, I 14; I, bVII 12; I, iii, IV 10;
I alone 6.

**Rates of change** (effective number 3.9): one chord throughout 26; two bars a chord 30; four bars a chord 22; one a
bar 22.

**Chord colors** (effective number 4.5): plain minor triads moved in parallel 28; minor sevenths 26; minor ninths and
major sevenths 22; suspended chords 14; a stab of root and fifth only 10. The deep kind draws only from the second
and third.

**The stab's rhythm**, sixteen steps a bar, two bars where shown; `x` a hit (effective number 10.6). These are the
main idea in the first kind and an accompaniment elsewhere.

| Row | Share |
| --- | --- |
| `..x...x...x...x.` | 12 |
| `...x..x...x..x..` | 12 |
| `x..x..x...x..x..` | 10 |
| `..x..x....x..x..` | 10 |
| `x..x..x..x..x...` | 9 |
| `...x...x..x...x.` | 9 |
| `..x...x..x....x.` then `..x...x...x..x..` | 9 |
| `x.....x..x......` then `..x...x..x...x..` | 8 |
| `.x..x..x..x..x..` | 8 |
| `..x.......x..x..` | 7 |
| `x..x....x..x....` | 6 |

A stab figure of three or five steps against sixteen, written as a pattern of that length (WIZ-2.4): in 12% of
tracks, in the drums kind and the squelching kind above all.

**The bass, its ways** (effective number 5.4), each with three figures:

| Way | Share | Figures |
| --- | --- | --- |
| Off-beat | 26 | one short note between each pair of kicks; the same with the fourth note an octave up; the same resting on the bar's last off-beat |
| A syncopated two-bar figure | 22 | root on the and of one and the a of two, a step up before the change; a figure that rests on beat one of its second bar; root, fifth, flat seventh in a three-three-two |
| Octaves | 16 | low on the beat and high off it in eighths; the same in sixteenths for the last bar of four; low, low, high with a rest |
| Rolling sixteenths between the kicks | 14 | three notes a beat with the kick's place empty, one pitch; the same with the last note a step up; the same with every fourth beat silent |
| The hollow skipping bass (the swung kind) | 12 | two short notes before beat two and a long note across three; a note on the a of one and the and of three; an octave drop on four |
| The squelching line (its own kind) | 10 | made, not listed: home on half the steps or more, three to five pitches, two to five rests, accents mostly off the beat, one to three slides, one or two octave jumps (ELECTRONIC, "The Acid Line in Detail") |

**Drums.** The kick is on every beat; its variants (effective number 3.9): plain 40; a soft kick on the step before
beat one 20; an extra kick on the last sixteenth of the bar 16; the fourth beat dropped on a phrase's last bar 14; a
soft kick on the and of four 10. Backbeat: clap on 2 and 4, 40; clap and snare together 20; clap with a soft hit a
sixteenth before 16; snare alone 14; a rim on 2 and 4 in thin sections and the clap when full 10. Hats (effective
number 5.6): open on every off-beat with closed sixteenths between 24; open on the off-beats alone 20; closed
sixteenths with the second and fourth louder 18; closed eighths with an open on the and of four 14; swung sixteenths,
the off-beat open short 14; a shaker in sixteenths and no hat 10. Percussion layers, eight, drawn evenly: a rim
figure of three against four; a pair of hand drums on the a of two and the and of four; a tambourine on the off-beats;
a ride on the beats, at the peak only; a low tom on the a of two; a wood block in three then two; a cowbell on the
ands; a soft second clap answering a bar late. Each pattern has an A and a B variation that differ in one step.

**Machine fills**, six, drawn evenly: the kick out for two beats; the kick out for a bar; a clap doubled in the last
beat; the open hat held through beat four; a snare roll in sixteenths over the last half bar, getting louder; a beat
of silence.

**The lead or voice-like hook**, where the kind has one: shape families, one note and a neighbor 34, two notes rocking
24, short notes into one long note 18, falling line 14, a cell repeated a step higher 10; rhythm families,
anticipations before three and one 30, three plus three plus two 28, starts after beat one 24, even eighths with one
gap 18; two or three pitches; looped unchanged; absent from the first sixteen bars.

**A controller's shape as part of the idea** (effective number 4.6): brightness opening over sixteen bars and shut at
the breakdown 30; opening over the build only 22; a slow rise and fall over thirty-two bars 20; note length growing
over sixteen bars 16; a rhythmic gate of three against four 12. The Apply tab's line says which controller and what
kind of sound wants it (WIZ-2.6).

**Arcs**: build and drop, twice 40; a player added each section 26; one long breakdown 20; level, with small
variation inside it 14 (effective number 3.5).

**Ends with**: layers out in the reverse of their entry 46; the kick and the idea alone, then the idea 22; the
breakdown's chords alone 18; a stop on the bar after the last drop 14.

**The one surprise**: a bar with no kick in the middle of a drop; the idea's last note thrown up an octave once; a
chord from outside the loop for one phrase; the hats swapped for the shaker for eight bars; the bass alone for two
bars; the clap moved to every beat for the last bar of the build.

**Sound palettes**: bright and percussive (piano-like stab, round bass, crisp hats); warm and soft (electric-piano-like
chords, sub bass, pad, soft clap); dry and hard (short low stab, tight kit, much percussion); resonant and moving (the
one-voice line, dry kit, nothing else pitched).

**Style bands** the thirty tracks must stay inside: a kick on every beat in 95% of drummed bars; minor in 50 to 70% of
tracks; four distinct chords at most; no bar with a tom fill; identical bars, part by part, above 80% inside a block
(here exact repetition is the style, and too little of it fails).

-----------------------------------------------------

## 4. Tests Against Sameness

These are tests of a **population** of songs: thirty songs of one subgenre from thirty sources, with every choice left
at "any" or "(from subgenre)". They report; they never tune a preset (WIZ-1.25) and their thresholds change only with
the user's yes (WIZ-60.13). They are separate from WIZ-60.11, whose "sameness" means that one set of choices makes one
song.

### 4.1 The four distances

| Thing | What is compared | The distance |
| --- | --- | --- |
| Melody | The main idea, moved to one key: its onsets on a sixteenth grid over two bars; its contour as up, level, down between notes; its degrees; where its peak and its longest note fall | 0.5 of the share of grid places where one has an onset and the other has not; 0.3 of the edit distance between the contours, divided by the longer; 0.2 of the same on the degrees. Then the same for the verse's first line, at half weight. |
| Harmony | Mode; the verse's and the chorus's loops as degrees and qualities; chords a bar by section; how the chorus relates to the verse; each section's ending type | 0.2 if the modes differ; 0.5 of the edit distance between loops, divided by the longer, verse and chorus averaged; 0.3 of the difference in chords a bar, capped. |
| Form | The row of section kinds with their bars; the Energy of each section, resampled to sixteen points | 0.6 of the edit distance between the rows, divided by the longer; 0.4 of one minus the correlation of the two Energy curves, halved. |
| Groove | Kick, backbeat and time-keeping rows of a verse bar and a chorus bar; the bass's onsets against the kick; swing; tempo band; half time or not | The share of grid places that differ, weighted kick 0.4, backbeat 0.2, time-keeping 0.2, bass 0.2; plus 0.15 for another feel and 0.1 for another tempo band, capped at 1. |

Two songs are **the same in** a thing when its distance is under 0.25. The number 0.25 is a starting value with a
baseline to check it against: the same melody distance, run over every pair of tunes of one dance type in the
public-domain tune collections, shows how far apart human tunes of one narrow style lie. The wizard's spread within a
subgenre should be no narrower than that. Chord loops and whole shapes have their baselines in the tagged chord
dataset; kick bars in the drummers' recordings.

### 4.2 What fails

For thirty songs (435 pairs) of one subgenre:

| # | Check | Fails when |
| --- | --- | --- |
| 1 | Twins | more than 5% of pairs are the same in three or more of the four |
| 2 | Two things | fewer than 90% of pairs differ in at least two of the four |
| 3 | Melody | more than 10% of pairs are the same in melody; or one shape family, or one rhythm family, holds more than 40% of the thirty |
| 4 | Harmony | one pair of verse and chorus loops is in more than 15% of the thirty; or the effective number of verse loops drawn is under 6 |
| 5 | Form | one whole form is in more than 35% of the thirty; or the effective number is under 3 |
| 6 | Groove | more than 30% of pairs are the same in groove; or the effective number of kick bars drawn is under 4 |
| 7 | The opening | one intro shape opens more than 45% of the thirty |
| 8 | Only the fills differ | with fill bars, markers and loudness set aside and both songs moved to one key, a player's bars in one song are found note for note in another song in more than 10% of bars for the bass and the chord players, 25% for the drums, and any whole line of a tune at all |
| 9 | Clusters | joining songs that are the same in three of four, the largest group holds more than 20% of the thirty |
| 10 | Each choice does its job | changing a choice and nothing else fails to move the thing it is for: the kind moves who leads or the form family; the mood moves at least three of mode, tempo band, rate of change, register, density and articulation; the arc moves the Energy curve |
| 11 | Still the subgenre | the thirty fall outside the subgenre's style bands (its measured shares where there are any) |
| 12 | Floors | a list is under its floor in entries or in effective number |

Check 8 is the user's own words made a test. Check 11 is the other side of the bargain: variety that leaves the style
is not variety of the style. In the electronic subgenres the kick is left out of check 8 and of the groove distance,
and the stab's and the bass's rows carry the weight.

The thresholds are consistent with section 2.3: at the floors, 2% of pairs are expected to match in three or more, so
check 1 fails only when something is well short.

### 4.3 The report

One table a subgenre, as the retired `monotony_report` gave for bars within a song: for each of the four things, the
effective number drawn, the share of same pairs, the commonest value and its share; the nearest pair and the farthest
pair, named by their sources so that they can be heard; and the lists under their floors. A second line a song: its
nearest neighbor and in how many of the four they agree.

Thirty songs a subgenre is slow for the everyday check. A small run of six songs for each of two or three subgenres
belongs there, checks 8, 10 and 12 only; the full population runs with the push's tests. Its time is measured before
it is placed (`PR8`).

### 4.4 Listening, for what numbers miss

Numbers cannot hear a sound, a feel, or whether a hook is any good. Each of these is a small set of files beside the
sets, as WIZ-60.12 has them.

1. **The reel.** Twelve songs of one subgenre, twenty seconds each from the main idea's first statement, back to
   back. The listener writes one line for each. Two lines that read alike are twins, whatever the numbers said.
2. **The openings reel.** The first ten seconds of the same twelve. This catches sameness of sound and of intro, the
   first thing heard and the thing no distance above measures.
3. **Twins and strangers.** The three nearest pairs by the numbers, side by side: are they the same song? The three
   farthest: are they still the subgenre?
4. **Hooks bare.** The twelve main ideas alone, each twice. Can they be told apart the next day (HOOKS, "Testing a
   Hook")?
5. **Rhythm section alone, and chords alone.** Drums and bass of the twelve; then the `CHORDS` guide of the twelve on
   one plain sound. Sameness in groove and in harmony each heard with nothing to hide behind.
6. **The mood ladder.** One song, every choice held, each mood in turn. Then blind: the listener names the mood. A
   mood named right less than about six times in ten is not carrying, and its mapping is reworked.
7. **Which subgenre?** One song from each subgenre of a genre, shuffled. A subgenre taken for its neighbor has leaned
   too far.

-----------------------------------------------------

## 5. Moods

### 5.1 Why four is too few, and why mode alone is too little

The design gives four moods, bright, bittersweet, dark and tense, and says a mood picks the mode and the part of the
harmonic family (WIZ-16.2, WIZ-59.2). Two things are wrong with that for variety. First, dark and tense both land in
minor, and bright and bittersweet both in major, so the mood as designed has two audible outcomes. Second, mode is
not mood: a fast minor dance track is not sad, a slow major song can be the saddest thing on a record, and in several
subgenres minor is simply the baseline (electronic dance music is minor in six tracks in ten, m). A listener hears
mood from tempo, register, how often the chords move, how dense and how detached the playing is, at least as much as
from the scale (j, on general theory of two axes: how pleasant, how stirred).

### 5.2 A working set of eight

Descriptions, for the user to name. Each is a lean, never an absolute: it moves each value a third of the way along
the **kind's own window**, so every mood works in every subgenre and none is walled off (`PR6`). Each subgenre says
which moods are common for it and lists them first.

| Mood, described | Mode and marker chords | Tempo | Rate of change | Register and tune | Density | Articulation | Rhythm | Arc and ending |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bright | the brightest the subgenre has: major; major with the flat seventh in riff rock; minor with a major IV where minor is the baseline | upper middle | one a bar, home on bar one | high chorus; thirds and fifths; a shape that rises | middle | ringing, open | on the beat, early notes at the style's share | rising in steps; closed, held |
| Playful | major with one borrowed turn (the major II, or bVII) | upper | quick, two a bar at the ends of sections | middle; leaps; rocking and chant shapes | busy, with rests | short, detached | the top of the style's syncopation; a lean of swing where the style allows; stops | starts big or steps; a hard stop |
| Tender | major on its soft side: ii, vi, IV; major sevenths where the style has them | lower third | two bars a chord | low to middle, narrow; falling line | sparse | connected, soft | few early notes; long pickups | one long climb, or comes home quiet; a slowing into a held chord |
| Bittersweet | major leaning on vi; a loop that starts on vi; the minor iv once | middle | one a bar | a bright tune over sad chords; falling line, an ending on 2 or 6 | middle | connected | early notes at the style's share | steps with a drop; a turn to vi before the true close |
| Dreamy | major with the major II and no IV, or minor with a major IV; added and suspended notes | lower middle | very slow; a held bass under moving chords | few long notes, high; a pad | sparse, sustained | ringing, overlapping | almost no syncopation; a figure of three against four | a swell and a fade; left hanging |
| Dark | natural minor with bVI and bVII | lower middle | slow or still | low; centered on the home note; narrow | Size up, Busy down | heavy, sustained | on the beat | one long climb; closed on the minor home chord |
| Tense | minor with the flat second or a borrowed major V; a held V; home kept off strong bars | upper | either fast or one chord held | repeated notes and half-step neighbors | busy, short | muted, clipped | the top of the style's syncopation; an odd-length figure; the one irregular bar likelier | build and release; left open, a hard stop |
| Defiant | minor or major with flat-side major chords: i, bVII, bVI; I, bVII, IV | upper middle | one a bar, or a riff | high, long notes on the beat: the anthem shape | Size high | accented, ringing | on the beat, with pushes | loud choruses and quiet verses; a big finish |

The cells are practice for the single habits (which chords mark which mode; what a ballad does) and judgment for the
bundles. Each subgenre's data may override a cell where its style says otherwise, with the reason.

### 5.3 How mood stays a simple choice

- One field, Mood, with one plain word a row, the subgenre's commonest first. Nobody is asked for a mode, a tempo band
  or a rate of change (WIZ-59.12).
- What the mood moved is shown where it lives, marked as coming from the mood: Scale on the Genre tab as today, Tempo
  with "(from mood)", Arc and Ends with on the Form tab. A person changes any of them and the mood still holds the
  rest; Bksp gives a field back to the mood. Nothing is hidden (`U1`).
- A mood is never refused and never warned about. A tender punk song is the person's to make, and the window keeps it
  punk.
- The two axes stay inside. If a ninth choice is ever wanted, it is a second mood blended, not a gauge.

-----------------------------------------------------

## 6. The Retired Style Templates, Judged

Asked for in addition: do the templates need improving, and by how much? Drastically. Read in the files, not run.

### 6.1 What a template holds, counted

| | Rock | Sixties pop | Soul and funk | Blues | Electronic |
| --- | --- | --- | --- | --- | --- |
| Subgenres | 9 | 7 | 6 | 6 | 14 |
| Kinds of song within a subgenre | 4, in hard rock alone | none | none | none | none |
| Moods | none | none | none | none | none |
| Drum beats | kick 11, snare 4, cymbal 7, for the genre | 8 named beats, about one a subgenre | 6, exactly one a subgenre | 8, one or two a subgenre | kick 10, backbeat 7, hat 5, for the genre |
| Fills, a size | 1 | 1 (small and medium the same) | 1 | 1 (small and medium the same) | 4 in all |
| Bass ways, and bars of figure in each | 6; 1 bar each but one | 5; 1 bar each but one | 6; 1 or 2 bars | 5; 1 or 2 bars | 9; 1 or 2 bars |
| Chord-player figures | guitar 7, keys 2, 1 bar each | guitar 4, keys 5, 1 bar each | guitar 3, keys 4, 1 bar each | comping 6, 1 bar each | chords 4, arp 5 |
| Progressions | 21, one list for the genre, weighted by four families | 10, one list, no families | 10, one list, no families | 5 forms of the twelve bars | 9, one list, no families |
| Tune rhythm rows | 5, and 3 answers, for all nine subgenres | 5 and 2 | 4 and 2 | 4 and 4 | 4 and 1, for all fourteen |
| Hook shape | one ("arch") for the genre | one ("arch") | one ("call") | none | one ("chant") for the genre |
| Forms a subgenre | 3 or 4 | 2 or 3 | 2 or 3 | 2 or 3 | 2 or 3; four subgenres have none of their own |
| Plan of energy | one row of numbers a subgenre | the same | the same | the same | none |
| States of a player | one figure, here and there a second for the chorus | the same | the same | the same | one |

Against the floors of section 2.4 a retired subgenre supplies, of its own, one row of ten to thirteen picks and a few
overrides. The forms are the one list near its floor.

### 6.2 What is wrong across all of them

1. **A subgenre is a row, not a vocabulary.** Its one drum beat, one bass way and one guitar way are its "usual"
   picks; a song either takes them or draws from the genre's whole list, which then no longer sounds like the
   subgenre. There is no middle: no set of grooves that are all this subgenre's.
2. **The tune is the same writer on the same handful of rows for a whole genre.** Five rows serve a rock and roll
   shouter, a punk song and a ballad; four serve trance, minimal techno and chiptune. One hook shape a genre. This is
   the largest single cause of sameness, and of genres "sounding alike in the wrong way" (WIZ-1.19 says as much).
3. **A figure is one bar.** A bass way described in the notes as never repeating a bar exactly is written as two
   bars. Every state the new design wants (light, medium, strong, full, each a different thing to play) has at most
   two of its four written, and usually one.
4. **Harmony is shared where it should differ.** Outside rock no subgenre has a harmonic family: a bubblegum song and
   a baroque-pop song draw from one list with one set of shares. The lists are also short on the style's own marks:
   no minor iv and no major II before V in sixties pop (m, a fifth and four in ten of songs), no sevenths or richer
   colors for the Detroit kind or disco, no Dorian vamp by name for funk.
5. **No kinds, no moods, no arcs to choose from.** One energy row a subgenre means one arc. Only hard rock shows what
   a subgenre should look like, with four kinds, and it is the model to copy.
6. **One fill a size.** "Never the same twice" is kept by alternating sizes, so a listener hears the same three
   fills in every song of a genre.
7. **Nothing for joins beyond a short list of tails**, and nothing the band does together but stops.
8. **Labels that do not match their data**, which a rebuild should not carry over: the rock progression named "one
   five six four" is written I, IV, vi, V; punk is filed under the sixth-degree family while its own usual
   progression is three chords.

### 6.3 Subgenre by subgenre

**Rock.**

| Subgenre | Has of its own | Lacks, or has wrong | Verdict |
| --- | --- | --- | --- |
| Rock and roll | a swing, a twelve-bar verse with the refrain as hook, three forms, stops | kinds (shuffled, straight, the one-chord three-then-two beat; piano-led against guitar-led); one twelve-bar pattern while the blues file holds five; one boogie figure; no glissando or stop figures written; the riff-shaped solo | rebuild; share the blues forms |
| British invasion | energy numbers only | its harmony is filed as "pop" with I vi IV V as usual, where the measures say I IV, I V, bVII in a third and bridges on IV with II V; no kinds (the beat shouter, the minor jazz-leaning group, the ballad); one harmony-voice figure; nothing for the thirty-two bar form's refrain | rebuild |
| Folk rock | intro and verse lengths, a waiting answerer | no form of verses with a refrain line, which is half the style; one arpeggio bar; no kinds; no "comes home quiet" | rebuild (section 3.2 is the draft) |
| Hard rock | four kinds, a riff recipe, sixteen-bar verses | one riff recipe (chords on accents); no single-note or pedal-tone riff; kick not tied to the riff by data; one solo shape | extend; the best of the nine |
| Arena rock | pre-chorus forms, longer intro and solo | the keyboard figure as opening hook; the prelude and the hit; the held-back chorus; its usual progression is the mislabeled one; no kinds (anthem, riff-first, keyboard-led) | rebuild |
| Punk | fast tempo, flat energy, stops, no setup chords | too broad for one row (early, the fast two-step kind, the pop kind); no punk drum beat in the kick or snare lists at all; wrong family; one tempo | split into two or three, rebuild |
| New wave | kick on every beat, handclaps, eighth bass | too broad (angular guitar bands, synth bands); no synth hook, the genre's keys list being two figures; minor loops are six for the whole genre | split, rebuild |
| Rock ballad, six-eight ballad | a lean of loudness, a long solo | the same row twice in two meters; organ only, no piano; one arpeggio; the power ballad's late entries are numbers, not a schedule | merge as one subgenre with a meter choice, rebuild |

**Sixties pop.**

| Subgenre | Has of its own | Lacks, or has wrong | Verdict |
| --- | --- | --- | --- |
| Sunshine | a groove, flute, block harmony | stacked voices as the hook; kinds; its own chords | rebuild |
| Baroque | harpsichord, strings, oboe, verses-and-bridge forms | lines that move like older music are one broken-chord bar; falling bass is one eight-chord pattern | rebuild |
| Soul pop | snare on every beat, the busy bass | overlaps sixties soul (ARRANGING_ADVICE, Q23); the busy bass is two bars | merge or define by sound, rebuild |
| Big studio | the three-hit drum figure, strings, a build | the wall is doubling and percussion layers, of which there are four for the genre; energy that rises by adding the mass | rebuild |
| Bubblegum | chorus-first forms, a groove | fine as a row; no vocabulary behind it | rebuild, small |
| Folk pop | chiming arpeggio, harmonica | near folk rock with lighter drums; nothing else its own | rebuild as a leaning subgenre |
| Waltz ballad | meter, forms | one bar of everything in three | rebuild |

All seven share one chord list, one set of tune rows and one hook shape. The semitone lift for the last chorus, a
trademark of the style (m, p), is nowhere.

**Soul and funk.**

| Subgenre | Has of its own | Lacks, or has wrong | Verdict |
| --- | --- | --- | --- |
| Sixties soul | sections | the three houses of the notes are one row; horns have two riff bars | rebuild with kinds |
| Southern soul | the pushing kick, organ, plagal chords, forms | the laid-back backbeat is not data; one beat | rebuild |
| Soul ballad | twelve-eight, a lean of loudness | triplet fills; gospel piano moves; two tune rows in 12/8 | rebuild |
| New orleans | second line beat, a groove, tumbao bass | one beat where the style is the drummer's variation; its usual chords are the twelve bars only | rebuild |
| Funk | ghost-note beat, on-the-one bass, a groove | too broad (one-chord vamp, chord-rich); the puzzle of small interlocking parts needs many small parts and has one each; one scratch bar | split, rebuild |
| Disco | four on the floor, congas, octave bass, a break form | one hat pattern; no strings; no rich chords; the break as layers returning | rebuild |

One beat a subgenre means the groove of a subgenre never varies at all. The hook shape "call" serves the ballad and
disco alike.

**Blues.**

| Subgenre | Has of its own | Lacks, or has wrong | Verdict |
| --- | --- | --- | --- |
| Shuffle, texas shuffle, driving shuffle | a beat each, a comping bar each | they differ only in feel (Q23): one subgenre with a feel choice | merge, rebuild |
| Slow blues | twelve-eight, energy | one slow beat, one slow walk; no stop-time verse | rebuild |
| Minor blues | the minor twelve bars | nothing else its own | a kind or a mood of slow blues |
| Jump blues | swing ride, horn riffs, the two-five form | two riff bars; no trading | rebuild |

The form is fixed by the style, so the blues is where sameness is most at home and where the templates give least:
no vocabulary of turnarounds and endings, no eight- or sixteen-bar forms, no one-chord boogie, none of the three lead
manners in the notes, stops as the only thing done together, and the small and medium fills the same fill.

**Electronic.**

| Subgenre | Has of its own | Lacks, or has wrong | Verdict |
| --- | --- | --- | --- |
| House | forms, section lengths, piano stabs (two bars) | too broad (Q23); no acid; one bass figure; one stab rhythm | rebuild with kinds (section 3.3 is the draft) |
| Techno, minimal techno | forms, a one-note bass, one stab | the track is a slow change of one sound, and there is no controller shape in the data; minimal is a setting of techno (Q23) | merge, rebuild |
| Trance | a long breakdown plan, gated chord | its tune is a slow line traced by a chord figure's top notes, written by the genre's "chant" rows | rebuild |
| Synth-pop, hi-nrg, italo | a row each | they are songs with choruses and take the dance forms by default, which is wrong; no forms of their own | move onto the song model (WIZ-2.5), rebuild |
| Electro | forms, a broken kick | the drum pattern is the hook and there is one | rebuild |
| Drum and bass, big beat | forms; a break | too broad (smooth, dark); break vocabulary is one or two | rebuild |
| Dubstep | forms, a wobble (two bars) | too broad (sparse early, later aggressive); the hook is the rhythm of a tone changing, which notes alone cannot hold without a controller shape | rebuild |
| Ambient, downtempo | forms | no arc of their own (a swell and a fade); loops of unequal length | rebuild |
| Chiptune | a fast arpeggio | a strong tune written by "chant" rows; no verse and chorus by voices | move onto the song model, rebuild |

One harmony list serves all fourteen, with a pop loop of four major-key chords at a sixth of the draws beside
one-chord techno. One set of tune rows and one hook shape serve all fourteen. There is no plan of energy, no join
vocabulary and no A and B variation, which is how machine music is thought (DRUM_MACHINES).

**Experimental**: dropped by the design (WIZ-1.24); not judged.

### 6.4 What is worth keeping

As the design already says (WIZ-1.18), as data to review and never as a target: the drum bars, as one entry each in a
subgenre's kick list; the forms lists, the best part of the files; the five forms of the twelve bars; hard rock's
four kinds, as the pattern for every subgenre; rock's idea of harmonic families; the per-subgenre swings, lengths and
tails; the sounds lists as a first palette. All of it together is roughly a tenth of what the floors ask.

### 6.5 How to rebuild, and in what order

1. **The shape of a subgenre's file first**, with every list of section 2.2, its floors, and the floor check, before
   any data is moved. Extending the old shape is the wrong road: it has nowhere to put a kind, a mood, a state or a
   family.
2. **The shared pools**, since most subgenres lean on them: the harmonic families (roots, flat-seven, sixth-degree,
   the sixties writers' family, the rich soul family, the twelve-bar forms, the minor dance loops, the one-chord
   vamps); the rhythm idioms by feel (straight eighths, swung, sixteenths, twelve-eight, four on the floor); fills by
   feel and size; joins and things done together; the hook's families; the mood table.
3. **The first subgenre in full**, the chord-led sung rock one of step 1, to its floors, through the whole pipeline
   of section 3.1, so that the pipeline itself is proved.
4. **The rest of rock**, splitting punk and new wave and merging the two ballads; then sixties pop; then soul and
   funk, splitting funk; then the blues, merging the shuffles: the order of WIZ-1.14.
5. **Electronic last**, on WIZ-2's model: house with its kinds first; techno with minimal as a setting; the song-form
   subgenres moved onto the song model.
6. Within each: kinds, then grooves and the bass, then harmony, then the main idea's shares and the line layouts,
   then states and figures for each player, then joins, endings and surprises. A retired row is read at the start of
   each as one entry, never as the list.

-----------------------------------------------------

## 7. Musical Risks

Stated apart from cost. Each is from the notes unless marked (j).

1. **Variety against identity.** Every entry added to a list is a chance to leave the style. A style is also what it
   leaves out. Check 11 and the "which subgenre" reel are the guard; without them variety becomes a genre blender.
2. **Mud.** "Averaging many styles together makes mud" (notes README). Free draws across things that fight (flat-side
   and sharp-side chords; a feel and a bass way of another feel) make songs no band would play. The bundle of 2.2 is
   the guard, and it must stay small.
3. **Mode is not mood.** A mood that only swaps the scale gives minor songs that are not dark and major ones that are
   not bright. The window-relative table of 5.2 is the answer, and the blind mood test is its proof.
4. **Weaker hooks.** A wider spread of hook shapes admits the shapes that lean on words or on a sound: a chant on one
   note is strong sung and dull on a plain instrument. Shares by subgenre and the hooks-bare reel guard this; a shape
   may need a carrier with it.
5. **Distance rewards the odd.** Any program that draws to be far from the last song will drift toward strange songs.
   The tests only report, and "not like the last one" only avoids a match in class; nothing ever maximizes distance.
6. **Electronic music wants sameness inside a track.** Variation and loose timing are its tell. Variety there lives
   between tracks, never within one; check 8 is reversed inside a block for those subgenres.
7. **The long tail of harmony holds weak loops**: ones whose home falls on weak bars and is heard in another key (m).
   WIZ-16.4 marks them; the tail's shares stay small.
8. **Everyone busy.** Player types drawn freely can seat four busy players. The budget of note starts (WIZ-21.11) and
   a rule that types are not all alike guard it.
9. **The key lift, the fade, the extra bar** are period marks; drawn outside their styles they date a song at once.
10. **The blues and the twelve bars.** With the form fixed, a population test on form always "fails"; the floors must
    move to feel, turnaround, stops, answers and the lead's manner, or the blues is forced to vary where it does not.
11. **Small and crowd-made samples** bias shares; a share from the tagged chord dataset is low trust (`GENRES.md`),
    and blues, country, gospel and punk drum measures are small.
12. **Accidental resemblance** rises with the number of narrow, familiar hooks made (WIZ-28.22). More variety makes
    more hooks; making one again stays the answer.
13. **Sound.** Twelve songs on the same General MIDI kit and the same two guitars sound alike whatever the notes do
    (j). Palettes and the openings reel are the guard; this is the sameness no note-level test sees.
14. **Rhythm rows as lists** go stale; rhythm made from syllable plans can come out square or unsingable until the
    checks of PHRASING are in.

-----------------------------------------------------

## 8. Cost

Stated apart from risk. All estimates are mine and rough.

- **Data.** A subgenre at its floors shows about 250 to 350 entries, as the two examples do. With pools inherited,
  80 to 120 are its own. The five genres hold 42 subgenres; with the splits and merges of section 6, about 45. That
  is 4,000 to 5,500 entries of a subgenre's own and about 1,000 to 1,500 in shared pools, each with a share and a
  source. The retired templates hold perhaps a tenth of that.
- **Research.** One dossier a subgenre under fourteen headings, a review, and corrections: about 45 of each. The
  electronic ones cost more for having nothing measured.
- **Measuring.** Tools to pull loop, form and kick shares by tag from what is on this computer, and the distance
  baselines from the public-domain tunes. Development tools only; nothing shipped but numbers with sources.
- **The user's ears.** A subgenre's listening set is about four minutes for the reel, two for the openings, three for
  the mood ladder, three for twins and strangers, two for hooks bare: about fifteen minutes with notes, eleven hours
  or so across 45, on top of the listening sets WIZ-1.28 already asks for each building step.
- **The program.** A floor check; four distances; a population runner and its report; "not like the last one"; a
  mood table with windows; rhythm made from syllable plans. The population run makes thirty songs a subgenre, 1,350
  songs in all, and must be timed before it is placed in any check.
- **The page.** Mood grows from four rows to eight; the kind of song needs its picker filled for every subgenre; more
  fields show "(from mood)". No new tab.
- **Names.** Every kind of song in every subgenre, about 200, and eight moods need names from the user (`D1`).
- **What it costs not to.** A wizard at the retired templates' depth yields about a dozen songs a subgenre before a
  listener hears the machine.

-----------------------------------------------------

## 9. The Proposals

Numbered, each with a suggested ID. `WIZ-62` to `WIZ-65` are the next free idea numbers as read today; items under an
existing idea take its next free number. Where a proposal disagrees with the design, it says so.

-----------------------------------------------------

1. **A new idea, variety within a subgenre** (suggested `WIZ-62`): the model of section 2: the thirteen draws, what
   is bundled and what is free, and the aim that two songs of a subgenre differ in at least two of melody, harmony,
   form and groove. Adds to the design; no disagreement.

-----------------------------------------------------

2. **Floors on every list, counted as effective numbers** (suggested `WIZ-62.1`): the table of 2.4, checked by a
   program, with a lowered floor only where the style is narrow and the reason written beside it. New; the design
   says "shares and a long tail" (WIZ-16.1) and sets no floor.

-----------------------------------------------------

3. **The kind of song fixes a small bundle and no more** (suggested `WIZ-62.2`): who leads, the main idea's kind, the
   form family, the line-up, the part of the harmonic family and the allowed tempo bands and grooves. A refinement of
   WIZ-56.6, which says a kind is "drawn whole" without saying where whole stops; read literally, it would make each
   kind one fixed song. Every subgenre has at least four kinds.

-----------------------------------------------------

4. **Not like the last one** (suggested `WIZ-62.3`): a draw left to the subgenre avoids the kind, groove, main idea's
   families and verse loop that the set's other wizard-made songs of that subgenre already have. A hidden behavior
   until agreed (`U1`), so it needs the user's yes; I recommend it, as the cheapest cure for the user's concern.

-----------------------------------------------------

5. **Rhythm is made, not picked from rows** (suggested `WIZ-28.23`): lines and the main idea take their rhythm from a
   syllable plan, a rhythm family, a start and the early-note pass; a subgenre's data holds idiom and plans, never a
   list of rows. In line with WIZ-28.2; against carrying the templates' `rhythms` lists over as vocabulary under
   WIZ-1.18.

-----------------------------------------------------

6. **The opening and the sound are a first-noticed draw** (suggested `WIZ-62.4`): at least four intro shapes and three
   sound palettes a subgenre, drawn with the kind and the mood. The design gives each subgenre "its own" intro shapes
   (WIZ-58.6) and one sound for each part (WIZ-2.6, the Band tab); I think one palette a subgenre is too few.

-----------------------------------------------------

7. **A key plan as a draw** (suggested `WIZ-16.13`): none, a lift for the last chorus, a verse in the relative minor,
   a flatward bridge, by the subgenre's shares. This pulls two items out of the "stay ideas" of WIZ-1.27 (WIZ-46, and
   WIZ-55's key changes) in their smallest form. A mild disagreement with leaving them out: without any key plan,
   sixties pop loses a trademark.

-----------------------------------------------------

8. **Eight moods, each a lean inside the kind's window across mode, tempo, rate of change, register, density,
   articulation, rhythm, arc and ending** (suggested `WIZ-64`, or items under WIZ-16 and WIZ-59): section 5. This
   **disagrees** with WIZ-59.2 (four moods) and WIZ-16.2 (a mood picks the mode and the part of the family): as
   designed, mood has two audible outcomes. The eight words are descriptions for the user to name.

-----------------------------------------------------

9. **What a mood moved is shown where it lives** (suggested `WIZ-59.20`): Tempo, Arc and Ends with marked as coming
   from the mood, as Scale already is. Follows from proposal 8 and `U1`.

-----------------------------------------------------

10. **A dossier for each subgenre under fourteen fixed headings, in the genre's note** (suggested `WIZ-63`): section
    1, with the five-part rule for when research is enough. Extends WIZ-1.14's review of each preset; no
    disagreement.

-----------------------------------------------------

11. **Two tiers of subgenre, full and leaning** (suggested `WIZ-63.1`): a leaning subgenre meets its floors from its
    genre's and family's pools with shares of its own. New; a way to hold the cost.

-----------------------------------------------------

12. **Measure what real subgenres vary by, and use it as the target** (suggested `WIZ-63.2`): effective numbers of
    loops and whole shapes by tag from the chord dataset, of kick bars from the drummers' recordings, and melody
    distances within one tune type from the public-domain collections, each recorded with its source and trust. New.

-----------------------------------------------------

13. **Population tests of sameness** (suggested `WIZ-60.14`): the four distances and the twelve checks of section 4,
    over thirty songs a subgenre, reporting and never tuning. Adds to WIZ-60; WIZ-60.11's "sameness" is a different
    thing (one set of choices, one song) and I would rename that item's heading to avoid the clash.

-----------------------------------------------------

14. **"Only the fills differ" as a test of its own** (suggested `WIZ-60.15`): check 8, the user's words made
    measurable: bars shared note for note between two songs of one subgenre, fills and loudness set aside.

-----------------------------------------------------

15. **Still the subgenre** (suggested `WIZ-60.16`): the same thirty songs held inside the subgenre's style bands, so
    that variety cannot be bought by leaving the style. Extends WIZ-60.3's report of chord shares to every band.

-----------------------------------------------------

16. **A stronger test of two takes of a hook** (suggested, replacing the last clause of `WIZ-60.5`): "differing in
    onset row or contour" passes two takes one note apart. I would ask that two takes offered together differ by the
    melody distance of 4.1, at least 0.25, and that "something else" draws another shape family or rhythm family. A
    disagreement in degree.

-----------------------------------------------------

17. **Listening sets for variety** (suggested `WIZ-60.17`): the reel, the openings reel, twins and strangers, hooks
    bare, rhythm section alone and chords alone, the mood ladder with its blind naming, and "which subgenre", added
    to WIZ-60.12's set at each genre's step.

-----------------------------------------------------

18. **The style templates are rebuilt, not extended** (suggested `WIZ-65`, or a rewording of `WIZ-1.18`): section 6.
    WIZ-1.18 keeps the templates "as a first vocabulary for each subgenre's states". I **disagree** with the weight
    of that: they hold one state of one kind, and should enter as single entries of new lists, in the order of 6.5.

-----------------------------------------------------

19. **Subgenres split and merged before their data is written** (suggested `WIZ-65.1`): split punk, new wave, funk,
    house, dubstep and drum and bass, or give each its kinds; merge the three shuffles, the two rock ballads, and
    minimal techno into techno; settle sixties soul against soul pop; move synth-pop, hi-nrg, italo and chiptune onto
    the song model. Mostly ARRANGING_ADVICE, Q23, which the design does not yet take up. Which of these are kinds and
    which are subgenres is the user's, since both are names a person sees.

-----------------------------------------------------

20. **The blues varies where the blues varies** (suggested `WIZ-62.5`): its floors move from form to feel,
    turnaround, ending, stops, the answering partner and the lead's manner, and it gains the eight- and sixteen-bar
    forms and the one-chord kind as kinds of song. New.

-----------------------------------------------------

21. **In the electronic subgenres the tests are turned round inside a block** (suggested `WIZ-2.8`): exact repetition
    is required within a block and variety is measured between tracks, on the stab's and the bass's rows, the layer
    schedule and the controller's shape, with the kick left out. In line with WIZ-2.2.

-----------------------------------------------------

22. **Two mislabels in the retired data are not carried over** (no ID; a note for whoever reads the templates): the
    rock progression named for I V vi IV and written I IV vi V, and punk's harmonic family against its own usual
    progression.
