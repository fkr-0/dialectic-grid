import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const originalSetTimeout = globalThis.setTimeout;
const originalClearTimeout = globalThis.clearTimeout;
const cases = [];

function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
function response() {
  return { ok: true, text: async () => JSON.stringify({ choices: [{ message: { content: "{}" } }] }) };
}
async function scenario(name, sequence, expected, clears, aborts) {
  const jobs = new Map();
  let next = 0, clearCount = 0, abortCount = 0;
  globalThis.setTimeout = (fn, ms) => {
    const id = ++next;
    jobs.set(id, { fn, ms });
    return id;
  };
  globalThis.clearTimeout = (id) => {
    clearCount++;
    jobs.delete(id);
  };
  const fetch = deferred();
  const provider = createOpenAICompatibleProvider({
    endpoint: "http://localhost:1234", model: "test", timeoutMs: 10,
    fetchImpl: (_url, options) => {
      options.signal.addEventListener("abort", () => {
        abortCount++;
        if (sequence.cooperative) {
          fetch.reject(Object.assign(new Error("aborted"), { name: "AbortError" }));
        }
      });
      return fetch.promise;
    },
  });
  try {
    const pending = provider.analyze({ snapshot: {}, localReport: { summary: "", totals: {}, cells: [] } });
    const fire = () => {
      const [id, job] = [...jobs][0] ?? [];
      assert.ok(job, name + " timer exists");
      jobs.delete(id);
      job.fn();
    };
    if (sequence.order === "resolve-microtask-first") {
      fetch.resolve(response());
      await Promise.resolve();
      await Promise.resolve();
    } else if (sequence.order === "reject-microtask-first") {
      fetch.reject(new Error("upstream"));
      await Promise.resolve();
      await Promise.resolve();
    } else if (sequence.order === "timer-first") {
      fire();
      if (!sequence.cooperative) fetch.resolve(response());
    } else if (sequence.order === "same-task-resolve-then-timer") {
      fetch.resolve(response());
      fire();
    } else if (sequence.order === "same-task-reject-then-timer") {
      fetch.reject(new Error("upstream"));
      fire();
    } else if (sequence.order === "same-task-timer-then-resolve") {
      fire();
      fetch.resolve(response());
    }
    const result = await pending.then(() => "resolved", (e) => e.message);
    assert.equal(result, expected, name);
    assert.equal(clearCount, clears, name + " clears");
    assert.equal(abortCount, aborts, name + " aborts");
    assert.equal(jobs.size, 0, name + " pending timers");
    cases.push(`PASS ${name}: ${result}; clear=${clearCount}; abort=${abortCount}; pending=0`);
  } finally {
    globalThis.setTimeout = originalSetTimeout;
    globalThis.clearTimeout = originalClearTimeout;
  }
}

await scenario("before-deadline-resolve", { order: "resolve-microtask-first" }, "resolved", 1, 0);
await scenario("before-deadline-reject", { order: "reject-microtask-first" }, "upstream", 1, 0);
await scenario("at-deadline-resolve-first-same-task", { order: "same-task-resolve-then-timer" }, "resolved", 1, 1);
await scenario("at-deadline-reject-first-same-task", { order: "same-task-reject-then-timer" }, "upstream", 1, 1);
await scenario("at-deadline-timer-first-cooperative", { order: "timer-first", cooperative: true }, "AI endpoint timed out", 1, 1);
await scenario("at-deadline-timer-first-ignored", { order: "same-task-timer-then-resolve" }, "resolved", 1, 1);
await scenario("after-deadline-ignored-abort", { order: "timer-first" }, "resolved", 1, 1);
for (const line of cases) console.log(line);
console.log(`PASS ${cases.length}/${cases.length} deterministic scenarios`);
