# Text

The core lays out text itself, so a UI looks the same in the native runtime and in the WASM
preview. Each text node goes through five steps:

1. **Whitespace**: runs of spaces and line breaks collapse to one space, unless `white-space`
   keeps them.
2. **Bidi**: the Unicode bidirectional algorithm resolves the embedding levels. The paragraph
   direction comes from the CSS `direction` property.
3. **Itemize and fallback**: the text is split into runs by direction and font. Each character
   takes the first font of its style's chain that covers it (see [Fonts](#fonts)); spaces, combining marks and joiners
   stay with the font of the run they are in, so a mark never lands in a different font than its
   base letter.
4. **Shaping**: HarfRust shapes each run (Arabic joining forms, Thai marks, kerning, ligatures).
   Shape plans are cached per font, direction and script.
5. **Line breaking**: ICU4X finds the break opportunities, including dictionary-free Thai, Lao,
   Khmer and Burmese through its LSTM model, and lines fill greedily up to the box width. Each
   line is then placed in visual order.

Finished layouts are cached by text, font, size, line height, width and direction, so measuring the
same text twice during layout costs a lookup. A text that fits on one line is shaped once, whatever
widths the layout asks about, and a new text that measures the same as the old one leaves the rest
of the layout alone. Glyphs are rasterized once per font, glyph and size
into the atlas.

`text-align` accepts `start` and `end`, which follow `direction`, as well as `left`, `center` and
`right`. Flex rows mirror in a right-to-left container, as in a browser.

## Fonts

A UI draws only with the fonts its bundle carries, never with those of the computer. The Vite
plugin lists them, and takes the family and the weight of each from the file itself:

```ts
orion({
  fonts: [
    "fonts/NotoSans-Regular.ttf", // "Noto Sans", 400
    "fonts/NotoSans-Bold.ttf", // "Noto Sans", 700
    { file: "fonts/Signs.otf", family: "Titles", weight: 900 }, // named here instead
    "fonts/NotoSansArabic-Regular.ttf",
  ],
});
```

CSS then asks for them with `font-family` and `font-weight`, and both are inherited:

```css
.title {
  font-family: Titles, "Noto Sans";
  font-weight: 900;
}
```

For each character the core tries the families the style names, in order, and then the other
families of the bundle in the order they are listed, so the first one is the default. From each
family it takes the file with the closest weight, chosen as in CSS. A bold Arabic text in the
bundle above is drawn with the regular Arabic font: a missing weight is never faked by thickening
the letters, in the preview either.

The build checks both properties. A family the bundle does not have, or a weight without a file in
the family of the rule (in any family when the rule names none), is an error:

```
src/style.css:12:3: font-weight: 600 has no font file; "Noto Sans" has 400, 700
```

`normal` is 400 and `bold` is 700. `bolder`, `lighter` and the generic names (`sans-serif`,
`monospace`) are not supported, since there is no system font to go to. Fonts are TrueType or
OpenType files (`.ttf`, `.otf`), one weight each; a variable font is used at its default weight.
A host that builds its own `Ui` gives the names with `Ui::add_font_face(bytes, family, weight)`.

`apps/menu` bundles a Latin, an Arabic and a Thai font and switches between the three languages at
run time.

## Not yet

Italics (`font-style`), vertical text, hyphenation, emoji in color, and `text-overflow`.
