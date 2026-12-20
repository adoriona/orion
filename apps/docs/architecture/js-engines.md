# JS engines

Orion runs the UI bundle in QuickJS-ng (through `rquickjs` 0.15, in `orion-js`). This page
measures it against V8 on the same bundles, to decide whether to keep it and when a JIT engine
would pay off. Measured on 2026-12-19.

## Method

- **Engines**: QuickJS-ng 0.18 (`rquickjs` 0.15, release build); V8 from Node 24 with
  `--jitless` (interpreter only, the stand-in for platforms that forbid JIT); V8 from Node 24 with
  its JIT, as a ceiling.
- **Host**: a stub host per engine with the same globals `orion-js` installs (the prelude,
  `__orionLog`, `__orionHostCommand`, `__orionHostDeliver`, `__orionTakeOps`, `__orionDispatch`).
  Every call drains the job queue, like `JsRuntime`. The ops sink only counts bytes, so this is JS
  time only: no style, layout or paint. The V8 host runs the bundle in a `vm` context whose
  microtasks drain after each call.
- **Workload**: each example's `dist/app.js`. Compile is parse to bytecode (V8 only pre-parses,
  the rest is compiled lazily during mount, so compare compile + mount). Mount is running the
  bundle plus the first frame that sends ops, with the initial host state delivered. Updates are
  100 frames, each a click (`counter`, `inventory`, `inventory-vue`, `list`, `menu`) or a host
  state change (`hud`), followed by timers, animation frames and taking the ops.
- **Memory**: live JS heap after a forced GC (V8's number includes about 4.2 MiB of its own
  heap) and the process peak RSS.
- **Runs**: one process per run, 3 runs, medians; a case whose spread went over 1.5x got two
  more runs (median of 5). `list` was re-run 5 times after its rebuild (clicking the selected row
  now clears it); the numbers moved under 10%. The machine was shared with other builds (load average 5 to 7 on 12
  threads).

## Results

Times in ms, medians.

| Example         | Compile (QJS / jitless / JIT) | QJS bytecode load | Mount (QJS / jitless / JIT) | 100 updates (QJS / jitless / JIT) |
| --------------- | ----------------------------- | ----------------- | --------------------------- | --------------------------------- |
| `counter`       | 18 / 5.1 / 5.1                | 0.7               | 1.1 / 7.2 / 7.4             | 21 / 17 / 12                      |
| `hud`           | 24 / 5.9 / 5.0                | 0.8               | 2.6 / 9.0 / 8.3             | 58 / 31 / 15                      |
| `inventory`     | 19 / 5.1 / 5.0                | 0.7               | 3.4 / 8.8 / 8.9             | 114 / 57 / 21                     |
| `inventory-vue` | 8.8 / 3.1 / 2.8               | 0.4               | 3.9 / 9.0 / 9.1             | 51 / 28 / 17                      |
| `list`          | 18 / 4.7 / 4.8                | 0.6               | 120 / 68 / 38               | 4103 / 1556 / 158                 |
| `menu`          | 18 / 4.9 / 5.0                | 0.6               | 1.1 / 6.7 / 7.0             | 40 / 28 / 19                      |

| Example         | Live JS heap MiB (QJS / jitless / JIT) | Peak RSS MiB (QJS / jitless / JIT) |
| --------------- | -------------------------------------- | ---------------------------------- |
| `counter`       | 0.7 / 4.9 / 5.3                        | 6.3 / 49 / 54                      |
| `hud`           | 0.8 / 5.0 / 5.5                        | 6.2 / 49 / 56                      |
| `inventory`     | 0.9 / 5.1 / 5.6                        | 6.2 / 50 / 62                      |
| `inventory-vue` | 0.7 / 4.8 / 5.3                        | 5.3 / 48 / 53                      |
| `list`          | 10 / 10 / 11                           | 23 / 96 / 110                      |
| `menu`          | 0.7 / 5.1 / 5.7                        | 6.1 / 51 / 61                      |

Pure-JS micro set (ms):

| Test                                 | QuickJS-ng | V8 jitless | V8 JIT |
| ------------------------------------ | ---------- | ---------- | ------ |
| Object alloc churn (200k objects)    | 87         | 34         | 9.8    |
| String building (200k pieces)        | 53         | 23         | 14     |
| JSON round trip (500 rows, 50 times) | 118        | 23         | 24     |
| 500-row virtual DOM diff (50 times)  | 265        | 86         | 23     |

## What it means for Orion

- **Keep QuickJS-ng.** On the real screens an update costs 0.2 to 1.1 ms of JS, far inside a
  16.7 ms frame, with a 6 MiB process and under 1 MiB of JS heap. V8 needs about 45 MiB before
  it loads anything. The interpreter is about 2x slower than V8 without JIT on these bundles and
  2.5 to 5x slower on the micro set (JSON is the widest gap), which the frame budget absorbs.
- **Ship bytecode.** Compiling a 150 KB bundle takes about 18 ms; loading the same code as
  QuickJS bytecode takes 0.7 ms (180 KB). Time to first frame drops from about 19 ms to under
  2 ms on the small examples. Bytecode is tied to the QuickJS version, so the build would write
  it next to `app.js` and the runtime would fall back to source on a mismatch.
- **Big re-renders are an app problem first.** The version of `list` measured here re-rendered
  all 500 rows on every click: 41 ms per update in QuickJS-ng and 16 ms in V8 without JIT, both
  over budget. Almost all of it runs inside the click handler, where React renders synchronously.
  `orion-demo --timings` now counts that handler in the click frame (it did not at first, which
  hid this cost); the whole click there was 43 ms. `apps/list` now memoises its rows, and the same
  click costs 5.8 ms on QuickJS-ng: memoised rows or a virtual list fix it on every engine.
- **When a JIT would matter.** Only where JIT is allowed (desktop), and only for screens that
  run a lot of JS per frame (large lists rebuilt every frame, data crunching or heavy JSON in the
  UI). There V8 with JIT is about 25x faster than QuickJS-ng (1.6 ms per `list` update; 2 to 5x on the
  other examples). It would
  be an optional desktop backend behind the `orion-js` interface, not a replacement: consoles and
  phones that forbid JIT would still run an interpreter.

## Pending engines

Hermes and quickjs-oxide are not measured yet: both need third-party downloads that have not
been approved. Hermes is the most interesting one, as an interpreter built around ahead-of-time
bytecode.
