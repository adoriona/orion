(() => {
  const MESSAGE = "community UIs cannot run code from strings";
  const EVAL = "eval";
  const refuse = function () {
    throw new EvalError(MESSAGE);
  };
  const constructors = [
    function () {},
    function* () {},
    async function () {},
    async function* () {},
  ];
  for (const sample of constructors) {
    Object.defineProperty(Object.getPrototypeOf(sample), "constructor", { value: refuse });
  }
  refuse.prototype = Function.prototype;
  Object.defineProperty(globalThis, "Function", { value: refuse });
  Reflect.deleteProperty(globalThis, EVAL);
})();
