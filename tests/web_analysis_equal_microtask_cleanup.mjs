import assert from "node:assert/strict";
import { test } from "node:test";

import { createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = Object.freeze({
  title: "equal-tick scheduler probe",
  rows: 1,
  columns: 1,
  revision: 0,
  cells: [{ thesis: "A bounded claim.", antithesis: "A counterclaim.", synthesis: "A testable synthesis." }],
});
const localReport = Object.freeze({ summary: "local baseline", totals: {}, cells: [] });
const validPayload = {
  choices: [{ message: { content: JSON.stringify({
    summary: "transport completed",
    unsupportedClaims: [],
    fallacies: [],
    counterarguments: [],
    evidenceAssessment: [],
    strengtheningSuggestions: [],
  }) } }],
};
const response = () => ({
  ok: true,
  status: 200,
  text: async () => JSON.stringify(validPayload),
});

function fakeClock() {
  const originalSetTimeout = globalThis.setTimeout;
  const originalClearTimeout = globalThis.clearTimeout;
  let nextId = 0;
  const timers = new Map();
  globalThis.setTimeout = (callback, delay, ...args) => {
    const id = ++nextId;
    timers.set(id, { callback, delay, args });
    return id;
  };
  globalThis.clearTimeout = (id) => timers.delete(id);
  return {
    timers,
    fire(id = timers.keys().next().value) {
      const timer = timers.get(id);
      assert.ok(timer, "expected a scheduled timer");
      timers.delete(id);
      timer.callback(...timer.args);
    },
    restore() {
      globalThis.setTimeout = originalSetTimeout;
      globalThis.clearTimeout = originalClearTimeout;
    },
  };
}

function makeProvider(fetchImpl) {
  return createOpenAICompatibleProvider({
    endpoint: "https://example.invalid/v1",
    model: "test-model",
    fetchImpl,
    timeoutMs: 10,
  });
}

function attachAbort(signal, reject, onDisposed) {
  const onAbort = () => {
    signal.removeEventListener("abort", onAbort);
    onDisposed();
    const error = new Error("synthetic transport observed abort");
    error.name = "AbortError";
    reject(error);
  };
  if (signal.aborted) {
    onAbort();
    return () => {};
  }
  signal.addEventListener("abort", onAbort);
  return () => {
    signal.removeEventListener("abort", onAbort);
    onDisposed();
  };
}

test("10ms timer-first wins before a queued transport microtask and disposes its abort listener", async () => {
  const clock = fakeClock();
  let disposed = false;
  let receivedSignal;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return new Promise((resolve, reject) => {
        attachAbort(options.signal, reject, () => { disposed = true; });
        queueMicrotask(() => resolve(response()));
      });
    });
    const pending = provider.analyze({ snapshot, localReport });
    assert.deepEqual([...clock.timers.values()].map(({ delay }) => delay), [10]);
    clock.fire();
    await assert.rejects(pending, /AI endpoint timed out/);
    assert.equal(receivedSignal.aborted, true);
    assert.equal(disposed, true);
    assert.equal(clock.timers.size, 0, "finally must clear the fired timer");
  } finally {
    clock.restore();
  }
});

test("already-fulfilled transport promise wins even when its continuation has not run at the equal tick", async () => {
  const clock = fakeClock();
  let receivedSignal;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return Promise.resolve(response());
    });
    const pending = provider.analyze({ snapshot, localReport });
    assert.equal(clock.timers.size, 1);
    // The transport promise is settled before this same-turn timer callback.
    clock.fire();
    const result = await pending;
    assert.equal(result.summary, "transport completed");
    assert.equal(receivedSignal.aborted, true, "the timer did fire, but cannot replace an already-settled promise");
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

test("queueMicrotask settlement precedes the timer when resolve is called first in the same task", async () => {
  const clock = fakeClock();
  let receivedSignal;
  let disposed = false;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return new Promise((resolve, reject) => {
        const dispose = attachAbort(options.signal, reject, () => { disposed = true; });
        queueMicrotask(() => {
          dispose();
          resolve(response());
          // Equal-tick abort runs after Promise resolution but before await continuation.
          clock.fire();
        });
      });
    });
    const result = await provider.analyze({ snapshot, localReport });
    assert.equal(result.summary, "transport completed");
    assert.equal(receivedSignal.aborted, true);
    assert.equal(disposed, true);
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

test("synchronous thenable assimilation observes a timer that fired before its then job", async () => {
  const clock = fakeClock();
  let receivedSignal;
  let disposed = false;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return {
        then(resolve, reject) {
          attachAbort(options.signal, reject, () => { disposed = true; });
          if (options.signal.aborted) {
            const error = new Error("already aborted before thenable assimilation");
            error.name = "AbortError";
            reject(error);
          } else {
            resolve(response());
          }
        },
      };
    });
    const pending = provider.analyze({ snapshot, localReport });
    clock.fire();
    await assert.rejects(pending, /AI endpoint timed out/);
    assert.equal(receivedSignal.aborted, true);
    assert.equal(disposed, true);
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

test("nested Promise chains can settle first and retain transport-first precedence", async () => {
  const clock = fakeClock();
  let receivedSignal;
  let disposed = false;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return new Promise((resolve, reject) => {
        const dispose = attachAbort(options.signal, reject, () => { disposed = true; });
        queueMicrotask(() => {
          Promise.resolve()
            .then(() => Promise.resolve().then(() => {
              dispose();
              resolve(response());
              clock.fire();
            }));
        });
      });
    });
    const result = await provider.analyze({ snapshot, localReport });
    assert.equal(result.summary, "transport completed");
    assert.equal(receivedSignal.aborted, true);
    assert.equal(disposed, true);
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

test("timer cleanup occurs for a non-abort transport rejection", async () => {
  const clock = fakeClock();
  try {
    const provider = makeProvider(async () => {
      throw new Error("synthetic transport failure");
    });
    const pending = provider.analyze({ snapshot, localReport });
    await assert.rejects(pending, /synthetic transport failure/);
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

test("late transport rejection after timeout is observed without an unhandled rejection", async () => {
  const clock = fakeClock();
  const unhandled = [];
  const onUnhandled = (reason) => unhandled.push(reason);
  process.on("unhandledRejection", onUnhandled);
  try {
    const provider = makeProvider((_url, options) => new Promise((resolve, reject) => {
      attachAbort(options.signal, reject, () => {});
      queueMicrotask(() => reject(new Error("late transport failure")));
    }));
    const pending = provider.analyze({ snapshot, localReport });
    clock.fire();
    await assert.rejects(pending, /AI endpoint timed out/);
    await new Promise((resolve) => setImmediate(resolve));
    assert.deepEqual(unhandled, []);
    assert.equal(clock.timers.size, 0);
  } finally {
    process.removeListener("unhandledRejection", onUnhandled);
    clock.restore();
  }
});

test("transport-first success leaves no timer or signal listener behind", async () => {
  const clock = fakeClock();
  let listenerCount = 0;
  let receivedSignal;
  try {
    const provider = makeProvider((_url, options) => {
      receivedSignal = options.signal;
      return new Promise((resolve, reject) => {
        const dispose = attachAbort(options.signal, reject, () => { listenerCount = 0; });
        listenerCount = 1;
        dispose();
        resolve(response());
      });
    });
    const result = await provider.analyze({ snapshot, localReport });
    assert.equal(result.summary, "transport completed");
    assert.equal(listenerCount, 0);
    assert.equal(receivedSignal.aborted, false);
    assert.equal(clock.timers.size, 0);
  } finally {
    clock.restore();
  }
});

