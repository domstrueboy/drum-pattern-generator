# Spec

What the app does, organised from the original description
([spec-original-ru.md](spec-original-ru.md)). The Figma Make prototype
is one reading of it; where the two differ, this file wins. Unclear
points go to *Open questions* at the end, not into a guess in code.

## The idea

An app for drummers and anyone learning the kit, to invent and practise
rhythm patterns. Very simple to use, close to a metronome app: the
groove on one screen, each part a tap away, Start always in reach. Two
layouts, portrait and landscape. Every label starts with a capital
letter. The app's icon: two beamed 8ths in the notation's colours - a
hi-hat ✕ on each, a kick and a snare head - on Navy (the user,
2026-12-21; sources in `app/src-tauri/icons/source/`).

## Layout

Four screens - **Pattern**, **Sound**, **Grooves**, **Settings** - over
a **dashboard** they all share, and a tab bar at the bottom to switch
them (the user, 2026-12-19, picked from the mockups of step 15).

The look is flat (the user, 2026-12-21): small round corners, square
ones or round through (Settings), no borders or shadows. Whatever is active is filled - a
chosen option, a switch that's on, the tab showing, the part whose sheet
is open - and settings that belong together share a panel tinted in the
part's colour. Colour is soft, never glaring (the user, 2026-12-21):
Start and Stop, a switch that's on, a part button whose sheet is open,
a chosen option and the tab showing are their colour a step into the
background on a dark theme, and a tint with deep ink on a light one -
a chosen option's tint strong enough to stand out from the options beside
it; the notation's ink is a step softer than the text. On a light theme the part colours and the amber are deep
enough to read as text on a button (the user, 2026-12-21).

| Area | What's there |
|---|---|
| Dashboard | **-5** / **-** / the BPM / **+** / **+5**, then **Tap tempo**; under them **Start**, and the **Drums** and **Metronome** switches (*Start/Stop*). |
| Tabs | Pattern, Sound, Grooves, Settings: an icon and a name each. |
| Pattern | The Bars row, the notation, the kit drawing (in one line only, see *Kit photo*), the part bar. |

