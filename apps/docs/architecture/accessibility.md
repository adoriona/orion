# Accessibility

Orion draws its own pixels, so screen readers cannot read the UI from the window. The core
describes it instead, and the host passes that description to the platform's accessibility API.

## The tree

`Ui::accessibility_tree()` (or `accessibility_json()`, `orion_accessibility_json` in C) lists what
a screen reader announces, in document order:

```json
[
  {
    "id": 35,
    "parent": null,
    "role": "switch",
    "name": "Music",
    "bounds": [570, 291, 56, 30],
    "focusable": true,
    "focused": false,
    "disabled": false,
    "states": [["checked", "true"]]
  }
]
```

| Field                              | Comes from                                                                                                                                    |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `role`                             | `role`, or the tag (`button`, `input` as `textbox`, `img`, `a` as `link`, `ul`, `li`, `h1`..`h6`...); `text` for elements with their own text |
| `name`                             | `aria-label`, `aria-labelledby` (ids), `alt`, the text of buttons, links, headings and switches, `title`, `placeholder`                       |
| `value`                            | a field's value, `aria-valuetext` or `aria-valuenow`                                                                                          |
| `range`                            | `aria-valuemin` and `aria-valuemax`                                                                                                           |
| `level`                            | `aria-level`, or the heading tag                                                                                                              |
| `bounds`                           | the element's box in logical pixels (times the viewport scale for physical ones)                                                              |
| `focusable`, `focused`, `disabled` | the focus model                                                                                                                               |
| `states`                           | `aria-checked`, `aria-pressed`, `aria-selected`, `aria-expanded`, as written                                                                  |

`parent` is the nearest listed ancestor. Elements with `display: none` or `aria-hidden="true"` are
left out with their children, and so are the children of buttons, switches, sliders and other
controls a screen reader reads as one thing.

Write the UI with the same ARIA as on the web. The settings example labels each control with
`aria-labelledby` pointing at its row label, uses `role="switch"` with `aria-checked` for toggles
and `role="meter"` for the volume. The React, Vue and Solid adapters write `aria-*` booleans as
`"true"` and `"false"`, like their browser renderers.

## Hosts

A host builds the platform tree from the JSON (AccessKit, UI Automation, AT-SPI, Android's
accessibility nodes) and refreshes it after `update`. Changes in an `alert` or other live region
are announced by comparing two trees. No bridge ships with Orion yet. The demo writes the tree
with `--accessibility FILE`.

In the browser preview, the DOM mode is read by the browser's own screen reader support; the
canvas mode has no screen reader path.

## Text size

`Ui::set_text_scale(scale)` (`orion_set_text_scale`) multiplies every font size, from 0.5 to 3.
Sizes in `em` grow with the text and sizes in `px` stay, like a browser's text-only zoom, so size
boxes that hold text in `em`. The demo takes `--text-scale 1.5`.

## Motion

See [reduced motion](./animations#reduced-motion).
