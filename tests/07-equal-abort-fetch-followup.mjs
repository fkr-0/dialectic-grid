import test from "node:test";
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const moduleUrl = pathToFileURL(resolve(process.cwd(), "web/analysis.mjs")).href;
const { createOpenAICompatibleProvider } = await import(moduleUrl);
const snapshot = {
  title: "Fetch abort provenance probe",
  rows: 1,
  columns: 1,
  revision: 0,
  cells: [{ thesis: "Claim", antithesis: "", synthesis: "" }],
};
const localReport = { summary: "probe", totals: {}, cells: [] };

function tuple(error) {
  return {
    name: error?.name ?? null,
    message: error?.message ?? null,
    code: error?.code === undefined ? null : error.code,
  };
}

function emitObservation(name, innerError, signalAbortedAtRejection, outerError) {
  process.stdout.write("FETCH_OBSERVATION " + JSON.stringify({
    name,
    transportOrFetchError: innerError ? tuple(innerError) : null,
    signalAbortedAtRejection,
    providerError: tuple(outerError),
  }) + "\n");
}

async function invoke(fetchImpl, timeoutMs) {
  const provider = createOpenAICompatibleProvider({
    endpoint: "http://127.0.0.1/v1",
    model: "abort-provenance-test",
    timeoutMs,
    fetchImpl,
  });
  return provider.analyze({ snapshot, localReport });
}

test("transport AbortError rejects before the deadline and is rewritten", async () => {
  let seenSignal;
  let fetchError;
  let signalAbortedAtRejection;
  const transportError = Object.assign(new Error("transport-origin cancellation"), {
    name: "AbortError",
    code: "ETRANSPORT_CANCEL",
  });

  await assert.rejects(
    invoke((_url, options) => {
      seenSignal = options.signal;
      return Promise.reject(transportError).catch((error) => {
        fetchError = error;
        signalAbortedAtRejection = options.signal.aborted;
        throw error;
      });
    }, 80),
    (error) => {
      emitObservation("transport-abort-before-deadline", fetchError, signalAbortedAtRejection, error);
      assert.deepEqual(tuple(error), {
        name: "Error",
        message: "AI endpoint timed out",
        code: null,
      });
      return true;
    },
  );

  assert.equal(signalAbortedAtRejection, false);
  assert.equal(seenSignal.aborted, false);
});

test("actual AbortController deadline callback aborts the pending fetch", async () => {
  let fetchError;
  let signalAbortedAtRejection;
  await assert.rejects(
    invoke((_url, options) => new Promise((_resolve, reject) => {
      const { signal } = options;
      signal.addEventListener("abort", () => {
        fetchError = Object.assign(new Error("deadline-triggered fetch abort"), {
          name: "AbortError",
          code: "ETIMEDOUT",
        });
        signalAbortedAtRejection = signal.aborted;
        reject(fetchError);
      }, { once: true });
    }), 25),
    (error) => {
      emitObservation("timer-triggered-abort", fetchError, signalAbortedAtRejection, error);
      assert.deepEqual(tuple(error), {
        name: "Error",
        message: "AI endpoint timed out",
        code: null,
      });
      return true;
    },
  );

  assert.deepEqual(tuple(fetchError), {
    name: "AbortError",
    message: "deadline-triggered fetch abort",
    code: "ETIMEDOUT",
  });
  assert.equal(signalAbortedAtRejection, true);
});

test("non-AbortError transport rejection is preserved", async () => {
  let fetchError;
  let signalAbortedAtRejection;
  const transportError = Object.assign(new TypeError("underlying socket reset"), {
    code: "ECONNRESET",
  });

  await assert.rejects(
    invoke((_url, options) => Promise.reject(transportError).catch((error) => {
      fetchError = error;
      signalAbortedAtRejection = options.signal.aborted;
      throw error;
    }), 80),
    (error) => {
      emitObservation("non-abort-transport-rejection", fetchError, signalAbortedAtRejection, error);
      assert.deepEqual(tuple(error), {
        name: "TypeError",
        message: "underlying socket reset",
        code: "ECONNRESET",
      });
      return true;
    },
  );
  assert.equal(signalAbortedAtRejection, false);
});

test("transport AbortError does not cause the deadline signal to fire later", async () => {
  let seenSignal;
  let fetchError;
  let signalAbortedAtRejection;
  const transportError = Object.assign(new Error("cancelled by transport"), {
    name: "AbortError",
    code: "ECANCELLED",
  });

  let providerError;
  await assert.rejects(invoke((_url, options) => {
    seenSignal = options.signal;
    return Promise.reject(transportError).catch((error) => {
      fetchError = error;
      signalAbortedAtRejection = options.signal.aborted;
      throw error;
    });
  }, 20), (error) => {
    providerError = error;
    return true;
  });

  await delay(45);
  emitObservation("transport-abort-does-not-fire-deadline", fetchError, signalAbortedAtRejection, providerError);
  assert.deepEqual(tuple(providerError), {
    name: "Error",
    message: "AI endpoint timed out",
    code: null,
  });
  assert.equal(signalAbortedAtRejection, false);
  assert.equal(seenSignal.aborted, false);
});
