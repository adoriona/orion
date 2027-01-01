# CSS subset

Orion does not parse CSS at run time. `@adoriona/orion-vite` compiles each stylesheet into a typed
style table when the UI is built (see [ADR 0004](../adr/0004-styles-compiled-at-build-time)).
The same step is the lint: anything the core cannot draw is a build error with its line and
column. Nothing is dropped silently.

## Selectors

| Supported                                          | Example                           |
| -------------------------------------------------- | --------------------------------- |
| Tag, class, id, universal                          | `button`, `.panel`, `#hud`, `*`   |
| Compound                                           | `button.primary`                  |
| Descendant and child combinators                   | `.panel .title`, `.row > .button` |
| Selector lists                                     | `.a, .b`                          |
| `:root` (the Orion root node)                      | `:root`                           |
| `:hover`, `:active`, `:first-child`, `:last-child` | `.button:hover`                   |
| `:focus`, `:focus-visible`, `:focus-within`        | `.button:focus-visible`           |
| `:disabled`                                        | `button:disabled`                 |

Not supported: sibling combinators (`+`, `~`), pseudo-elements (`::before`), `:has()`, and nested
rules. Attribute selectors, `:checked`, `:nth-child` and `:not` are planned but not implemented
yet. See [Input and focus](./input) for when `:focus-visible` applies.

## Properties

