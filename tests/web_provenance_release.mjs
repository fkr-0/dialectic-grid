import assert from "node:assert/strict";
import { test } from "node:test";
import { AuditTrail, GridWorkspace, LEGACY_WEB_SCHEMA, MAX_GRID_SIDE, WEB_SCHEMA } from "../web/core.mjs";

const T0 = "2026-11-20T00:00:00.000Z";
const T1 = "2026-11-20T00:00:01.000Z";
const empty = () => ({ thesis: "", antithesis: "", synthesis: "" });

async function fixture() {
  return GridWorkspace.create({ title: "Release grid", rows: 2, columns: 2, author: "tester", timestamp: T0 });
}

test("bounded dimensions, invalid metadata, failed shrink, and no-ops preserve state and audit", async () => {
  const workspace = await fixture();
  const baseline = JSON.stringify(await workspace.exportDocument());
  for (const dimensions of [[0, 1], [1, 0], [MAX_GRID_SIDE + 1, 1], [1.5, 1], [NaN, 1], [1, Infinity]]) {
    await assert.rejects(workspace.resize(...dimensions, { author: "tester", timestamp: T1 }));
  }
  await assert.rejects(workspace.editCell(0, { ...empty(), thesis: "x" }, { author: " ", timestamp: T1 }));
  await assert.rejects(workspace.editCell(0, { ...empty(), thesis: "x" }, { author: "tester", timestamp: "invalid" }));
  await assert.rejects(workspace.editCell(99, empty()));
  assert.equal(await workspace.editCell(0, empty(), { author: "tester", timestamp: T1 }), false);
  assert.equal(await workspace.resize(2, 2, { author: "tester", timestamp: T1 }), false);
  assert.equal(JSON.stringify(await workspace.exportDocument()).replace(/"exportedAt":"[^"]+"/, '"exportedAt":"dynamic"'), baseline.replace(/"exportedAt":"[^"]+"/, '"exportedAt":"dynamic"'));
  await workspace.editCell(3, { ...empty(), synthesis: "corner" }, { author: "tester", timestamp: T1 });
  const held = workspace.snapshot();
  const count = workspace.provenance().length;
  await assert.rejects(workspace.resize(1, 1, { author: "tester", timestamp: T1 }), /cannot shrink/);
  assert.deepEqual(workspace.snapshot(), held);
  assert.equal(workspace.provenance().length, count);
});

test("exact audit change grammar excludes unsigned insertions and malformed creation", async () => {
  const workspace = await fixture();
  const original = await workspace.exportDocument();
  const mutations = [
    (doc) => { doc.provenance[0].change.unsigned = "hidden"; },
    (doc) => { doc.provenance[0].change.grid.revision = 3; },
    (doc) => { doc.provenance[0].change.grid.cells[0].thesis = "preloaded"; },
    (doc) => { doc.grid.extra = "unsigned"; },
    (doc) => { doc.grid.cells[0].extra = "unsigned"; },
    (doc) => { doc.unsigned = "hidden"; },
    (doc) => { doc.chainTip = "f".repeat(64); },
  ];
  for (const mutate of mutations) {
    const doc = structuredClone(original);
    mutate(doc);
    await assert.rejects(GridWorkspace.importDocument(doc));
    assert.deepEqual(workspace.snapshot(), original.grid);
    assert.deepEqual(workspace.provenance(), original.provenance);
  }
  const audit = new AuditTrail();
  await assert.rejects(audit.append({ timestamp: T0, author: "tester", description: "insertion", change: { kind: "admin-reset" } }), /unsupported audit change/);
  assert.equal(audit.length, 0);
});

test("Unicode edit/resize and legacy v1 round trip preserve exact provenance", async () => {
  const workspace = await fixture();
  await workspace.editCell(0, { thesis: "🧪 é 日本語", antithesis: "", synthesis: "\n" }, { author: "Ålice", timestamp: T1 });
  await workspace.resize(3, 4, { author: "Ålice", timestamp: T1 });
  const document = await workspace.exportDocument();
  assert.equal(document.schema, WEB_SCHEMA);
  const imported = await GridWorkspace.importDocument(structuredClone(document));
  assert.deepEqual(imported.snapshot(), workspace.snapshot());
  assert.equal(imported.chainTip, workspace.chainTip);
  assert.equal(imported.provenance().length, 3);
  assert.equal((await imported.exportAuditJsonl()).trim().split("\n").length, 3);
  document.schema = LEGACY_WEB_SCHEMA;
  await assert.rejects(GridWorkspace.importDocument(document), /web-v1 documents cannot contain resize/);
  const legacy = await fixture();
  await legacy.editCell(0, { ...empty(), thesis: "legacy" }, { author: "tester", timestamp: T1 });
  const v1 = await legacy.exportDocument();
  v1.schema = LEGACY_WEB_SCHEMA;
  assert.deepEqual((await GridWorkspace.importDocument(v1)).snapshot(), legacy.snapshot());
});

test("Markdown treats untrusted headings and fenced payloads as literal content", async () => {
  const workspace = await GridWorkspace.create({ title: "Title\n## Forged heading", rows: 1, columns: 1, author: "tester", timestamp: T0 });
  await workspace.editCell(0, { thesis: "## Forged cell\n| a | b |\n```js\nalert(1)\n```", antithesis: "", synthesis: "" }, { author: "tester", timestamp: T1 });
  const markdown = await workspace.exportMarkdown();
  assert.match(markdown, /^# Title \\#\\# Forged heading/m);
  assert.doesNotMatch(markdown, /^## Forged cell/m);
  assert.match(markdown, /^    ## Forged cell/m);
  assert.match(markdown, /^    ```js/m);
  assert.match(markdown, /## Provenance/);
});
