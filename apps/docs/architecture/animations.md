# Animations

Orion animates with CSS transitions. They give buttons, focus rings and panels the small feedback
a game screen needs, and they run in the core, so every host gets them without code.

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

- Properties: `opacity`, `color`, `background-color`, `border-color` and `transform`, or `all`.
- `transition` and its longhands `transition-property`, `transition-duration`,
  `transition-timing-function` and `transition-delay`, each a comma list as in CSS.
- Timing: `linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out` and `cubic-bezier()`.
- A change in the middle of a transition starts from the current value.
- Transitions start on any style change: a class from the UI, `:hover`, `:active`, `:focus`.

## Transform

`transform` takes `translate()`, `translateX()` and `translateY()` in `px`, `%` (of the element's
own size) or `em`. The element moves when drawn and when hit-tested, and its layout space stays
where it was, as in CSS. Scale and rotation are not supported yet.

## Values from code

`style` sets a position, a size, an opacity or a transform from code, with the element's own
`transition` or frame by frame from `requestAnimationFrame`; see
[inline styles](./css#inline-styles). Opacity and transform never run the layout.

## Time and frames

The host moves time forward with `Ui::advance(dt_ms)` (part of `orion_update` in C), and
`Ui::animating()` stays true while a transition or a fling is running, so a host that only redraws
on input knows to keep going.

## Reduced motion

`Ui::set_reduced_motion(true)` (`orion_set_reduced_motion` in C) makes every transition jump to its
end value. Hosts pass the system setting or a game option. The preview follows the browser's
`prefers-reduced-motion`.

## Not yet

`@keyframes` and `animation` are still on the CSS contract's later list; the CSS lint names them.
