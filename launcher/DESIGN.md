# The launcher's design

A printed postcard of a run-down coast at dusk. The way of setting it comes from the owner's own
[echo](https://useecho.dev): one flooded field, very big serif capitals, spaced capitals of a machine for what is
pressed, one left edge that everything stands on, hairlines in the place of boxes, art made of printed dots. The colors
and the mood are those that the public pages of GTA VI made people think of: a violet sky that goes over rose and coral
to a peach sun, silhouettes of palms, towers and power lines, night blue below.

It is a launcher first: somebody opens it to play. The picture and the big words say in one look whether everything is
ready; under them are plain rows that can be read and pressed.

## What it must not be

Nobody may take it for Rockstar's own launcher. No art, logo, screenshot, sound or typeface of theirs or of the game is
in it, nothing is traced from them, and every page says at its foot that it is an unofficial project by fans. Everything
in the picture is drawn by `src/scene.rs` and `src/mark.rs` from numbers.

## Where the code is

| File | What it holds |
| --- | --- |
| `src/mark.rs` | the eight inks, the dither, the mark and the icon |
| `src/scene.rs` | the picture over each page |
| `src/look.rs` | colors, type, buttons, rows, the page |
| `src/ui.rs` | what is on each page, and which picture it has |

## Colors

The eight inks of the picture, from the night to the sun. A tone between two of them is printed as a mix of dots (an
ordered dither, 8 by 8).

| Ink | Value | Also used for |
| --- | --- | --- |
| night | `#120c24` | the page |
| deep | `#241a5e` | the bar, a chosen choice, a held button |
| violet | `#4b2a8f` | selected text |
| orchid | `#8e3a9d` | |
| rose | `#d9508f` | |
| coral | `#ff8a6b` | |
| peach | `#ffc98a` | |
| sun | `#ffefc2` | |

What is written and pressed, with its contrast to what it stands on (WCAG 2; 4.5 is asked of text, 3 of big text and of
edges):

| Name | Value | Job | on night | on deep |
| --- | --- | --- | --- | --- |
| cream | `#fff4d6` | titles, names, text on the picture | 17.4 | 13.8 |
| lilac | `#cbbef0` | text, values | 11.0 | 8.8 |
| muted | `#a89bd1` | notes, what is not chosen | 7.5 | 6.0 |
| pink | `#ffb2c6` | the one thing to press, the line under where you are | 11.3 | 9.0 |
| plum | `#3b103f` | text on pink (9.3; 6.9 while held) | | |
| teal | `#7fe3d4` | good, done, the lamps | 12.5 | 10.0 |
| gold | `#ffd08a` | may not be enough, something new | 13.3 | 10.6 |
| fault | `#ff8070` | what went wrong | 7.8 | 6.2 |
| edge | `#7c6cb4` | the edge of what can be pressed | 4.2 | 3.4 |
| well | `#1e153a` | text fields, tooltips | | |
| hairline | `#382963` | between rows, an ornament only | 1.5 | |

Cream on the darkest part of the picture is at least 4.5 to 1 up to 55 % of the width, where the line under a title
ends, and 3 to 1 up to 70 %, where a title ends. The sun never stands left of that. A test in `scene.rs` holds it for
several sizes and hours.

No meaning is carried by color alone: good, doubt and fault have shapes of their own (check, exclamation mark, cross)
and words for a screen reader; the chosen one of several has an edge.

## Type

| Face | Where |
| --- | --- |
| Instrument Serif | titles on the picture, 88 to 44, and of sections, 26. Capitals, set a little tight, leading 1.05 |
| Geist Mono | what is pressed, and the bar: 12.5, capitals, spaced by 1.2. Measured values: 14, as written |
| Inter | everything that is read: 15, leading 22 to 24, at most 620 wide |

All three are under the SIL Open Font License; the licenses are beside them in `assets/fonts`. Texts are stored in
natural case and set in capitals when drawn, and a screen reader gets them in natural case.

## Layout

One left edge for the bar, the picture's words and the page. 40 free at each side, 24 in a narrow window, at most 1040
between. Section titles have a column of 220 of their own where there is room and stand over their rows where there is
not. Rows are ruled, not boxed, and take two lines where one is too short. There is one filled button on a page at most:
the next thing to do. A title's lines are about as long as each other.

The smallest window is 480 by 420, which is also what a window of 960 is to a player who has zoomed in to 200 %. The bar
wraps. Nothing scrolls sideways.

## Without a mouse or without eyes

Tab reaches everything that can be pressed, and the page scrolls to it. The ring around it is 2 wide, cream. Page Up and
Page Down scroll. A screen reader gets titles as headings, choices as radio buttons with the name of their row, signs as
words, and what a button is for where several on a page have the same name ("Restore: 2026-12-02 21:44"). What has just
happened is said at once. Nothing is lost by pressing the wrong thing: what is deleted or restored has an undo, and
ending the game asks first.

## The picture says something

While the launcher gets ready, the sun goes down step by step, and one of six lamps on the pier is lit for each step
that is done. When everything is ready the sun touches the water and all lamps are on. While the game runs, the sun is
gone. Words and numbers say the same, so nothing is lost for who does not see the picture.

## Motion

Deskline's rules stay the base: motion is short, can be interrupted, and everything is complete without it.

| What | How |
| --- | --- |
| a press | the button gets 3 % smaller in 120 ms, at once on the way down |
| the pointer over something | 100 ms |
| a new title on the home screen or of a step | its words come up one after the other, 50 ms apart, 300 ms each |
| the sun going to its next place | a spring without bounce, about half a second, from where it is now |
| changing the page | nothing: it is done often |
| what the keyboard does | nothing |

With Windows' "show animations" off, none of it moves. A window that is not in front asks for no frames of its own, so
it costs nothing behind the game; a running job asks for ten a second at most.
