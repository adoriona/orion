# Input and focus

A game UI has to work with a gamepad, a keyboard, a mouse and a touch screen, often on the same
screen. The core takes all four and turns them into the DOM events the UI already listens to
(`click`, `focus`, `blur`, `input`, `change`, `cancel`), so a component written for the mouse also
works with a pad. How focus moves is set in [ADR 0010](../adr/0010-spatial-focus-model).

## Actions

Hosts map their buttons and keys to eight actions and call `Ui::action` (`orion_action` in C):

| Action     | Default keys and buttons       | Effect                                                          |
| ---------- | ------------------------------ | --------------------------------------------------------------- |
| `up`       | arrow up, d-pad up             | focus the nearest focusable element above                       |
| `down`     | arrow down, d-pad down         | ... below                                                       |
| `left`     | arrow left, d-pad left         | ... to the left                                                 |
| `right`    | arrow right, d-pad right       | ... to the right                                                |
| `next`     | Tab, right trigger             | next element in document order (wraps)                          |
| `previous` | Shift+Tab, left trigger        | previous element in document order (wraps)                      |
| `activate` | Enter, Space, south button (A) | a `click` on the focused element                                |
| `cancel`   | Escape, east button (B)        | a `cancel` event on the focused element (or the root), bubbling |

With nothing focused, the first action focuses the element with `autofocus`, or else the first
focusable one. Focusable means `button`, `input`, `select`, `textarea`, `a`, or anything with
`tabindex="0"` or higher, that is not `disabled` and not inside `display: none`. A newly focused
element is scrolled into view inside its scroll containers: one already in view moves nothing, any
other lands in the middle.

Focus from an action sets `:focus-visible`; a mouse press sets only `:focus`, like a browser. Style
the pad highlight with `:focus-visible` and both with `:focus`. `:focus-within` matches the
ancestors of the focused element.

The arrows stop at the last element that way. With `data-focus-wrap="vertical"`, `"horizontal"` or
`"both"` on a container they go round inside it instead: down from the last row is the first one, and
right from the end of a row its start. On the axis that wraps, the arrows do not leave the container.

```tsx
<div className="menu" data-focus-wrap="vertical">
```

`Ui::action` returns the events it caused, and `UiRuntime::action` (`taken` in C) whether the UI took
the step: the focus moved, or a listener heard the `click` or the `cancel`. When it did not, the step
is the host's: it can move on to another window, or close this one on a cancel.

The UI can also move focus itself: `element.focus()` and `blur()` in `@adoriona/orion-dom`, and
`autoFocus` in React.

## Gamepads in the hosts

- The native demo reads gamepads through gilrs (needs libudev on Linux): d-pad and left stick for
  the arrows, A to activate, B to cancel, triggers for next and previous.
- The preview reads the keyboard only.
- The example hosts and any other host map their own input to `orion_action`.

## Sharing the pointer with the game

A window can open with the mouse already inside. `pointer_rest` tells the UI where, so what is under it
takes its hover style, while `onPointerEnter` waits for the first real movement to something else.

The pointer calls (`pointer_move`, `pointer_down`, `pointer_up` and `touch_start`) return whether the
pointer is over something of the UI, `over` in C. When it is not, the click belongs to the game
behind.

Every element inside the root counts, drawn or not, unless its `pointer-events` is `none`. As in CSS
the value is inherited, so a page that covers the screen lets the pointer through and each panel takes
it back:

```css
.page {
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.panel {
  pointer-events: auto;
}
```

An element with `none` also lets clicks, hover and touches reach what is under it, such as a badge
over a button.

`:hover` also follows a page that moves under a pointer at rest: a list that scrolls, or a window
that opens. The `pointerenter` and `pointerleave` events wait for the pointer to move, so a UI that
selects what the pointer enters keeps the selection of the pad or the keyboard until then:

```tsx
<button onPointerEnter={(event) => event.currentTarget.focus()}>
```

## Touch

`Ui::touch_start`, `touch_move`, `touch_end` and `touch_cancel` take one call per finger (an id
per finger):

- A finger that lifts within 8 px of where it landed is a tap: hover, press and `click`, as with
  the mouse.
- A finger that moves further scrolls the scroll container under it (`overflow: scroll` or
  `auto`) and never clicks.
- Lifting while moving starts a fling that slows down over the next frames. A new touch stops
  it. Call `advance(dt_ms)` and `update()` while `animating()` is true.

The preview sends touch input when the browser reports `pointerType: "touch"`, so the browser's
device mode can be used to test it.

## Text fields

`<input>` is a single-line text field. The core keeps its `value` attribute and a caret:

- `Ui::text_input(text)` inserts typed text at the caret (from the keyboard, an IME or a soft
  keyboard). Control characters are dropped.
- `Ui::key(Key)` handles Backspace, Delete, Left, Right, Home, End and Enter.
- Each edit fires `input` with the new value. Enter, or leaving the field after an edit, fires
  `change`, as in a browser.
- A press puts the caret under the pointer. A long value slides left to keep the caret in view.
- `placeholder` shows, at half opacity, while the value is empty.
- `Ui::text_input_rect()` gives the focused field's box: the host opens its soft keyboard or
  places its IME window there, and sends editing keys to the field instead of the arrows.

In React, `onChange` and `onInput` both get the `input` event, like React DOM, and writing `value`
updates the field. In C these are `orion_text_input`, `orion_key` with `ORION_KEY_*`, and
`orion_text_input_rect`.

Not yet supported: selection, the clipboard, IME composition text, password fields, multiple lines
and a blinking caret. The browser preview in canvas mode reads key presses, so paste and IME input
do not reach the field there; the DOM mode uses a real `<input>` and gets both.

## Scripted runs

The demo can replay input headless with `--script` (one step every `--step-every` frames):

| Step               | Meaning                                      |
| ------------------ | -------------------------------------------- |
| `down`, `activate` | an action by name                            |
| `tap:CLASS`        | a tap in the middle of the first `.CLASS`    |
| `drag:CLASS:DY`    | a finger dragged `DY` pixels over `.CLASS`   |
| `type:TEXT`        | typed text for the focused field             |
| `key:NAME`         | an editing key by its DOM name (`ArrowLeft`) |

`dev.sh scripts` runs every example with only pad actions and again with only touch, plus a typing
run on the settings screen.
