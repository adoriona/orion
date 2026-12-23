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

| Group                | Properties                                                                                                                                                                       |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Display and position | `display` (`flex`, `block`, `none`), `position` (`relative`, `absolute`; `static` acts as `relative`), `top`, `right`, `bottom`, `left`, `inset`                                 |
| Flexbox              | `flex-direction`, `flex-wrap`, `justify-content`, `align-content`, `align-items`, `align-self`, `flex`, `flex-grow`, `flex-shrink`, `flex-basis`, `gap`, `row-gap`, `column-gap` |
| Box model            | `width`, `height`, `min-*` and `max-*`, `margin` and its sides, `padding` and its sides                                                                                          |
| Borders              | `border`, `border-width` (1 to 4 values), `border-color`, `border-style` (`solid`, `none`), `border-radius` (one value)                                                          |
| Color and effects    | `color`, `background-color`, `background` (a single color), `opacity`                                                                                                            |
| Pictures             | `object-view-box`, `border-image` (`-source`, `-slice`, `-width`, `-repeat`), `-orion-tint`; see [Images](./images)                                                              |
| Text                 | `font-size`, `font-family`, `font-weight`, `line-height`, `text-align` (`start`, `end`, `left`, `center`, `right`), `direction` (`ltr`, `rtl`)                                   |
| Overflow             | `overflow`, `overflow-x`, `overflow-y` (`visible`, `hidden`, `clip`, `scroll`, `auto`); `scroll` and `auto` clip and scroll with the wheel, without scrollbars                   |
| Motion               | `transition` and its longhands, `transform` (`translate()`, `translateX()`, `translateY()`); see [Animations](./animations)                                                      |

## Contract versions

The subset is versioned. Each build writes the contract it was compiled against into
`orion.json` (`"contract": 1`), and a runtime refuses a UI that needs a newer contract than it
supports. A UI that must also run on an older runtime pins the version in the Vite plugin, and
then properties added after that version are lint errors:

```ts
orion({ contract: 0 });
// overflow-y needs CSS contract 1; this UI pins contract 0
```

| Version | Phase | Adds                                                                                                  |
| ------- | ----- | ----------------------------------------------------------------------------------------------------- |
| 0       | O0    | Selectors, flexbox, box model, borders, colors, `font-size`, `line-height`, `text-align`              |
| 1       | O2    | `direction`, `text-align: start` and `end`, `overflow`, `overflow-x`, `overflow-y`                    |
| 2       | O4    | `transition` and its longhands, `transform`, `:focus`, `:focus-visible`, `:focus-within`, `:disabled` |
| 3       | O5    | `font-family`, `font-weight`                                                                          |
| 4       | O5    | `object-view-box`, `border-image` and its longhands, `-orion-tint`                                    |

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
- **Planned, not implemented yet**: for example `display: grid`, `z-index`,
  `animation`, `box-shadow`, `vw` and
  `vh`, `var()` and `calc()`, at-rules such as `@media`, per-side borders and per-corner radius.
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

- **Position**: `top`, `right`, `bottom`, `left`.
- **Size**: `width`, `height`, and their `min-` and `max-` forms.
- **`opacity`**, **`transform`** and **`object-view-box`**.
- Names in `camelCase` or with dashes. A number is a length in pixels (or the opacity); text takes
  `px`, `%`, `em` and `rem`, and `auto` where CSS does.
- `null`, `undefined`, `false` and `""` take the value out, and the style sheets decide again.
- The element's own style wins over every rule, and `transition` applies to it.

Everything else belongs in a class, where the lint sees it. Another property, or a value that does
not parse, warns once in the log and leaves the style as it was. A change of only `opacity` and
`transform` [skips the layout](./benchmarks#a-changed-frame). Inline styles came with contract 3.
