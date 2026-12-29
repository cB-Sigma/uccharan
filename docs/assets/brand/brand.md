# uccharan brand assets

The look of a matchbox label: flat fields of vermilion and marigold, rays, and words that hang from
one line. In Devanagari the letters hang from their headline; here the sounds hang from it too. The
README, the live demo, the Hugging Face demo and the video share it.

## The mark

A letter turning into sound: the Devanagari letter उ (the first letter of उच्चारण,
"pronunciation") followed by three level-meter bars.

The mark is drawn on a 32-unit grid as flat shapes with no outlines, an ivory letter and marigold
bars, and always sits in a vermilion rounded square (corner radius 7 of 32). The letter is the
outline of उ from Hind SemiBold.

There are two drawings:

- `logo-mark.svg`, for 20 px and up: the letter and three bars (short, tall, short).
- `logo-mark-small.svg`, for 16 to 20 px (favicons): a larger letter and two wider bars. At these
  sizes three bars with round ends turn to mush.

How it was chosen: six ideas were drawn and looked at on dark and light at 16, 32, 64 and 256 px
(`tools/brand` builds the sheet):

1. उ + bars — chosen. Reads as "a Devanagari letter, then sound" at every size.
2. अ + bars — the first letter of the alphabet says "Hindi" but not "uccharan", and its wider
   shape left no room for the bars below 32 px.
3. Phoneme slashes around the bars, `/ııı/` — the cleanest at 16 px and a good idea (sound written
   between transcription slashes), but it has no letter in it and loses the Indian-language cue.
4. Latin "u" + bars — generic; it could be any audio product.
5. `/उ/` — letter between slashes; three thin shapes of similar weight, cluttered below 64 px.
6. `/उ` + bars — everything at once; unreadable at small sizes.

## The wordmark

"उच्चारण" and "uccharan" side by side on one baseline, in one colour.

- Devanagari, and every heading: Rozha One (Indian Type Foundry).
- Latin, and running text: Hind (Indian Type Foundry), SemiBold for the name.
- Phonemes: Gentium (SIL). Code: JetBrains Mono.

The typefaces are licensed under the SIL Open Font License 1.1, which permits this use. The text
was shaped with HarfBuzz and converted to outlines, so the SVGs carry no font and render the same
everywhere. Shaping matters here: उच्चारण contains the conjunct च्च (च + virama + च), which must be
drawn as a half च joined to a full च under one continuous headline, followed by the vowel sign ा.
The outlines were checked for exactly that.

## Files

| File | Use |
| --- | --- |
| `logo-mark.svg` | The mark in its vermilion tile, for 20 px and up. Works on any background. |
| `logo-mark-small.svg` | The simplified mark for 16 to 20 px. |
| `logo-mark-mono.svg` | Shapes only, `currentColor`. For single-colour contexts. |
| `logo-wordmark-dark.svg` | Mark, "उच्चारण" and "uccharan" in ivory, for **dark** backgrounds. Transparent. |
| `logo-wordmark-light.svg` | The same in ink, for **light** backgrounds. Transparent. |
| `banner.png` | README hero, 2400 × 720 px, rounded corners on a transparent background. |
| `social-preview.png` | 1280 × 640. The repository's social preview and the demo's Open Graph image. |
| `button-live-demo.png` | "Try the live demo" button for the README. |
| `favicon/favicon.svg` | Preferred favicon: the small drawing. |
| `favicon/favicon.ico` | 16, 32 and 48 px in one file. |
| `favicon/favicon-16.png`, `-32.png`, `-48.png` | Raster favicons. |
| `favicon/apple-touch-icon.png` | 180 px, full-bleed. |
| `favicon/icon-192.png`, `icon-512.png` | Full-bleed app icons. |

## Colour

One palette, the same on light and dark systems.

| Role | Colour |
| --- | --- |
| Vermilion (main field, tile) | `#c4321a`, with rays of `#b92d17` |
| Marigold (borders, phonemes, buttons) | `#f9ae1b` |
| Ivory (the line, text on vermilion, input card) | `#fff0d2` |
| Ink (second field, text on marigold and ivory) | `#1a1233` |

## Rebuilding

```sh
pip install fonttools uharfbuzz pillow
python tools/brand/build.py --fonts DIR     # DIR holds the Rozha One, Hind and Gentium .ttf files
node tools/brand/render.mjs                 # needs the playwright package and its Chromium
python tools/brand/build.py --fonts DIR --ico
```
