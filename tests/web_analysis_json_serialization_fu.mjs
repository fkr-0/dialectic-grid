import assert from "node:assert/strict";
import { analysisReportToJson, ANALYSIS_SCHEMA } from "../web/analysis.mjs";

const cases = [
  ["ordinary", () => ({ value: 1 }), "retained"],
  ["nested BigInt", () => ({ value: 1n }), "throws"],
  ["array BigInt", () => ({ value: [1n] }), "throws"],
  ["nested NaN", () => ({ value: NaN }), "null"],
  ["nested Infinity", () => ({ value: Infinity }), "null"],
  ["nested -Infinity", () => ({ value: -Infinity }), "null"],
  ["undefined property", () => ({ value: undefined }), "omitted"],
  ["undefined array", () => ({ value: [undefined] }), "nullArray"],
  ["symbol property", () => ({ value: Symbol("secret") }), "omitted"],
  ["symbol array", () => ({ value: [Symbol("secret")] }), "nullArray"],
  ["toJSON replacement", () => ({ value: { toJSON: () => "replacement" } }), "replacement"],
  ["toJSON throw", () => ({ value: { toJSON: () => { throw Error("trap"); } } }), "throws"],
  ["circular object", () => { const value = {}; value.self = value; return { value }; }, "throws"],
  ["circular array", () => { const value = []; value.push(value); return { value }; }, "throws"],
  ["root toJSON replacement", () => ({ toJSON: () => ({ switched: true }) }), "rootReplaced"],
  ["root toJSON undefined", () => ({ toJSON: () => undefined }), "undefinedRoot"],
];
for (const [name, build, expectation] of cases) {
  const report = { schema: ANALYSIS_SCHEMA, ...build() };
  if (expectation === "throws") {
    assert.throws(() => analysisReportToJson(report));
    console.log(name + ": THROW");
    continue;
  }
  const output = analysisReportToJson(report);
  if (expectation === "undefinedRoot") {
    assert.equal(output, "undefined\n");
    console.log(name + ": INVALID JSON TEXT");
    continue;
  }
  const parsed = JSON.parse(output);
  if (expectation === "retained") assert.equal(parsed.value, 1);
  if (expectation === "null") assert.equal(parsed.value, null);
  if (expectation === "nullArray") assert.deepEqual(parsed.value, [null]);
  if (expectation === "omitted") assert.equal(Object.hasOwn(parsed, "value"), false);
  if (expectation === "replacement") assert.equal(parsed.value, "replacement");
  if (expectation === "rootReplaced") assert.deepEqual(parsed, { switched: true });
  console.log(name + ": " + expectation.toUpperCase());
}
console.log("PASS " + cases.length + "/" + cases.length);
