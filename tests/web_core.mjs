import assert from "node:assert/strict";
import { test } from "node:test";

import { GridWorkspace, LEGACY_WEB_SCHEMA, MAX_GRID_SIDE, WEB_SCHEMA } from "../web/core.mjs";

const CREATED_AT = "2026-09-11T06:00:00.000Z";
const EDITED_AT = "2026-09-11T06:01:00.000Z";

async function sampleWorkspace() {
  const workspace = await GridWorkspace.create({
    title: "Deployment dialectic",
    rows: 2,
    columns: 2,
    author: "release-agent",
    timestamp: CREATED_AT,
  });
  await workspace.editCell(
    0,
    {
      thesis: "Static hosting is enough for a local-first artifact.",
      antithesis: "Deployment still needs reproducible integrity evidence.",
      synthesis: "Ship static assets with replay-verifiable provenance and CI deployment gates.",
    },
    { author: "release-agent", timestamp: EDITED_AT },
  );
  return workspace;
}

test("grid create/edit/export/import round-trips with complete provenance replay", async () => {
  const workspace = await sampleWorkspace();
  assert.equal(await workspace.verify(), true);
  assert.equal(workspace.snapshot().revision, 1);
  assert.equal(workspace.provenance().length, 2);
  assert.match(workspace.provenance()[1].description, /edit cell 1,1/);

  const document = await workspace.exportDocument();
  assert.equal(document.schema, WEB_SCHEMA);
  assert.equal(document.chainTip.length, 64);

  const restored = await GridWorkspace.importDocument(document);
  assert.deepEqual(restored.snapshot(), workspace.snapshot());
  assert.deepEqual(restored.provenance(), workspace.provenance());
  assert.equal(await restored.verify(), true);
});

test("audit records are externally immutable copies and state tampering fails closed", async () => {
  const workspace = await sampleWorkspace();
  const exposed = workspace.provenance();
  exposed[1].description = "forged";
  assert.notEqual(workspace.provenance()[1].description, "forged");

  const stateTamper = await workspace.exportDocument();
  stateTamper.grid.cells[0].synthesis = "silently changed after audit";
  await assert.rejects(() => GridWorkspace.importDocument(stateTamper), /state does not match immutable provenance replay/);

  const auditTamper = await workspace.exportDocument();
  auditTamper.provenance[1].description = "forged description";
  await assert.rejects(() => GridWorkspace.importDocument(auditTamper), /hash mismatch/);
});

test("imports reject unauthenticated provenance fields and inconsistent chain tips", async () => {
  const workspace = await sampleWorkspace();

  const extraField = await workspace.exportDocument();
  extraField.provenance[1].unsignedNote = "not covered by the canonical record hash";
  await assert.rejects(() => GridWorkspace.importDocument(extraField), /audit record 2 fields are invalid/);

  const wrongTip = await workspace.exportDocument();
  wrongTip.chainTip = "f".repeat(64);
  await assert.rejects(() => GridWorkspace.importDocument(wrongTip), /chain tip does not match immutable provenance/);
});

test("bounded inputs reject oversized grids and no-op edits do not manufacture provenance", async () => {
  await assert.rejects(
    () => GridWorkspace.create({ title: "too wide", rows: 1, columns: MAX_GRID_SIDE + 1, author: "tester", timestamp: CREATED_AT }),
    /columns must be an integer/,
  );
  const workspace = await GridWorkspace.create({ title: "bounded", rows: 1, columns: 1, author: "tester", timestamp: CREATED_AT });
  const changed = await workspace.editCell(0, { thesis: "", antithesis: "", synthesis: "" }, { author: "tester", timestamp: EDITED_AT });
  assert.equal(changed, false);
  assert.equal(workspace.provenance().length, 1);
});

test("grid and edit validation reject destructive boundary inputs before mutation", async () => {
  for (const invalid of [
    { title: "   ", rows: 1, columns: 1, author: "tester" },
    { title: "valid", rows: 0, columns: 1, author: "tester" },
    { title: "valid", rows: 1.5, columns: 1, author: "tester" },
    { title: "valid", rows: 1, columns: MAX_GRID_SIDE + 1, author: "tester" },
    { title: "valid", rows: 1, columns: 1, author: "   " },
  ]) {
    await assert.rejects(() => GridWorkspace.create({ ...invalid, timestamp: CREATED_AT }));
  }

  const workspace = await GridWorkspace.create({ title: "preserve me", rows: 1, columns: 1, author: "tester", timestamp: CREATED_AT });
  const before = workspace.snapshot();
  await assert.rejects(
    () => workspace.editCell(0, { thesis: "new", antithesis: "", synthesis: "" }, { author: "   ", timestamp: EDITED_AT }),
    /author/,
  );
  assert.deepEqual(workspace.snapshot(), before);
  assert.equal(workspace.provenance().length, 1);
});

test("audit JSONL contains one immutable record per accepted mutation", async () => {
  const workspace = await sampleWorkspace();
  const lines = (await workspace.exportAuditJsonl()).trim().split("\n").map(JSON.parse);
  assert.equal(lines.length, 2);
  assert.equal(lines[0].change.kind, "create-grid");
  assert.equal(lines[1].change.kind, "edit-cell");
  assert.equal(lines[1].previousHash, lines[0].hash);
  assert.equal(lines[1].hash, workspace.chainTip);
});

