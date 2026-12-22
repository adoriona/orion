# Frameworks

Every framework adapter talks to the same minimal DOM (`@adoriona/orion-dom`, see
[ADR 0003](../adr/0003-minimal-dom-react-first)), so the core, the CSS, the preview and the host
bridge behave the same whatever the UI is written in. React came first; Vue, Solid and Preact
follow. The rule for the core: every feature must work with React and at least one other
framework, and the examples prove it in the headless smoke runs of `dev.sh check`.

| Framework | Package                  | How it renders                                        | Example                |
| --------- | ------------------------ | ----------------------------------------------------- | ---------------------- |
| React     | `@adoriona/orion-react`  | react-reconciler host config                          | `apps/counter`, others |
| Vue       | `@adoriona/orion-vue`    | `createRenderer` from `@vue/runtime-core`             | `apps/inventory-vue`   |
| Solid     | `@adoriona/orion-solid`  | `createRenderer` from `solid-js/universal`            | `apps/counter-solid`   |
| Preact    | `@adoriona/orion-preact` | Preact itself, on the Orion nodes (no renderer layer) | `apps/counter-preact`  |

`apps/inventory` and `apps/inventory-vue` share the same CSS file and sample host, and draw the
same pixels in the native demo.

## Host bridge in each framework

Every adapter exports the same three names over `@adoriona/orion-host`; only the shape of the
state follows the framework.

| Framework | `useHostState(key)` returns | `useHostEvent(name, fn)`            | `useHostCommand(name)`      |
| --------- | --------------------------- | ----------------------------------- | --------------------------- |
| React     | the value (re-renders)      | listens while mounted               | `(args) => Promise<result>` |
| Vue       | a shallow ref               | listens until the scope is disposed | same                        |
| Solid     | a signal accessor           | listens until the owner cleans up   | same                        |
| Preact    | the value (re-renders)      | listens while mounted               | same                        |

All four take a selector as the second argument, `useHostState(key, select)`, and then follow only
the part it picks ([only what changed](./host-bridge#only-what-changed)).

## Setup

Each example's `vite.config.ts` adds the framework's own plugin next to `orion()`:

- **React**: `@vitejs/plugin-react`; `createRoot().render(<App />)`.
- **Vue**: `@vitejs/plugin-vue` for single-file components; `createApp(App).mount()`. The Orion
  plugin aliases `vue` to `@adoriona/orion-vue`, which re-exports the Vue runtime, so compiled
  templates use the Orion renderer instead of the browser one.
- **Solid**: `vite-plugin-solid` with `solid: { generate: "universal", moduleName:
"@adoriona/orion-solid" }`; `render(() => <App />)`.
- **Preact**: no plugin, only `oxc: { jsx: { runtime: "automatic", importSource: "preact" } }`;
  `render(<App />)`. Write `class`, not `className`.

`mount()` and `render()` use the UI root unless given another Orion element. In TypeScript files
of a non-React example, a `/** @jsxImportSource solid-js */` (or `preact`) line picks the JSX
types, because the repository's `tsconfig.json` defaults to React's.

## What the minimal DOM offers

Adapters only use: `createElement`, `createElementNS` and `createTextNode` on `document`;
`insertBefore`, `appendChild`, `removeChild`, `remove`; `setAttribute`, `removeAttribute`;
`style`; `addEventListener`, `removeEventListener` (listeners get the element as `this`); `textContent`,
`data`/`nodeValue`; `parentNode`, `firstChild`, `nextSibling`; and `ownerDocument`, which Preact
uses to create nodes. Event props other than the supported ones warn once. The `style` prop takes
the values that change while a screen runs: [inline styles](./css#inline-styles).

Vue and Solid insert empty text nodes as anchors and placeholders (Vue's comments become empty
text nodes too). A text node created empty stays out of the core until it gets text, so these
anchors never become layout items and never add a flex or grid gap.
