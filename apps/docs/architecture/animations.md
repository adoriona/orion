# Animations

Orion animates with CSS transitions and `@keyframes`. They give buttons, focus rings and panels the
small feedback a game screen needs, and they run in the core, so every host gets them without code.

## Transitions

```css
.button {
  transition:
    background-color 120ms ease-out,
    transform 120ms ease-out;
}
.button:focus-visible {
  background-color: #4b7cff;
  transform: translateY(-2px);
}
```

- Properties: `opacity`, `color`, `background-color`, `border-color`, `transform` and `-orion-tint`, or
  `all`.
- `transition` and its longhands `transition-property`, `transition-duration`,
  `transition-timing-function` and `transition-delay`, each a comma list as in CSS.
- Timing: `linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out` and `cubic-bezier()`.
- A change in the middle of a transition starts from the current value.
- Transitions start on any style change: a class from the UI, `:hover`, `:active`, `:focus`.

## Transform

```css
.badge {
  transform: translate(-50%, 0) rotate(-8deg) scale(1.2);
  transform-origin: bottom left;
}
```

- Functions: `translate()`, `translateX()` and `translateY()` in `px`, `em` or `%` of the element's
  own size; `scale()`, `scaleX()` and `scaleY()` with numbers or percentages, negative ones flip;
  `rotate()` in `deg`, `turn`, `rad` or `grad`. `skew()`, `matrix()` and the 3D functions are lint
  errors.
- Several functions apply from right to left, as in CSS. `transform-origin` takes one or two
  values, a length, a percentage or a side, and is the center unless you say otherwise.
- The element and what is inside it move when drawn and when hit-tested, and its layout space stays
  where it was. Boxes that the host asks for are the upright rectangle around the turned one.
- Between two values, functions of the same kind change one by one, so `rotate(0deg)` to
  `rotate(360deg)` is a full turn; lists that do not match go through their matrices.
- Text that only grows evenly is drawn at its new size. While a scale is moving, and whenever text
  is turned or stretched, the letters drawn at their normal size are stretched instead.

## Keyframes

```css
.beacon {
  animation: pulse 900ms ease-in-out infinite alternate;
}
@keyframes pulse {
  from {
    transform: scale(1);
  }
  to {
    transform: scale(1.2);
    opacity: 0.6;
  }
}
```

- `animation` and its longhands: name, duration, timing function, delay, iteration count (a number
  or `infinite`), direction, fill mode and play state. An element can play several, separated by
  commas; the last one wins where they touch the same property.
- `@keyframes` take `from`, `to` and percentages, and animate the same properties as transitions. A
  property that `from` or `to` leaves out starts or ends in the element's own style.
  `animation-timing-function` in a keyframe is for the way to the next one.
- A name has to be in the same CSS file as its `@keyframes`; the lint catches a misspelled one.
- An animation starts when the element appears or gets the `animation`, and goes on through other
  changes of style. To start it again, take the class away and put it back, or give the element a
  new `key`. Hiding a parent with `display: none` and showing it again does not restart it.
- While an endless animation is on screen every frame is drawn again, but the layout does not run.
- The `dom` preview steps between tints instead of mixing them.

## Values from code

`style` sets a position, a size, an opacity or a transform from code, with the element's own
`transition` or frame by frame from `requestAnimationFrame`; see
[inline styles](./css#inline-styles). Opacity and transform never run the layout.

## Time and frames

The host moves time forward with `Ui::advance(dt_ms)` (part of `orion_update` in C), and
`Ui::animating()` stays true while a transition, an animation or a fling is running, so a host that only redraws
on input knows to keep going.

## Reduced motion

`Ui::set_reduced_motion(true)` (`orion_set_reduced_motion` in C) makes every transition jump to its
end value and every animation to its end; an endless one does not play. Hosts pass the system setting or a game option. The preview follows the browser's
`prefers-reduced-motion`.