| Group                | Properties                                                                                                                                                                                                                                                                |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Display and position | `display` (`flex`, `grid`, `block`, `none`), `position` (`relative`, `absolute`; `static` acts as `relative`), `top`, `right`, `bottom`, `left`, `inset`, `z-index`                                                                                                       |
| Flexbox              | `flex-direction`, `flex-wrap`, `justify-content`, `align-content`, `align-items`, `align-self`, `flex`, `flex-grow`, `flex-shrink`, `flex-basis`, `gap`, `row-gap`, `column-gap`                                                                                          |
| Grid                 | `grid-template-columns`, `grid-template-rows`, `grid-auto-columns`, `grid-auto-rows`, `grid-auto-flow`, `grid-column`, `grid-row` and their `-start` and `-end`, `grid-area` (lines), `justify-items`, `justify-self`, `place-content`, `place-items`, `place-self`       |
| Box model            | `width`, `height`, `min-*` and `max-*`, `margin` and its sides, `padding` and its sides                                                                                                                                                                                   |
| Borders              | `border`, `border-top`, `border-right`, `border-bottom`, `border-left` and the `-width`, `-color` and `-style` (`solid`, `none`) of all or of one side, `border-radius` (one value)                                                                                       |
| Color and effects    | `color`, `background-color`, `background` (a single color), `opacity`                                                                                                                                                                                                     |
| Pictures             | `object-view-box`, `border-image` (`-source`, `-slice`, `-width`, `-repeat`), `-orion-tint`, `image-rendering` (`auto`, `pixelated`); see [Images](./images)                                                                                                              |
| Text                 | `font-size`, `font-family`, `font-weight`, `line-height`, `letter-spacing`, `text-align` (`start`, `end`, `left`, `center`, `right`), `direction` (`ltr`, `rtl`), `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`), `text-overflow` (`clip`, `ellipsis`) |
| Overflow             | `overflow`, `overflow-x`, `overflow-y` (`visible`, `hidden`, `clip`, `scroll`, `auto`); `scroll` and `auto` clip and scroll with the wheel, without scrollbars                                                                                                            |
| Motion               | `transition` and its longhands, `animation` and its longhands, `@keyframes`, `transform` (translate, scale and rotate functions), `transform-origin`; see [Animations](./animations)                                                                                      |
| Pointer              | `pointer-events` (`auto`, `none`); see [Input and focus](./input#sharing-the-pointer-with-the-game)                                                                                                                                                                       |

### Grid

Tracks take lengths, percentages, `fr`, `auto`, `min-content`, `max-content`, `minmax()`,
`fit-content()` and `repeat()`, with a count, `auto-fill` or `auto-fit`. An element is placed by line
number, counted from the end when it is negative, or by `span 2`. Lines and areas have no names.

```css
.bag {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(72px, 1fr));
  gap: 8px;
}

.bag .wide {
  grid-column: span 2;
}
```

### Layers

Every box counts as positioned, so `z-index` works on any of them, and boxes with the same level pile
up in tree order. As in CSS, `z-index`, an `opacity` under 1 and a `transform` hold the layers of
what is inside them. The pointer finds the box that is on top. A raised box is still cut by an
ancestor that hides its overflow.

### Text that does not fit

`text-overflow: ellipsis` works on an element that holds only text, with `display: block` and an
`overflow` other than `visible`. A tab in `pre` or `pre-wrap` is always eight spaces wide.

## Contract versions

The subset is versioned. Each build writes the contract it was compiled against into
`orion.json` (`"contract": 1`), and a runtime refuses a UI that needs a newer contract than it
supports. A UI that must also run on an older runtime pins the version in the Vite plugin, and
then properties added after that version are lint errors:

```ts
orion({ contract: 0 });
// overflow-y needs CSS contract 1; this UI pins contract 0
```

| Version | Phase | Adds                                                                                                                                                                                                                                                                                     |
| ------- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0       | O0    | Selectors, flexbox, box model, borders, colors, `font-size`, `line-height`, `text-align`                                                                                                                                                                                                 |
| 1       | O2    | `direction`, `text-align: start` and `end`, `overflow`, `overflow-x`, `overflow-y`                                                                                                                                                                                                       |
| 2       | O4    | `transition` and its longhands, `transform`, `:focus`, `:focus-visible`, `:focus-within`, `:disabled`                                                                                                                                                                                    |
| 3       | O5    | `font-family`, `font-weight`                                                                                                                                                                                                                                                             |
| 4       | O5    | `object-view-box`, `border-image` and its longhands, `-orion-tint`, grid, `z-index`, a border per side, `white-space`, `letter-spacing`, `text-overflow`, `pointer-events`, `image-rendering`, `scale()` and `rotate()`, `transform-origin`, `animation` and its longhands, `@keyframes` |

## Values

- Lengths: `px`, `%`, `em`, `rem` (16 px), and `0`. `auto` where CSS allows it.
- Colors: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, and the names
  `transparent`, `black`, `white`, `red`, `green`, `blue`, `yellow`, `orange`, `purple`, `gray`
  and `grey`.
- Pictures: `url()` with a path, a `data:` URL or a `host:` name.
- Numbers for `flex-grow`, `flex-shrink`, `opacity`, and unitless `line-height`.

## Errors

There are three kinds:

- **Not in the subset**, with what to use instead: `float`, `clear`, multi-column layout,
  `filter` and `backdrop-filter`, physical units such as `cm` or `pt`, dashed or
  dotted borders, `!important`.
- **Planned, not implemented yet**: for example `box-shadow`, `vw` and
  `vh`, `var()` and `calc()`, at-rules such as `@media`, named grid areas and per-corner
  radius.
- **Unknown** properties and malformed values.

Given this file:

```css
.a {
  color: red;
  float: left;
}
```

the build stops with:

```
Orion CSS lint failed:
src/style.css:3:3: float is not supported; use display: flex
```

Every error in the file is listed, one per line, as `file:line:column: message`. The same text
shows in the terminal and in the error panel of the [live preview](./preview).

Errors are handled in one of three ways:

| When                                 | What happens                                                                                                                     |
| ------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| `vite build`                         | The build fails                                                                                                                  |
| `vite` (the live preview)            | Valid rules apply; the errors go to the terminal and the preview's error panel                                                   |
| `ORION_CSS_ERRORS=report vite build` | Valid rules apply; the errors go into `diagnostics` in `orion.json`, and the native viewer prints them and draws them in a panel |

The last two let you compare a broken stylesheet in the browser and in the host: both draw the
same rules and show the same lines.

## A sheet as a table

An imported sheet is on as soon as the UI starts. With `?table` the import only gives its table, and
`setStyleSheet` puts it on under a name. A sheet that takes a name already in use replaces the one
before and keeps its place in the order, so a UI can change its whole look while it runs:

```ts
import { setStyleSheet } from "@adoriona/orion-dom";
import dark from "./dark.css?table";
import light from "./light.css?table";

const wear = (look: "dark" | "light") => setStyleSheet("look", look === "dark" ? dark : light);
```

Two looks that only differ in a few values can share one sheet. The plugin's `rewriteCss` option gets
the source, the file and the query of the import, and returns what is compiled, so `$ink` can be one
colour in `./app.css?table&look=dark` and another one without it.

## Inline styles

A value that a screen works out while it runs, such as how full a bar is or where a marker sits,
goes in the element's own style. In the four adapters that is the `style` prop:

```tsx
<div className="fill" style={{ width: `${percent}%` }} />
<div className="marker" style={{ transform: `translate(${x}px, ${y}px)`, opacity: 0.8 }} />
```

Code that holds the element, through a `ref` for example, can write the same style without a
render. That is the cheapest way to move something on every frame:

```tsx
marker.current.style.transform = `translate(${x}px, ${y}px)`;
```

With many elements at once, `setTransform` takes the same steps as numbers (pixels, degrees and
factors), so no text is written and read again. It always writes: call it when something has moved.

```tsx
marker.current.style.setTransform(["translate", x, y], ["rotate", 45], ["scale", 1.2, 1.2]);
```

- **Position**: `top`, `right`, `bottom`, `left`.
- **Size**: `width`, `height`, and their `min-` and `max-` forms.
- **`font-size`** and **`z-index`**, with the same rules as in a style sheet.
- **`opacity`**, **`transform`**, **`transform-origin`** and **`object-view-box`**.
- Names in `camelCase` or with dashes. A number is a length in pixels (or the opacity, or the layer); text takes
  `px`, `%`, `em` and `rem`, and `auto` where CSS does.
- `null`, `undefined`, `false` and `""` take the value out, and the style sheets decide again.
- The element's own style wins over every rule, and `transition` applies to it.

Everything else belongs in a class, where the lint sees it. Another property, or a value that does
not parse, warns once in the log and leaves the style as it was. A change of only `opacity` and
`transform` [skips the layout](./benchmarks#a-changed-frame). Inline styles came with contract 3.