**The Bars row:** the padlock (on a phone), the length **1** / **2** /
**3** / **4**, **Bar skip**, and the view - one row, no sheet for the
length or the view (the user, 2026-12-21). Bar skip off opens its
variants; on, it says the variant in amber, `2-1`, and a press turns it
off (*Bar skip*). The view, at the row's right edge, each press the
other: **stacked**, a bar a row,
or **in one line**, a bar on screen and the rest a swipe away. While
playing, the bar playing is kept in view: in one line it slides in;
stacked, a bar out of sight comes to the top (the user, 2026-12-21). In one
line the notation's top line says which bar is on screen, `Bar 2 of
4`, with a square a bar: light the bar on screen, amber the bar
playing.

**The part bar:** **✎** (*Notes by hand*), then **Hi-hat**, **Snare**,
**Kick**, **Crash** and the **Metronome** (its icon), last at the right
(the user, 2026-12-21), all as wide as each other. Each part's button
has its name in the middle and its level small under it, `70%` - a
hint that it's set there. A tap opens the part's sheet, and the button
fills softly in the part's colour while it's open. A slide up or down sets the
part's level - about 150 px for all of it - and a fill rising in the
button shows it too; the Crash has one as well (the user, 2026-12-21).
A part with notes set by hand is marked, `Hi-hat *`; a part not heard -
muted, the drums or the metronome off - dims, its level still readable.

**Sheets:** a part's menu rises from the bottom over Pattern, as tall as
it needs and no taller than the screen, the tab bar stepping aside. On
top the part bar again - another part a tap away, ✕ in ✎'s place - then, for a
drum, its sound: **S** (solo) and **M** (mute) first, then **⤓** naming
the file playing (the snare two, **Normal** and **Ghost**), **✕** beside
a file to go back to the kit's fill; the Crash has no S or M. Each fits
a phone unscrolled (the user, 2026-12-21): where a row has room, its
caption sits beside it. A choice plays at once and leaves the sheet
open. ✕, a tap above the sheet, Back, or a swipe down anywhere on it
closes it - a slider and a part button's level keep their own drags,
and a sheet scrolled down scrolls first; a short swipe settles back.

**Back** (Android) closes the sheet, then Edit, then goes to Pattern;
on Pattern it leaves the app.

**Orientation:** a padlock in the top-left corner, as Android's own
rotation lock (the author, 2026-11-30). Locked, the screen stays which
way up it is; pressed, it turns with the phone - all four ways,
upside down too; pressed again, it stays where it is now. First
launch: locked, portrait. A launch keeps the last one's lock.

**Landscape:** Pattern on the left, the notation drawn to fit its
height; on the right the sheet open, the screen chosen or the kit
drawing, then the dashboard and the tabs. A sheet beside Pattern has the
part's name and ✕ on top, not a second part bar.

## Notation

- Four instruments, placed by height as on a staff, with no staff lines
  drawn:

  | Instrument | Position | Notehead |
  |---|---|---|
  | Crash | top | filled diamond |
  | Hi-hat | top | x |
  | Snare | middle | normal; ghost note in parentheses |
  | Kick | bottom | normal |

- One voice, every stem up, as the prototype draws. Note values are
  written by the usual rules of notation (beams, triplets, dots) - like
  Guitar Pro without the lines. No grid in the background.
- Spaced in time: the bar is split into even columns, a step of the
  groove's finest note each (8ths, or 16ths once it has one), and each
  note sits in the middle of its column. The hi-hat's, snare's and kick's
  lines are a column's width apart, so Edit's squares fit over them and
  turning **Edit** on moves nothing (the user, 2026-12-17).
- Above the notes, a row of **note values** (4, 8, 16, triplets): one
  over a beat's first note and wherever the value changes within the
  beat - over every note, 24 labels a bar would overlap on a phone.
  Above that, the **8th count**: `1 и 2 и 3 и 4 и` - on triplets the
  `и` over the third of each three.
- Over it all, while a groove swings - never on triplets - the **swing
  mark**: `Свинг 8: 67%`, `· 16: 75%` added when the 16ths swing too.
  The notes stay written straight, as swing is written on paper.
- Below the notes, the **konnakol**, only under notes - nothing where
  there's no note. Syllables follow the usual konnakol groupings
  (та-ка for twos and fours, та-ки-та for threes), written by their
  first letter:

  | Note on | Syllable |
  |---|---|
  | a 16th on an 8th (`1`, `и`) | `т` |
  | a 16th between 8ths | `к` |
  | a triplet, any value | `т к т` along each group of three |

  Dotted values land on the 16th grid and take its syllable. A note
  starting a beat is `т` either way. The groups of three are the
  triplet brackets as drawn: a note left out keeps its place in the
  three, and a beat drawn as its own 8th triplets reads as such, even
  under a quarter-triplet pulse.
- Count, konnakol and notes are large, bold and bright: readable from a
  distance.
- A playhead moves in time while playing.

## Timing grid

12 ticks a quarter note - 48 a bar in 4/4 - the smallest grid that
holds every value the spec asks for. 4/4 first; other time signatures
(3/4, 6/8 and so on) are wanted later, so nothing assumes 4/4 for good.

| Value | Ticks |
|---|---|
| quarter (4) | 12 |
| dotted 8th (8.) | 9 |
| 8th (8) | 6 |
| quarter triplet (4т) | 8 |
| 8th triplet (8т) | 4 |
| 16th (16) | 3 |
| 16th triplet (16т) | 2 |
| dotted quarter (4.) | 18 |

## Metronome

- Turned on and off by the **Metronome** switch on the dashboard: off
  grey, on amber, its label still readable. Its level is the Metronome
  part button's, as a drum's is, against the phone's volume (the user,
  2026-12-19).
- It clicks only while playing, together with the pattern - never
  without Start.
- First launch: 120 BPM, metronome on (the user, 2026-12-02),
  subdivision 4. Later launches
  start where the last one left off - the whole screen, the groove
  included, as it was; only playing stops.
- BPM changes by 1 with - and +, by 5 with -5 and +5. Holding any of
  them keeps changing it, as stock metronomes do (the author,
  2026-11-30); a finger that moves is scrolling, and changes nothing.
- Its sheet, from the Metronome part button: **Pulse** - **4 / 8 / 8т /
  16** = one, two, three or four clicks a beat - and **Sound**, six
  buttons: click; Ableton-style click; cowbell; high clave, as on a
  CR-78-style drum machine; bongo; electronic - a bright beep, like the
  user's Nux DP-2000's, that cuts through an acoustic groove. The bar's
  first beat sounds higher.
- **Tap tempo** sets the BPM from taps, and blinks in time while
  playing: beats brighter, the chosen subdivisions dimmer - whether the
  metronome clicks or not, so it's a metronome to watch.

## Start/Stop

One button, larger than the others, on the dashboard: Start becomes
Stop while playing.

Beside it two switches, both on at first (the user, 2026-12-02):
**Drums** and **Metronome**, each an icon - a drum, the metronome -
square or round as *Corners* says (*Settings screen*), and both filled
in amber while on (the user, 2026-12-21). Drums off silences every drum - the kit
stays dark - while the metronome and the time go on, so the metronome
can play alone. The app has no volume of its own: the drums are as loud
as the phone's volume, each drum's level against it (the user,
2026-12-19). Like the mixer, a launch keeps both, a saved groove
neither.

## Bar skip

On: the pattern plays N bars, then is silent for M bars, while the
metronome and the time keep going; it loops every N + M bars. The silent
bars silence every drum, the crash included. **Bar skip** in the Bars
row, while it's off, opens its sheet: **Off**, or one of eight variants,
each drawn as its bars, ■ played and □ silent (the user, 2026-12-19).
The button then says the variant, in amber, `2-1`; a press turns Bar
skip off (the user, 2026-12-21).

| Play, then silent | Silent longer | Even |
|---|---|---|
| 1-1, 2-1, 3-1 | 1-2, 1-3 | 2-2, 4-4, 8-8 |

`2-1` = 2 bars play, 1 is silent.

## Crash

The **Crash** part button, or the crash in the kit drawing, opens its
sheet. It chooses where the crash plays, counted in bars of playback,
not of the pattern: **Plays** **Never** or **Once at the start** (the
default), or **Every** **4 bars** (a квадрат), **8 bars** or **16
bars**. More options may come later.

## Random

Hi-hat, extra accents, ghost notes and kicks each have **Random**, within
the chosen settings, all working alike (the author, 2026-11-30): each
press plays a fresh variant, without end; **◀** and **▶** beside it
step back and forward through those heard - the last 32 - and the
button shows which, as **Random 3/7**. Keeping one for good is saving
the groove. Choosing the part's other rule (a pulse, Generate) turns
Random off; **◀** brings it back.

- **Hi-hat:** a variant puts hi-hats at random places on the chosen
  pulse's grid: the beats (1, 2, 3, 4 in 4/4) always keep their
  hi-hat, where the pulse lands on them; each other hit stays with the
  chance the **Density** setting gives - by default a coin toss, about
  half. No bar is left empty.
- **Extra accents:** the chosen count in every bar, each bar placed
  its own way, by the same rules as Generate.
- **Ghost notes:** a count for the whole pattern, 1 to 16, 4 to start
  with, set apart from Generate's count a bar. It is spread over the
  bars as evenly as it goes - 6 over 4 bars is 2, 2, 1, 1, the bars
  with one more chosen at random - each placed by the rules of the
  level Generate reached.
- **Kicks** (the author, 2026-11-30: "anywhere"; the 1 kept, the user,
  2026-12-03): in place of base and extra kicks, each bar's 1 and a
  count for the whole pattern, 1 to 16, 4 to start with, spread over
  the bars as the ghost notes are, on any 16th or 8th without a snare
  hit - no levels.

## Hi-hat sheet

- **Pulse:** one row - **4**, **8**, **16**, then **t** (triplet) and
  **.** (dotted), which switch each other off; 16 takes no dot, so it's
  greyed there (the user, 2026-12-19). That makes 4, 8, 16, 4т, 8т, 16т,
  4. and 8.; the notation changes with the choice. A
  pulse that doesn't divide the bar (4. and 8. in 4/4) runs on across
  the barline, landing somewhere new in each bar of the pattern, and
  starts over with each loop of it (the author, 2026-11-30): 1 bar
  repeats every bar; 2 bars drift for 2 bars, then start again. The
  last gap before the loop is shorter: in 1 bar of 8., a 16th.
  A triplet pulse (4т, 8т, 16т) takes the whole groove onto the
  triplet grid, snare and kicks too: what sits on 8ths - 8 a bar -
  sits on 8th triplets, 12 a bar, all three places played (the author,
  by 2026-12-11); the rest as the agent read it, settled with 0.5.0
  (the user, 2026-12-17):

  | Part | On triplets |
  |---|---|
  | Snare accents, base kicks | 8th triplets, the middle one too |
  | Extra kicks, ghost notes, kick Random | the 16th triplets between - 24 a bar |
  | Extra kicks' level 1 | the last 16th triplet before a beat |
  | Double time's snare, the hi-hat's `и` accent, the count's `и` | the third of three |
  | Basic's 2 and 4, the kick on the 1 | on the beat, as ever |

  4т, 8т and 16т all take this one grid. Triplets never swing.
- **Swing** (the author, 2026-12-11), in the pulse's rows, between a
  straight value and its triplet: the second note of each pair played
  later, by a slider - from 50% of the pair (straight) to 75%, the
  number beside it. Two of them, apart; under each, **Сброс** puts it
  back to straight (dim while it is), **Свинг** on the triplet (67%)
  and **Шаффл** at the end (75%). A slider with nothing to move - no
  note of the groove, no click of the metronome on its places - says
  «Нечего свинговать» under it and still works, so the swing can be set
  first - the user,
  2026-12-17:
  - *8ths:* the beats stay; the 8th between them moves from halfway
    (straight) towards the last 16th of the beat - the triplet's place,
    two thirds through, a little past the slider's middle. The 16ths
    between move with it, in proportion.
  - *16ths:* the 8ths stay; the 16th between them moves the same way
    within its 8th - ghost notes and the like.
  - The whole groove swings - hi-hat, snare, kicks, ghost notes; what
    sits on the beats (the main hits on 2 and 4, the 1) never moves.
  - The metronome's 8 and 16 clicks swing with the groove; its triplet
    clicks, like every triplet, stay even.
  - On a triplet pulse nothing swings: the sliders keep their places
    for the straight pulses and say «Нечего свинговать».
  - The swing is saved with the groove and comes back at the next
    launch.
- **Accents:** off, on the beats (`1 2 3 4`, the default), or on the
  `и` between them, as in disco or funk - on the hits the pulse lands
  there - on triplets the `и` is the third of three; a pulse that never
  lands on the `и` (quarters) gets none.
  With Random, the same rule applies to the hits that stay.
- **Random** (see above).
- **Density:** how many of Random's off-beat hits stay, sparser to
  denser; 50% by default. Random and Density share a panel: Density
  acts only on Random (the author, 2026-11-30).

## Snare sheet

- **Time feel** (Russian **Время**, the author, 2026-11-30) - the
  snare's main hits:

  | Feel | Snare on |
  |---|---|
  | basic | beats 2 and 4 |
  | half time | beat 3 only |
  | double time | every "и" - four a bar: 2 and 4 counted at double speed |

  Half and double time move only the snare; kicks and hi-hats stay
  where they are in basic (the author, by 2026-12-07). Base kicks keep
  avoiding basic's 2 and 4, even when the snare has moved off them;
  where the moved snare lands on a kick, the snare wins and that kick
  is left out. Accents and ghost notes stay too, placed as in basic: a
  moved hit on an accent leaves the accent (the louder of the two), on
  a ghost note it replaces it.

- **Extra accents** (Russian **Доп. акценты**) a bar, 0 to 4 - a
  groove starts with none: accented snare hits on the 8ths (`и 2 и 3 и
  4 и`), added on top of the feel's main hits - never on basic's 2 and 4
  or a kick, and never on the 1, which is the kick's. **Generate**
  places them afresh, one bar's way repeated in every bar (on 8ths free
  in all of them); **Random** (see above), in a panel under the count,
  **Random, each bar its own**, gives each bar its own. Changing the
  count keeps the rule and the placement. Notes tapped in can take the
  count past 4.

  Every count in the Snare and Kick sheets is one row: its name (and
  **Difficulty 2/4** under it where Generate gets harder), **-** n
  **+**, then **Generate** (the user, 2026-12-19).

- **Ghost notes** (Russian **Призрачные ноты**; the author, 2026-11-30,
  not гоуст-ноты): a count a bar, and **Generate**, one bar's ghost
  notes repeated in every bar (on 16ths allowed in all of them). Each
  press gives a harder variant than the last - there's no separate
  difficulty setting, but the menu shows the level reached, as
  **Difficulty 2/4**. Choosing a count again starts again at level 1.
  Each level opens new positions, and a variant uses at least one of
  them:

  | Level | Ghost notes may go |
  |---|---|
  | 1 | on weak 16ths (`e`, `a`), not next to an accent, not on a kick |
  | 2 | on weak 16ths, next to accents too |
  | 3 | on any free 16th, 8ths too - still not on a kick |
  | 4 | on any free 16th, on a kick too |

  After the top level, Generate keeps giving new variants at the top.
- **Random** (see above), in a panel of its own, **Random, over the
  whole pattern**: its count, then the buttons. It plays at the level
  shown.

## Kick sheet

- **Base kicks (8ths):** a count the user sets, and **Generate**. On 8ths
  only, inside the bar, on the 8ths the snare doesn't take. The first
  is always on the 1, unless tapped away (*Notes by hand*); Generate
  moves the others.
- **Extra kicks (16ths):** a count a bar, and **Generate**, harder with
  each press like the ghost notes, the level shown the same way. Only on
  the 16ths between the 8ths, never on a snare hit:

  | Level | Extra kicks may go |
  |---|---|
  | 1 | on the `a` before a beat, not next to an accent |
  | 2 | on any weak 16th (`e` too), not next to an accent |
  | 3 | next to accents too |

- **Random** (see above), in a panel of its own, **Random, over the
  whole pattern**: its count, then the buttons. A base or extra kicks
  count, or either Generate, turns it off.

## Notes by hand

**✎** (Edit), first in the part bar, is one button with three states,
no menu (the user, 2026-12-21): **✎** (off), then **8** (a grid of 8ths
over the notes), then **16** (16ths), then off again. While it's on it's
filled and shows the grid it lays; off, it starts at 8 next time.
Nothing else turns it on. Every bar stays in view and nothing moves or
changes size (the user, 2026-12-17). It stays apart from the sheets: a
part's sheet opens over it, and the grid is there when it closes.

- A square on each drum's line - hi-hat, snare, kick - in every column,
  the note in its middle: see-through, thin lines between squares, a
  tint of the drum's colour where a note is. On a phone a square is
  about 46 px in a bar of 8ths and 23 px in a bar of 16ths - under the
  40 px of every button, as the notes are spaced (the user's call).
- **16** gives an 8ths groove 16ths to tap one in, the notation taking
  the finer columns while it's on. A groove with notes between the 8ths
  has 16ths anyway: ✎ gives 16 at once, and the next press offers, in a
  line over the part bar, `Notes between the 8ths: 4. Clear them?`
  **Clear** takes them away and gives 8; **✕**, or ✎ pressed again,
  leaves Edit with the notes kept (the user, 2026-12-21).
- Every bar has its squares: stacked, a bar a row; scrolled, side by
  side. Swing and Shuffle move nothing: the columns are the straight
  grid's, as the notation's are, and a note tapped there plays swung. A
  triplet pulse puts the columns on triplets.
- A tap moves a note to its next kind, as step sequencers do. Snare:
  none, normal, accent, ghost, none. Hi-hat: none, normal, accent. Kick:
  none, normal. The crash isn't the pattern's: no square.

What a tap does to the groove (the user, 2026-12-07 and 2026-12-10):

- A tapped note joins the generated pattern, and the menus follow as if
  the generator had placed it: a ghost note tapped in makes the ghost
  notes' count one more, and a note tapped away makes its count one
  less - whether a tap or the count placed it. Generate's accents and
  ghost notes repeat in every bar, so a tap there changes every bar.
- Each tap holds the whole groove as it is, so a tap never moves
  another note.
- **Generate** or **Random** makes its part afresh: the part's taps go,
  its count stays as they left it.
- Kicks and Random's accents keep a count a bar: a tap changes its own
  bar, and the menu shows the bars' counts as a range, `2–3`. **-** and
  **+** then move every bar by one; Generate takes the count most bars
  have, the higher of a tie.
- A count lowered below the taps drops the latest tap.
- The hi-hat and the snare's main hits have no count to follow: a tap
  there is a plain edit, and the drum's button and menu are marked, as
  an edited preset is (`Hi-hat *`). A new pulse, Density or hi-hat
  Random clears the hi-hat's; a new feel clears those on the main hits.
- A pulse that moves the groove between straight and triplets clears
  every tap, the counts staying as the taps left them: the places
  they were on are gone.
- A tapped kick stays under the snare that half or double time moves
  onto it.
- More bars repeat the bars tapped; fewer keep the taps in the bars
  left.

## Sound screen

Five preset kits; one choice switches the whole kit - hi-hat, snare,
kick and crash together - also while the pattern plays:

| Preset | Character |
|---|---|
| Rock | open acoustic kit, like EZdrummer's default preset |
| Hip-hop | 909-style drum machine |
| Electro | 808-style drum machine |
| Jazz | soft hits, little attack - brushes or rods |
| Metal | aggressive triggered drums, hard attack |

Kits are added, deleted and edited on purpose - the author's rule, by
2026-12-07, after his Nux DP-2000. Recording happens outside the app
for now.

The screen, top to bottom (the user, 2026-12-19): **Kit**, the presets
three a row; **My kits**, the saved kits the same way; then **This
kit**, a panel round the kit playing.

- **Copy:** **+ Copy**, wide, copies the kit playing - a preset too -
  files and all, and the copy plays, to be edited. It's named at once -
  `Rock 2`, the next number free. A new kit is always a copy: there's
  no empty one (the user, 2026-12-07).
- **A saved kit** also has its name with **Rename**, **Delete** beside
  Copy (two presses to be sure), and **Where there's no file**: the
  preset that plays for a drum without a file, in one row.
- **Kept at once:** every change to a kit is kept as it's made, as on
  the DP-2000 - no Save or Cancel (the user, 2026-12-07).
- **A sound per drum:** each drum's sheet has its **⤓** at the top,
  naming the file playing, or the fill's preset where there's none -
  the snare two, normal and ghost. It picks the file into the kit
  playing - a preset too, as its edit (the user, 2026-12-07); **✕**
  beside a file takes it out. A file that won't load says why under
  them. Sound itself lists no files: a line in This kit says where they
  are.
- **Presets are editable and restorable:** a file picked while a preset
  plays edits the preset; it stays the preset, marked `Rock *`, and
  plays its edits whenever chosen. Removing its last file makes it the
  factory preset again. **Restore factory presets**, under the presets,
  shown while any is edited, takes them all back at once, two presses to
  be sure (the user, 2026-12-07). Saved kits stay as they are.

The app ships only its own synthesized sounds; any other sound is the
user's, added by them (the author, by 2026-12-07).

Accents and ghost notes: an instrument holds 1 sample, the snare 1 or
2, a normal and a ghost, as the user assigns them - only the snare
plays ghost notes (the user, after the first kit of their own).

| Samples | Accent | Normal | Ghost |
|---|---|---|---|
| 1 | louder | as is | quieter |
| 2 | normal, louder | normal | ghost |

More layers (hard, soft) may come later.

## Saved grooves

The **Grooves** screen (the user, 2026-12-19):

- **Open now:** the saved groove last opened or saved, in a panel -
  `Changed since saved` once the groove playing differs from it, and
  then **Save over it**, which keeps its name. A launch keeps which one
  is open, and whether it changed.
- **Save as a new groove:** a name, and the groove playing is saved
  under it as a new one, open from then on.
- **My grooves**, newest first, the open one marked **Open**. A name
  opens it - while playing too, at once; **✕** deletes it, asking once
  more first. Deleting the open one leaves none open.

A saved groove keeps the pattern and how it's played: its hits exactly
as they were, every menu's choices, the notes set by hand, bars, Bar
skip, the crash, the swing and the BPM. Not the kit, mixer, metronome
or theme - those stay as they are.

## Settings screen

The last tab. (The user, 2026-11-30: it holds the theme too; there's
no Color button.)

- **Theme:** eight to pick from, shown as swatches - four dark,
  **Black**, **Navy**, **Plum**, **Green**, and four light, **White**,
  **Cream**, **Rose**, **Sky** - each a soft pairing of two close
  colours. On a light theme the screen turns to dark ink, and the kit
  drawing follows the theme too: light shells and heads, dark stands,
  the part colours, straight on the background with no frame (the user,
  2026-12-21). First launch: Black. (The user, after trying them:
  the author's two faders - a background colour from white through
  pastels to black, and a texture of natural surfaces - gave way to
  these themes; textures are out.)
- **Corners:** **Square**, **Rounded** (slightly, 6 px) or **Round**,
  on buttons, fields and panels; flat any way. Round makes the part
  buttons, ✎, Drums and Metronome circles, like drums, and every other
  button a pill; a panel only gets rounder. First launch: Rounded (the
  user, 2026-12-21).
- **Play with the screen off:** on by default - the groove keeps
  playing when the phone locks or another app opens. Off: playing
  stops there, and Start starts it again.
- **Language:** as the phone (Russian on a Russian phone, else
  English), English or Russian.

## Kit photo

A realistic photo of a real kit in a good-looking recording studio. While
playing, the hi-hat, snare, kick and crash each light up in their colour
as they're heard, as in EZdrummer or Addictive Drums: brighter for an
accent, dimmer for a ghost note, fading within a moment. A drum that
isn't heard - muted, soloed out, its level down, a silent bar - stays
dark. Until there's a photo we may
ship, a drawing of our own stands in.

The drawing shows on Pattern with the notation in one line, under it;
stacked, the notation takes its place. In landscape it's on the right
while no sheet or other screen is. A tap on a drum opens its sheet, as
its part button does; the drum whose sheet is open is picked out, the
others dim. Its tap zones follow the drawing - the snare's whole head is
the snare's - each about 50 px across on a phone (the user, 2026-12-19).
It's never drawn so small that a zone falls under 40 px: where there's
less room than that, it isn't shown, and the part buttons open the
sheets.

## Open questions

For the author. Answers replace the question with the rule.

None open. The last, triplet pulses (2) and swing (6), are rules under
*Hi-hat sheet* since 0.5.0; from then on what's built stands, and the
author's feedback comes when he has some (the user, 2026-12-17).
