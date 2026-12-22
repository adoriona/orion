# Benchmarks

Three reference screens, each measured in three ways: Orion native, the Orion wasm preview in a
browser, and the same React app rendered by the browser's own DOM and CSS engine. The goal is a
baseline for the roadmap, not a marketing number: every column pays for different things, and
the notes below say which.

## Screens

| Screen | Source      | What it stresses                                                        |
| ------ | ----------- | ----------------------------------------------------------------------- |
| HUD    | `apps/hud`  | small tree, host state updates every frame, toasts                      |
| List   | `apps/list` | 500 rows of four columns in a 400 px box with `overflow-y: auto`        |
| Menu   | `apps/menu` | pause menu cycling Arabic (RTL), Thai and English; three fonts, shaping |

## Columns

- **Orion native**: release `orion-demo --headless` on the GPU (wgpu, Vulkan), 800x600. The
  JS engine is QuickJS.
- **Orion wasm**: the preview runtime (`@adoriona/orion-preview`, WebGL2) built for production
  as a static page that loads the same `dist/app.js` as the native demo. React runs in the
  browser's JS engine; style, layout and paint run in the wasm core.
- **React DOM**: the same `App.tsx` and `style.css` built with `react-dom` (production), with a
  reset that matches Orion's defaults (`box-sizing: border-box`, `display: block`). The browser
  does style, layout and paint. This is the clean web baseline; the preview's `?mode=dom` was
  left out because it restyles in JS on top of the browser and measures neither engine alone.

All three draw the same pixels (checked side by side before measuring).

## Method

- **First frame**: native, from reading `orion.json` to the end of the first frame (GPU device
  creation excluded; process start to first frame is 290 to 460 ms with it). Browser, from
  navigation start to the frame after the UI first appears; it includes downloading and
  compiling the 6.9 MB wasm core and the fonts.
- **Click**: work from the click to the next frame, waiting for vsync excluded. Native, the
  `update + render` time of the click frame (`--timings`, which includes the click handler).
  Browser, time in the pointer and click handlers plus the next frame's main-thread work (rAF
  callbacks, style, layout, paint), measured in the page with the Performance API. 20 clicks per
  run (list: a different row each click), median.
- **Idle frame**: native, median `update + render` over frames 60 to 600 (the native loop redraws
  every frame). Browser, median main-thread time per frame over 2 s.
- **Scroll frame** (list): 6 px per frame. Native `--scroll 6`; browser, wheel events through the
  DevTools protocol, main-thread time per frame.
- **Peak memory**: native, max RSS (`/usr/bin/time -v`). Browser, peak RSS of the page's
  renderer process plus the GPU process. Both include GPU driver mappings.
- Every case ran 3 times; the tables show medians. Raw runs, scripts and charts stay out of the
  repository.

Machine: AMD Ryzen 5 3600 (6 cores, 12 threads), 32 GB RAM, NVIDIA RTX 2060 (driver 595),
Linux 7.0, Chrome 156 headless with GPU (ANGLE on Vulkan). Load average during the runs: 1.4 to
5.8 on 12 threads (other jobs were running).

## Results (median of 3 runs)

| Screen | Column       | First frame (ms) | Click (ms) | Idle frame (ms) | Scroll frame (ms) | Peak RSS (MB) |
| ------ | ------------ | ---------------: | ---------: | --------------: | ----------------: | ------------: |
| HUD    | Orion native |               40 |       1.06 |            0.11 |                 - |           180 |
| HUD    | Orion wasm   |              423 |       1.31 |            0.13 |                 - |           414 |
| HUD    | React DOM    |              213 |       0.78 |            0.09 |                 - |           364 |
| List   | Orion native |              210 |       8.30 |            0.12 |              0.29 |           208 |
| List   | Orion wasm   |              531 |       3.53 |            0.14 |              0.84 |           446 |
| List   | React DOM    |              204 |       1.81 |            0.07 |              0.15 |           388 |
| Menu   | Orion native |               53 |       0.67 |            0.11 |                 - |           190 |
| Menu   | Orion wasm   |              440 |       0.78 |            0.07 |                 - |           416 |
| Menu   | React DOM    |              256 |       0.20 |            0.06 |                 - |           359 |

