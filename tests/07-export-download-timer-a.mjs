import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import vm from "node:vm";
import test from "node:test";

// Exercise the production download function verbatim, without a DOM/browser.
// Both pinned refs are checked so future divergence cannot be hidden by fixtures.
const refs = ["25b4265", "7f07e44"];
const extract = (source) => {
  const start = source.indexOf("function download(name, text, type) {");
  const end = source.indexOf("\nfunction analysisProvider()", start);
  assert.ok(start >= 0 && end > start, "production download seam present");
  return source.slice(start, end);
};

function harness(ref, faults = {}) {
  const source = execFileSync("git", ["show", `${ref}:web/app.mjs`], { encoding: "utf8" });
  const events = [], timers = [], alive = new Set(), urls = new Set();
  let index = 0;
  const document = {
    body: { append(link) {
      events.push("append");
      if (faults.append) throw Error("append failed");
      alive.add(link);
    } },
    createElement(tag) {
      assert.equal(tag, "a");
      events.push("create");
      return {
        click() { events.push("click"); if (faults.click) throw Error("click failed"); },
        remove() { events.push("remove"); if (faults.remove) throw Error("remove failed"); alive.delete(this); },
      };
    },
  };
  const URL = {
    createObjectURL() {
      events.push("createURL");
      if (faults.createURL) throw Error("url failed");
      const url = `blob:${++index}`;
      urls.add(url);
      return url;
    },
    revokeObjectURL(url) {
      events.push(`revoke:${url}`);
      if (faults.revoke) throw Error("revoke failed");
      urls.delete(url);
    },
  };
  const window = { setTimeout(callback, delay) {
    events.push("schedule");
    if (faults.schedule) throw Error("schedule failed");
    assert.equal(delay, 0);
    timers.push(callback);
    return timers.length;
  } };
  class Blob { constructor(parts, options) { this.parts = parts; this.type = options.type; } }
  const context = vm.createContext({ document, URL, window, Blob });
  vm.runInContext(`${extract(source)}\nthis.perform = download;`, context, { filename: `${ref}/web/app.mjs` });
  return {
    perform: (...args) => context.perform(...args),
    events, timers, alive, urls,
    fire(i) { return timers[i](); },
    drain() { for (let i = 0; i < timers.length; i++) timers[i](); },
  };
}

for (const ref of refs) {
  test(`${ref}: successful export defers URL revocation until timer`, () => {
    const h = harness(ref); h.perform("report.json", "{}", "application/json");
    assert.equal(h.alive.size, 0); assert.equal(h.urls.size, 1);
    assert.equal(h.timers.length, 1); assert.deepEqual(h.events.slice(-3), ["click", "remove", "schedule"]);
    h.drain(); assert.equal(h.urls.size, 0);
  });
  test(`${ref}: multiple exports schedule independent URL callbacks`, () => {
    const h = harness(ref); h.perform("one", "1", "text/plain"); h.perform("two", "2", "text/plain");
    assert.equal(h.urls.size, 2); assert.equal(h.timers.length, 2);
    h.fire(1); assert.deepEqual([...h.urls], ["blob:1"]);
    h.fire(0); assert.equal(h.urls.size, 0);
  });
  test(`${ref}: queued callback revoke failure leaks URL but not DOM`, () => {
    const h = harness(ref, { revoke: true }); h.perform("a", "x", "text/plain");
    assert.throws(() => h.fire(0), /revoke failed/);
    assert.equal(h.urls.size, 1); assert.equal(h.alive.size, 0);
  });
  test(`${ref}: timer scheduling failure leaves URL allocated`, () => {
    const h = harness(ref, { schedule: true });
    assert.throws(() => h.perform("a", "x", "text/plain"), /schedule failed/);
    assert.equal(h.urls.size, 1); assert.equal(h.alive.size, 0); assert.equal(h.timers.length, 0);
  });
  test(`${ref}: click failure leaks inserted link and URL`, () => {
    const h = harness(ref, { click: true });
    assert.throws(() => h.perform("a", "x", "text/plain"), /click failed/);
    assert.equal(h.alive.size, 1); assert.equal(h.urls.size, 1); assert.equal(h.timers.length, 0);
  });
  test(`${ref}: remove failure retains DOM and URL`, () => {
    const h = harness(ref, { remove: true });
    assert.throws(() => h.perform("a", "x", "text/plain"), /remove failed/);
    assert.equal(h.alive.size, 1); assert.equal(h.urls.size, 1);
  });
  test(`${ref}: append failure retains URL without attached DOM`, () => {
    const h = harness(ref, { append: true });
    assert.throws(() => h.perform("a", "x", "text/plain"), /append failed/);
    assert.equal(h.alive.size, 0); assert.equal(h.urls.size, 1);
  });
  test(`${ref}: createObjectURL failure schedules nothing`, () => {
    const h = harness(ref, { createURL: true });
    assert.throws(() => h.perform("a", "x", "text/plain"), /url failed/);
    assert.equal(h.alive.size, 0); assert.equal(h.urls.size, 0); assert.equal(h.timers.length, 0);
  });
  test(`${ref}: duplicate callback invocation requests duplicate revoke`, () => {
    const h = harness(ref); h.perform("a", "x", "text/plain"); h.fire(0); h.fire(0);
    assert.equal(h.events.filter((e) => e === "revoke:blob:1").length, 2);
    assert.equal(h.urls.size, 0);
  });
}
