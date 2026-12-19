{
  const g = globalThis;
  const bridge = {
    log: "__orionLog",
    setNow: "__orionSetNow",
    runTimer: "__orionRunTimer",
    runFrame: "__orionRunFrame",
  };
  const log = g[bridge.log];
  // oxlint-disable-next-line unicorn/consistent-function-scoping -- the prelude runs as a script, the outer scope is global
  const format = (args) =>
    args
      .map((a) => {
        if (typeof a === "string") return a;
        if (a instanceof Error) return `${a.name}: ${a.message}\n${a.stack ?? ""}`;
        try {
          return JSON.stringify(a);
        } catch {
          return String(a);
        }
      })
      .join(" ");
  g.console = {
    log: (...a) => log(1, format(a)),
    info: (...a) => log(1, format(a)),
    debug: (...a) => log(0, format(a)),
    warn: (...a) => log(2, format(a)),
    error: (...a) => log(3, format(a)),
  };

  let now = 0;
  g.performance = { now: () => now };

  let nextId = 1;
  const timers = new Map();
  const schedule = (fn, delay, args, repeat) => {
    const id = nextId++;
    const ms = Math.max(0, Number(delay) || 0);
    timers.set(id, { fn, args, due: now + ms, ms, repeat, seq: id });
    return id;
  };
  g.setTimeout = (fn, delay, ...args) => schedule(fn, delay, args, false);
  g.setInterval = (fn, delay, ...args) => schedule(fn, delay, args, true);
  g.clearTimeout = g.clearInterval = (id) => void timers.delete(id);
  g.queueMicrotask = (fn) => void Promise.resolve().then(fn);

  let frameCallbacks = new Map();
  g.requestAnimationFrame = (fn) => {
    const id = nextId++;
    frameCallbacks.set(id, fn);
    return id;
  };
  g.cancelAnimationFrame = (id) => void frameCallbacks.delete(id);

  g[bridge.setNow] = (ms) => {
    now = ms;
  };

  // Runs the earliest due timer, if any. The host drains microtasks between calls.
  g[bridge.runTimer] = () => {
    let best;
    for (const [id, t] of timers) {
      if (
        t.due <= now &&
        (!best || t.due < best[1].due || (t.due === best[1].due && t.seq < best[1].seq))
      ) {
        best = [id, t];
      }
    }
    if (!best) return false;
    const [id, t] = best;
    if (t.repeat) {
      t.due = now + Math.max(1, t.ms);
      t.seq = nextId++;
    } else {
      timers.delete(id);
    }
    t.fn(...t.args);
    return true;
  };

  g[bridge.runFrame] = () => {
    const callbacks = frameCallbacks;
    frameCallbacks = new Map();
    for (const fn of callbacks.values()) fn(now);
  };
}
