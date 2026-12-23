import assert from "node:assert/strict";
import { test } from "node:test";
import { dispatch, document, type OrionElement, takeOps } from "../src/index.ts";

const ops = (): unknown[][] => JSON.parse(takeOps() ?? "[]");

test("empty text stays out of the core until it gets text", () => {
  const list = document.createElement("div");
  const start = document.createTextNode("");
  const end = document.createTextNode("");
  list.appendChild(start);
  list.appendChild(end);
  ops();
  const item = list.insertBefore(document.createElement("span"), end);
  assert.deepEqual(ops(), [
    ["c", item.id, "span"],
    ["i", list.id, item.id, null],
  ]);
  start.data = "first";
  assert.deepEqual(ops(), [
    ["t", start.id, "first"],
    ["i", list.id, start.id, item.id],
  ]);
  list.removeChild(end);
  assert.deepEqual(ops(), []);
});

test("nodes know their document and can remove themselves", () => {
  const parent = document.createElement("div");
  const child = parent.appendChild(document.createElementNS(null, "span"));
  assert.equal(child.ownerDocument, document);
  child.remove();
  assert.equal(parent.firstChild, null);
});

test("listeners run with the current element as this", () => {
  const button = document.createElement("button");
  let calls = 0;
  button.addEventListener("click", function (this: OrionElement) {
    assert.equal(this, button);
    calls++;
  });
  document.root.appendChild(button);
  dispatch(button.id, "click", 0, 0);
  assert.equal(calls, 1);
  document.root.removeChild(button);
});

test("an input event carries the typed value without echoing it back", () => {
  const field = document.root.appendChild(document.createElement("input"));
  field.value = "An";
  ops();
  let seen = "";
  field.addEventListener("input", (event) => {
    seen = (event.target as OrionElement).value;
  });
  dispatch(field.id, "input", 0, 0, "Ana");
  assert.equal(seen, "Ana");
  field.value = "Ana";
  assert.deepEqual(ops(), [], "the core already holds the value");
  field.value = "Bo";
  assert.deepEqual(ops(), [["a", field.id, "value", "Bo"]]);
  field.remove();
  ops();
});

test("the pointer entering an element does not bubble", () => {
  const box = document.createElement("div");
  const label = document.createElement("span");
  box.appendChild(label);
  const heard: string[] = [];
  box.addEventListener("pointerenter", () => heard.push("box"));
  label.addEventListener("pointerenter", () => heard.push("label"));
  assert.equal(dispatch(label.id, "pointerenter", 0, 0), true);
  assert.deepEqual(heard, ["label"]);
  box.remove();
  ops();
});

test("a dispatch answers whether a listener heard the event", () => {
  const box = document.createElement("div");
  const label = document.createElement("span");
  box.appendChild(label);
  assert.equal(dispatch(label.id, "click", 0, 0), false);
  box.addEventListener("click", () => {});
  assert.equal(dispatch(label.id, "click", 0, 0), true);
  assert.equal(dispatch(label.id, "cancel", 0, 0), false);
  box.remove();
  ops();
});