test("every accepted cell mutation records timestamp author description and revision continuity exactly once", async () => {
  const workspace = await GridWorkspace.create({
    title: "Audit completeness",
    rows: 1,
    columns: 2,
    author: "creator",
    timestamp: CREATED_AT,
  });

  assert.equal(
    await workspace.editCell(0, { thesis: "Position A", antithesis: "", synthesis: "" }, { author: "alice", timestamp: EDITED_AT }),
    true,
  );
  assert.equal(
    await workspace.editCell(
      1,
      { thesis: "Position B", antithesis: "Counter B", synthesis: "Synthesis B" },
      { author: "bob", timestamp: "2026-09-11T06:02:00.000Z" },
    ),
    true,
  );
  assert.equal(
    await workspace.editCell(
      1,
      { thesis: "Position B", antithesis: "Counter B", synthesis: "Synthesis B" },
      { author: "ignored-noop", timestamp: "2026-09-11T06:03:00.000Z" },
    ),
    false,
  );

  const records = workspace.provenance();
  assert.equal(records.length, 3);
  assert.deepEqual(
    records.map(({ sequence, timestamp, author, description }) => ({ sequence, timestamp, author, description })),
    [
      { sequence: 1, timestamp: CREATED_AT, author: "creator", description: "create grid 1x2 'Audit completeness'" },
      { sequence: 2, timestamp: EDITED_AT, author: "alice", description: "edit cell 1,1" },
      { sequence: 3, timestamp: "2026-09-11T06:02:00.000Z", author: "bob", description: "edit cell 1,2" },
    ],
  );
  assert.equal(records[1].change.baseRevision, 0);
  assert.equal(records[1].change.revision, 1);
  assert.equal(records[2].change.baseRevision, 1);
  assert.equal(records[2].change.revision, 2);
  assert.equal(records[1].previousHash, records[0].hash);
  assert.equal(records[2].previousHash, records[1].hash);
  assert.equal(await workspace.verify(), true);
});


test("v0.4 elastic grids expand, preserve coordinates, and reject destructive shrink", async () => {
  assert.equal(MAX_GRID_SIDE, 24);
  const workspace = await GridWorkspace.create({ title: "Elastic", rows: 2, columns: 2, author: "tester", timestamp: CREATED_AT });
  await workspace.editCell(3, { thesis: "keep corner", antithesis: "", synthesis: "" }, { author: "tester", timestamp: EDITED_AT });
  assert.equal(await workspace.resize(3, 4, { author: "tester", timestamp: "2026-09-11T06:02:00.000Z" }), true);
  const expanded = workspace.snapshot();
  assert.equal(expanded.rows, 3);
  assert.equal(expanded.columns, 4);
  assert.equal(expanded.cells[1 * 4 + 1].thesis, "keep corner");
  assert.equal(workspace.provenance().at(-1).change.kind, "resize-grid");
  await assert.rejects(
    () => workspace.resize(1, 1, { author: "tester", timestamp: "2026-09-11T06:03:00.000Z" }),
    /cannot shrink grid across non-empty cells/,
  );
  assert.deepEqual(workspace.snapshot(), expanded);
  assert.equal(await workspace.verify(), true);
});

test("web-v2 resize provenance round-trips while legacy web-v1 stays readable and cannot smuggle resize records", async () => {
  const legacy = await sampleWorkspace();
  const legacyDocument = await legacy.exportDocument();
  legacyDocument.schema = LEGACY_WEB_SCHEMA;
  const importedLegacy = await GridWorkspace.importDocument(legacyDocument);
  assert.deepEqual(importedLegacy.snapshot(), legacy.snapshot());

  const resized = await GridWorkspace.create({ title: "Resize schema", rows: 1, columns: 1, author: "tester", timestamp: CREATED_AT });
  await resized.resize(2, 2, { author: "tester", timestamp: EDITED_AT });
  const v2 = await resized.exportDocument();
  assert.equal(v2.schema, WEB_SCHEMA);
  assert.deepEqual((await GridWorkspace.importDocument(v2)).snapshot(), resized.snapshot());

  v2.schema = LEGACY_WEB_SCHEMA;
  await assert.rejects(() => GridWorkspace.importDocument(v2), /web-v1 documents cannot contain resize-grid provenance/);
});

test("Markdown export is readable, bounded to populated cells, and carries provenance identity", async () => {
  const workspace = await sampleWorkspace();
  const markdown = await workspace.exportMarkdown();
  assert.match(markdown, /^# Deployment dialectic/m);
  assert.match(markdown, /- Grid: 2 × 2/);
  assert.match(markdown, /## Cell 1,1/);
  assert.match(markdown, /### Thesis/);
  assert.match(markdown, /Static hosting is enough/);
  assert.match(markdown, /## Provenance/);
  assert.match(markdown, new RegExp(workspace.chainTip));
  assert.doesNotMatch(markdown, /## Cell 1,2/);
});
