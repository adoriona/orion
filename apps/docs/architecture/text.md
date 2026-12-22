# Text

The core lays out text itself, so a UI looks the same in the native runtime and in the WASM
preview. Each text node goes through five steps:

1. **Whitespace**: runs of spaces and line breaks collapse to one space.
2. **Bidi**: the Unicode bidirectional algorithm resolves the embedding levels. The paragraph
   direction comes from the CSS `direction` property.
3. **Itemize and fallback**: the text is split into runs by direction and font. Each character
   takes the first font in the bundle's list that covers it; spaces, combining marks and joiners
   stay with the font of the run they are in, so a mark never lands in a different font than its
   base letter.
4. **Shaping**: HarfRust shapes each run (Arabic joining forms, Thai marks, kerning, ligatures).
   Shape plans are cached per font, direction and script.
5. **Line breaking**: ICU4X finds the break opportunities, including dictionary-free Thai, Lao,
   Khmer and Burmese through its LSTM model, and lines fill greedily up to the box width. Each
   line is then placed in visual order.

Finished layouts are cached by text, size, line height, width and direction, so measuring the
same text twice during layout costs a lookup. A text that fits on one line is shaped once, whatever
widths the layout asks about, and a new text that measures the same as the old one leaves the rest
of the layout alone. Glyphs are rasterized once per font, glyph and size
into the atlas.

`text-align` accepts `start` and `end`, which follow `direction`, as well as `left`, `center` and
`right`. Flex rows mirror in a right-to-left container, as in a browser.

## Fonts

`orion({ fonts: [...] })` lists the bundle's fonts. The first is the default and the rest are the
fallback chain, in order. `apps/menu` bundles a Latin, an Arabic and a Thai font and switches
between the three languages at run time.

## Not yet

Font families, weights and styles (`font-family`, `font-weight`), vertical text, hyphenation,
emoji in color, and `text-overflow`.