JS heap after the runs (browser only): wasm 2.9 to 5.0 MB, React DOM 1.4 to 2.7 MB. The wasm
core's own linear memory is not part of that figure.

## Notes

- **The list click is a JS engine cost.** The same React update takes 8.3 ms natively against
  3.5 ms in the wasm preview, where React runs in a JIT engine and only style, layout and paint
  are Orion's. QuickJS has no JIT, so large React reconciles are the native bottleneck (see
  [JS engines](./js-engines)); memoising the rows already cut it from about 150 ms.
- **Start-up is cheap natively.** A small screen is on screen 40 to 50 ms after loading the
  bundle. The list's 210 ms is mounting 500 rows (about 5,500 nodes) through QuickJS. The wasm
  preview pays for fetching and compiling the core on every load, which is fine for a dev tool.
- **Frame costs are all well under a millisecond**, except the wasm preview while scrolling.
  The browser scrolls on its compositor thread, so its main-thread number leaves out work that
  native counts (native times include the GPU submit and wait).
- **Native memory is about half** of what the browser needs for the same screen (two
  processes). A good part of the native RSS is likely GPU driver mappings, not Orion itself.
- Whole-browser CPU time per frame (all processes, from `/proc`) was also recorded: 0.2 to
  0.8 ms per idle frame. It is dominated by the browser's own frame machinery and the
  measurement harness, so it is not in the table.

## A changed frame

The cost of one host value that changes, on the CPU and without the GPU: from `set_state` to the
end of the last `update`, 560 to 2,400 changes per case, on the same machine. _Warm_ changes a
value every frame; _cold_ leaves 8 ms of other work that empties the caches between two changes,
which is what a game does. The large HUD has 122 React nodes and asks for its values with a
command, so each change takes two updates. The inline style rows move or widen one of 125 boxes from
a `style` prop in React.

| Case                | Warm: median / p99 (ms) | Cold: median / p99 (ms) | Cold, before (ms) |
| ------------------- | ----------------------: | ----------------------: | ----------------: |
| HUD, one text       |             0.17 / 0.23 |             0.40 / 0.45 |       0.46 / 0.55 |
| HUD, one bar        |             0.50 / 0.92 |             0.76 / 0.93 |       0.81 / 1.37 |
| Large HUD, one text |             0.39 / 1.18 |             0.74 / 0.96 |       2.19 / 3.33 |
| Inline `transform`  |             0.16 / 0.18 |             0.42 / 0.47 |                 - |
| Inline `width`      |             0.18 / 0.20 |             0.48 / 0.52 |                 - |

Where the time of the large HUD goes, cold:

| Part                                       | Before (ms) | Now (ms) |
| ------------------------------------------ | ----------: | -------: |
| Script: the framework and the components   |        2.04 |     0.58 |
| Script: timers, animation frames, take ops |        0.05 |     0.05 |
| Values in, commands out, apply ops         |        0.02 |     0.02 |
| Style                                      |      < 0.01 |   < 0.01 |
| Layout (text shaping included)             |        0.13 |     0.07 |
| Text shaping                               |        0.05 |     0.03 |
| Display list                               |        0.04 |     0.04 |

- **Rendering less is most of it.** The old large HUD read its clock at the top, so every node
  rendered again for one text. Now only the components that show the time do
  ([only what changed](./host-bridge#only-what-changed)).
- **The slow frames were the garbage collector.** A pass takes about 1 ms and used to land on a
  changed frame every 10 to 15 changes. The runtime now collects on an update where nothing
  happens, once 32 updates have changed something. A UI that changes on every single frame gives it no such moment, and
  the engine collects by itself: that is the warm p99.
- **A text of the same size skips the layout**, and a one-line text is shaped once.

## Open questions

- RmlUi and Ultralight are the obvious native peers but were not measured: both need a
  third-party download (and, for Ultralight, a licence) that has not been approved yet.
- A run on lavapipe (software Vulkan, as in CI) would show how much of the native frame cost is
  GPU-bound.
