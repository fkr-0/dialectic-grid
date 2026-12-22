import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "Listener lifetime", cells: [] };
const localReport = { summary: "", totals: {}, cells: [] };
const payload = JSON.stringify({ choices: [{ message: { content: JSON.stringify({ summary: "ok" }) } }] });
const response = { ok: true, text: async () => payload };
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((res, rej) => { resolve = res; reject = rej; });
  return { promise, resolve, reject };
};
let failures = 0;
async function scenario(name, mode) {
  const pending = deferred();
  let signal, active = 0, attached = 0, detached = 0, abortEvents = 0;
  const listenerIdentities = new Set();
  let transportHeld = true;
  const transport = (_url, options) => {
    signal = options.signal;
    const originalAdd = signal.addEventListener.bind(signal);
    const originalRemove = signal.removeEventListener.bind(signal);
    signal.addEventListener = (type, listener, opts) => {
      if (type === "abort" && !listenerIdentities.has(listener)) {
        listenerIdentities.add(listener); attached++; active++;
      }
      return originalAdd(type, listener, opts);
    };
    signal.removeEventListener = (type, listener, opts) => {
      if (type === "abort" && listenerIdentities.delete(listener)) { detached++; active--; }
      return originalRemove(type, listener, opts);
    };
    const listener = () => {
      abortEvents++;
      if (mode === "cooperative") {
        signal.removeEventListener("abort", listener);
        transportHeld = false;
        pending.reject(Object.assign(new Error("transport aborted"), { name: "AbortError" }));
      }
      if (mode === "cleanup") {
        signal.removeEventListener("abort", listener);
        transportHeld = false;
      }
    };
    signal.addEventListener("abort", listener);
    return pending.promise;
  };
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://example.invalid", model: "test", timeoutMs: 12, fetchImpl: transport,
  });
  let settled = false, outcome = "pending";
  const run = provider.analyze({ snapshot, localReport }).then(
    () => { settled = true; outcome = "resolved"; },
    (e) => { settled = true; outcome = e.message; },
  );
  if (mode === "early") {
    pending.resolve(response);
    await run;
    assert.equal(signal.aborted, false);
    assert.equal(outcome, "resolved");
    assert.equal(active, 1); // Transport still owns registered listener.
    signal.removeEventListener("abort", () => {}); // Different identity cannot detach.
    assert.equal(active, 1);
    transportHeld = false; // Releasing promise owner is not listener detachment.
  } else {
    await delay(30);
    assert.equal(signal.aborted, true);
    if (mode === "cooperative") {
      await run;
      assert.equal(outcome, "AI endpoint timed out");
      assert.equal(active, 0);
    } else if (mode === "cleanup") {
      assert.equal(settled, false);
      assert.equal(active, 0);
      pending.resolve(response);
      await run;
      assert.equal(outcome, "resolved");
    } else {
      assert.equal(settled, false);
      assert.equal(active, 1);
      pending.resolve(response);
      await run;
      assert.equal(outcome, "resolved");
      assert.equal(active, 1);
    }
  }
  // Counters express observed registration state, never GC or heap reachability.
  assert.equal(attached - detached, active);
  console.log(`PASS ${name} outcome=${outcome} add=${attached} remove=${detached} active=${active} abort=${abortEvents} transportHeld=${transportHeld}`);
}
for (const [name, mode] of [
  ["early-success-transport-listener", "early"],
  ["abort-cooperative-detach", "cooperative"],
  ["abort-ignored-retain-pending", "ignored"],
  ["abort-detach-but-pending", "cleanup"],
]) {
  try { await scenario(name, mode); } catch (error) {
    failures++;
    console.error(`FAIL ${name}: ${error.stack}`);
  }
}
assert.equal(failures, 0);
console.log("TOTAL 4 passed; zero failed");
