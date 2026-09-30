import assert from "node:assert/strict";
import { test } from "node:test";

import { GridWorkspace, LEGACY_WEB_SCHEMA, MAX_GRID_SIDE, WEB_SCHEMA } from "../web/core.mjs";
import {
  ANALYSIS_SCHEMA,
  analyzeGrid,
  analysisReportToJson,
  analysisReportToMarkdown,
  assessEvidence,
  createOpenAICompatibleProvider,
  detectFallacies,
} from "../web/analysis.mjs";
import {
  CollaborativeGrid,
  MultiplayerController,
  PeerJsRoomTransport,
  RELAY_SCHEMA,
  WebSocketRoomTransport,
} from "../web/multiplayer.mjs";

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


test("argument analysis flags unsupported structure and possible fallacies without treating signals as truth", async () => {
  const snapshot = {
    title: "Transit debate",
    rows: 1,
    columns: 2,
    revision: 3,
    cells: [
      {
        thesis: "Everyone knows either we ban cars immediately or cities will inevitably collapse.",
        antithesis: "",
        synthesis: "",
      },
      {
        thesis: "A 2025 survey reported 68% support with n = 1200; source https://example.test/report [1].",
        antithesis: "The survey may not represent commuters outside the sampled districts.",
        synthesis: "Use the survey as bounded evidence, then test the policy against district-level mobility data.",
      },
    ],
  };

  const report = await analyzeGrid(snapshot, { now: () => "2026-09-30T13:00:00.000Z" });
  assert.equal(report.schema, ANALYSIS_SCHEMA);
  assert.equal(report.engine.mode, "local");
  assert.equal(report.generatedAt, "2026-09-30T13:00:00.000Z");
  assert.equal(report.grid.populatedCells, 2);
  assert.ok(report.totals.unsupportedClaims >= 1);
  assert.ok(report.totals.possibleFallacies >= 1);
  assert.ok(report.cells[0].structure.findings.some((finding) => finding.code === "missing-antithesis"));
  assert.ok(report.cells[0].fallacies.some((finding) => finding.code === "false-dilemma"));
  assert.ok(report.cells[0].fallacies.some((finding) => finding.code === "bandwagon"));
  assert.ok(report.cells[0].counterarguments.length >= 1);
  assert.ok(report.cells[0].strengtheningSuggestions.some((value) => /counter-position/i.test(value)));
  assert.ok(report.cells[0].strengtheningSuggestions.some((value) => /synthesis/i.test(value)));
  assert.ok(report.cells.every((cell) => cell.strength.score >= 0 && cell.strength.score <= 100));
  assert.match(report.cells[0].strength.note, /not a truth rating/i);
  assert.ok(report.cells[1].layers.thesis.evidence.score > report.cells[0].layers.thesis.evidence.score);

  const json = JSON.parse(analysisReportToJson(report));
  assert.equal(json.schema, ANALYSIS_SCHEMA);
  const markdown = analysisReportToMarkdown(report);
  assert.match(markdown, /^# Argument analysis — Transit debate/m);
  assert.match(markdown, /## Cell 1,1/);
  assert.match(markdown, /### Possible fallacies/);
  assert.match(markdown, /### Strengthening moves/);
  assert.match(markdown, /heuristic analysis aids, not truth judgments/i);
});

test("evidence assessment rewards traceable detail over vague authority claims", () => {
  const vague = assessEvidence("Experts say this policy is clearly better.");
  const concrete = assessEvidence("According to the 2025 report [2], 61% of n = 840 participants reported the outcome: https://example.test/data");
  assert.ok(concrete.score > vague.score);
  assert.equal(vague.quality, "none");
  assert.ok(concrete.signals.includes("verifiable URL"));
  assert.ok(vague.cautions.some((value) => /vague/i.test(value)));
});

test("fallacy detection exposes explainable possible-pattern records", () => {
  const findings = detectFallacies("Your opponent is an idiot, so prove me wrong.");
  assert.ok(findings.some((finding) => finding.code === "ad-hominem"));
  assert.ok(findings.some((finding) => finding.code === "burden-of-proof"));
  for (const finding of findings) {
    assert.match(finding.name, /^Possible /);
    assert.ok(finding.confidence > 0 && finding.confidence <= 1);
    assert.ok(finding.explanation.length > 20);
  }
});

test("OpenAI-compatible semantic provider supplements rather than replaces local analysis", async () => {
  let request = null;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://model.invalid/v1",
    model: "argument-model",
    apiKey: "test-secret",
    fetchImpl: async (url, options) => {
      request = { url, options };
      return {
        ok: true,
        async json() {
          return {
            choices: [{
              message: {
                content: JSON.stringify({
                  summary: "Semantic review found a hidden assumption.",
                  unsupportedClaims: [{ cell: "1,1", note: "The sample-to-population inference needs support." }],
                  fallacies: [],
                  counterarguments: ["Test whether the conclusion survives a narrower population."],
                  evidenceAssessment: [{ cell: "1,1", quality: "mixed" }],
                  strengtheningSuggestions: ["State the population boundary explicitly."],
                }),
              },
            }],
          };
        },
      };
    },
  });

  const snapshot = {
    title: "Provider test",
    rows: 1,
    columns: 1,
    revision: 1,
    cells: [{
      thesis: "Most residents support the plan.",
      antithesis: "The available sample may exclude non-respondents.",
      synthesis: "Treat support as provisional until a representative survey is available.",
    }],
  };
  const report = await analyzeGrid(snapshot, { provider, now: () => "2026-09-30T13:05:00.000Z" });

  assert.equal(report.engine.mode, "hybrid-api");
  assert.equal(report.semanticProvider.summary, "Semantic review found a hidden assumption.");
  assert.ok(report.cells[0].structure.unsupportedClaims.length >= 1);
  assert.equal(request.url, "https://model.invalid/v1/chat/completions");
  assert.equal(request.options.method, "POST");
  assert.equal(request.options.headers.authorization, "Bearer test-secret");
  const body = JSON.parse(request.options.body);
  assert.equal(body.model, "argument-model");
  assert.equal(body.response_format.type, "json_object");
});

const MP_BASE_AT = "2026-09-30T10:00:00.000Z";
const MP_JOIN_AT = "2026-09-30T10:01:00.000Z";
const MP_EDIT_A_AT = "2026-09-30T10:02:00.000Z";
const MP_EDIT_B_AT = "2026-09-30T10:03:00.000Z";

async function multiplayerBase(title = "Multiplayer test") {
  return GridWorkspace.create({ title, rows: 1, columns: 1, author: "seed", timestamp: MP_BASE_AT });
}

async function pairedCollaborations({ mode = "freeform", bobRole = "participant" } = {}) {
  const workspace = await multiplayerBase();
  const alice = await CollaborativeGrid.create({
    workspace,
    sessionId: "room_test",
    host: { actorId: "alice", displayName: "Alice", role: "participant" },
    localActorId: "alice",
    mode,
  });
  await alice.addMember(
    { actorId: "bob", displayName: "Bob", role: bobRole },
    { timestamp: MP_JOIN_AT },
  );
  const bob = await CollaborativeGrid.fromState(alice.exportState(), { localActorId: "bob" });
  return { alice, bob };
}

test("multiplayer replicas converge when independent field edits arrive in opposite order", async () => {
  const { alice, bob } = await pairedCollaborations();
  const aliceOperation = await alice.editCell(
    0,
    { thesis: "Opening proposition", antithesis: "", synthesis: "" },
    { timestamp: MP_EDIT_A_AT },
  );
  const bobOperation = await bob.editCell(
    0,
    { thesis: "", antithesis: "Independent counterpoint", synthesis: "" },
    { timestamp: MP_EDIT_B_AT },
  );

  assert.equal(await alice.receiveOperation(bobOperation), true);
  assert.equal(await bob.receiveOperation(aliceOperation), true);
  assert.deepEqual(alice.workspace.snapshot(), bob.workspace.snapshot());
  assert.deepEqual(alice.workspace.provenance(), bob.workspace.provenance());
  assert.equal(alice.workspace.snapshot().cells[0].thesis, "Opening proposition");
  assert.equal(alice.workspace.snapshot().cells[0].antithesis, "Independent counterpoint");
  assert.equal(alice.conflicts().length, 0);
  assert.equal(await alice.workspace.verify(), true);
});

test("simultaneous same-field edits converge deterministically and remain visible in conflict history", async () => {
  const { alice, bob } = await pairedCollaborations();
  const aliceOperation = await alice.editCell(
    0,
    { thesis: "Alice version", antithesis: "", synthesis: "" },
    { timestamp: MP_EDIT_A_AT },
  );
  const bobOperation = await bob.editCell(
    0,
    { thesis: "Bob version", antithesis: "", synthesis: "" },
    { timestamp: MP_EDIT_B_AT },
  );

  await bob.receiveOperation(aliceOperation);
  await alice.receiveOperation(bobOperation);

  assert.deepEqual(alice.workspace.snapshot(), bob.workspace.snapshot());
  assert.deepEqual(alice.workspace.provenance(), bob.workspace.provenance());
  assert.equal(alice.workspace.snapshot().cells[0].thesis, "Bob version");
  assert.deepEqual(alice.conflicts(), bob.conflicts());
  assert.equal(alice.conflicts().length, 1);
  assert.equal(alice.conflicts()[0].losingOperation, aliceOperation.id);
  assert.equal(alice.conflicts()[0].winningOperation, bobOperation.id);
  assert.equal(alice.workspace.provenance().filter((record) => record.change?.kind === "edit-cell").length, 2);
});

test("spectators receive shared state but cannot create cell mutation operations", async () => {
  const { alice, bob: spectator } = await pairedCollaborations({ bobRole: "spectator" });
  assert.equal(spectator.members().find((member) => member.actorId === "bob").role, "spectator");
  await assert.rejects(
    () => spectator.editCell(0, { thesis: "forbidden", antithesis: "", synthesis: "" }, { timestamp: MP_EDIT_B_AT }),
    /spectators are read-only/,
  );
  assert.equal(spectator.workspace.snapshot().revision, 0);
  assert.equal(alice.workspace.snapshot().revision, 0);
});

test("turn-based debate enforces participant and thesis-antithesis-synthesis progression", async () => {
  const { alice, bob } = await pairedCollaborations({ mode: "turn-based" });
  assert.deepEqual(alice.turnInfo(), {
    mode: "turn-based",
    ordinal: 0,
    phase: "thesis",
    actorId: "alice",
    displayName: "Alice",
    order: ["alice", "bob"],
  });

  const thesis = await alice.editCell(
    0,
    { thesis: "Thesis", antithesis: "", synthesis: "" },
    { timestamp: MP_EDIT_A_AT },
  );
  await bob.receiveOperation(thesis);
  assert.equal(bob.turnInfo().actorId, "bob");
  assert.equal(bob.turnInfo().phase, "antithesis");

  await assert.rejects(
    () => alice.editCell(0, { thesis: "Thesis", antithesis: "out of turn", synthesis: "" }, { timestamp: MP_EDIT_B_AT }),
    /Bob's turn/,
  );

  const antithesis = await bob.editCell(
    0,
    { thesis: "Thesis", antithesis: "Counter", synthesis: "" },
    { timestamp: MP_EDIT_B_AT },
  );
  await alice.receiveOperation(antithesis);
  assert.equal(alice.turnInfo().actorId, "alice");
  assert.equal(alice.turnInfo().phase, "synthesis");
  assert.equal(alice.turnInfo().ordinal, 2);
  assert.deepEqual(alice.workspace.snapshot(), bob.workspace.snapshot());
});

class FakeWebSocket {
  static instances = [];

  constructor(url) {
    this.url = url;
    this.readyState = 0;
    this.sent = [];
    this.listeners = new Map();
    FakeWebSocket.instances.push(this);
  }

  addEventListener(name, listener) {
    if (!this.listeners.has(name)) this.listeners.set(name, []);
    this.listeners.get(name).push(listener);
  }

  emit(name, event = {}) {
    for (const listener of this.listeners.get(name) ?? []) listener(event);
  }

  send(value) {
    this.sent.push(value);
  }

  close() {
    this.readyState = 3;
    this.emit("close");
  }
}

test("WebSocket transport joins a room, frames outbound payloads, and ignores self echoes", async () => {
  const received = [];
  const transport = new WebSocketRoomTransport({
    url: "wss://relay.invalid/ws",
    roomId: "room_ws",
    actorId: "alice",
    WebSocketImpl: FakeWebSocket,
  });
  transport.onMessage((payload) => received.push(payload));

  const connecting = transport.connect();
  const socket = FakeWebSocket.instances.at(-1);
  socket.readyState = 1;
  socket.emit("open");
  await connecting;

  assert.deepEqual(JSON.parse(socket.sent[0]), {
    schema: RELAY_SCHEMA,
    kind: "join",
    roomId: "room_ws",
    actorId: "alice",
  });

  transport.send({ type: "operation", operation: { id: "alice:1" } });
  assert.deepEqual(JSON.parse(socket.sent[1]).payload, { type: "operation", operation: { id: "alice:1" } });
  assert.throws(
    () => transport.send({ type: "oversize", text: "é".repeat(140000) }),
    /exceeds 262144 bytes/,
  );

  socket.emit("message", {
    data: JSON.stringify({
      schema: RELAY_SCHEMA,
      kind: "message",
      roomId: "room_ws",
      actorId: "bob",
      payload: { type: "presence", participant: { actorId: "bob" } },
    }),
  });
  socket.emit("message", {
    data: JSON.stringify({
      schema: RELAY_SCHEMA,
      kind: "message",
      roomId: "room_ws",
      actorId: "alice",
      payload: { type: "should-not-loop" },
    }),
  });
  assert.equal(received.length, 1);
  assert.equal(received[0].type, "presence");
});

class FakeEmitter {
  constructor() {
    this.listeners = new Map();
  }

  on(name, listener) {
    if (!this.listeners.has(name)) this.listeners.set(name, []);
    this.listeners.get(name).push(listener);
  }

  emit(name, value) {
    for (const listener of this.listeners.get(name) ?? []) listener(value);
  }
}

class FakeDataConnection extends FakeEmitter {
  constructor() {
    super();
    this.open = false;
    this.other = null;
  }

  send(payload) {
    const copied = JSON.parse(JSON.stringify(payload));
    queueMicrotask(() => this.other.emit("data", copied));
  }

  close() {
    this.open = false;
    this.emit("close");
    if (this.other?.open) {
      this.other.open = false;
      this.other.emit("close");
    }
  }
}

class FakePeer extends FakeEmitter {
  static peers = new Map();
  static nextId = 1;

  constructor(id) {
    super();
    this.id = id ?? `client-${FakePeer.nextId++}`;
    FakePeer.peers.set(this.id, this);
    queueMicrotask(() => this.emit("open", this.id));
  }

  connect(targetId) {
    const remote = FakePeer.peers.get(targetId);
    if (!remote) {
      queueMicrotask(() => this.emit("error", new Error("peer unavailable")));
      return new FakeDataConnection();
    }
    const local = new FakeDataConnection();
    const incoming = new FakeDataConnection();
    local.other = incoming;
    incoming.other = local;
    queueMicrotask(() => {
      remote.emit("connection", incoming);
      local.open = true;
      incoming.open = true;
      local.emit("open");
      incoming.emit("open");
    });
    return local;
  }

  destroy() {
    FakePeer.peers.delete(this.id);
  }
}

async function waitForControllers(...controllers) {
  for (let attempt = 0; attempt < 30; attempt += 1) {
    if (controllers.every((controller) => controller.ready)) return;
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  throw new Error("controllers did not synchronize");
}

test("PeerJS controller fan-out converges a host and two joiners", async () => {
  FakePeer.peers.clear();
  const workspace = await multiplayerBase("Three-peer room");
  const hostParticipant = { actorId: "alice", displayName: "Alice", role: "participant" };
  const hostCollaboration = await CollaborativeGrid.create({
    workspace,
    sessionId: "room_three",
    host: hostParticipant,
    localActorId: "alice",
  });

  const host = new MultiplayerController({
    collaboration: hostCollaboration,
    localParticipant: hostParticipant,
    transport: new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_three", actorId: "alice", host: true }),
    isHost: true,
  });
  const bob = new MultiplayerController({
    localParticipant: { actorId: "bob", displayName: "Bob", role: "participant" },
    transport: new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_three", actorId: "bob" }),
  });
  const charlie = new MultiplayerController({
    localParticipant: { actorId: "charlie", displayName: "Charlie", role: "participant" },
    transport: new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_three", actorId: "charlie" }),
  });

  await host.connect();
  await bob.connect();
  await waitForControllers(bob);
  await charlie.connect();
  await waitForControllers(bob, charlie);

  const bobValues = { thesis: "Three peers converge", antithesis: "", synthesis: "" };
  await bob.submitCellEdit(0, bobValues, { timestamp: MP_EDIT_A_AT });
  await new Promise((resolve) => setTimeout(resolve, 0));
  await new Promise((resolve) => setTimeout(resolve, 0));

  assert.deepEqual(host.collaboration.workspace.snapshot(), bob.collaboration.workspace.snapshot());
  assert.deepEqual(host.collaboration.workspace.snapshot(), charlie.collaboration.workspace.snapshot());
  assert.equal(host.collaboration.workspace.snapshot().cells[0].thesis, "Three peers converge");
  assert.deepEqual(
    host.collaboration.members().map((member) => member.actorId).sort(),
    ["alice", "bob", "charlie"],
  );

  bob.disconnect();
  charlie.disconnect();
  host.disconnect();
});

test("PeerJS host loss clears joiner connection state and blocks further edits", async () => {
  FakePeer.peers.clear();
  const workspace = await multiplayerBase("Disconnect room");
  const hostParticipant = { actorId: "alice", displayName: "Alice", role: "participant" };
  const host = new MultiplayerController({
    collaboration: await CollaborativeGrid.create({
      workspace,
      sessionId: "room_disconnect",
      host: hostParticipant,
      localActorId: "alice",
    }),
    localParticipant: hostParticipant,
    transport: new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_disconnect", actorId: "alice", host: true }),
    isHost: true,
  });
  const join = new MultiplayerController({
    localParticipant: { actorId: "bob", displayName: "Bob", role: "participant" },
    transport: new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_disconnect", actorId: "bob" }),
  });

  await host.connect();
  await join.connect();
  await waitForControllers(join);
  const before = join.collaboration.workspace.snapshot();

  host.disconnect();
  await new Promise((resolve) => setTimeout(resolve, 0));

  assert.equal(join.connected, false);
  assert.equal(join.ready, false);
  await assert.rejects(
    () => join.submitCellEdit(0, { thesis: "must not mutate", antithesis: "", synthesis: "" }, { timestamp: MP_EDIT_A_AT }),
    /not synchronized/,
  );
  assert.deepEqual(join.collaboration.workspace.snapshot(), before);
  join.disconnect();
});

test("WebSocket close clears host controller connection state", async () => {
  FakeWebSocket.instances.length = 0;
  const workspace = await multiplayerBase("WebSocket disconnect room");
  const participant = { actorId: "alice", displayName: "Alice", role: "participant" };
  const transport = new WebSocketRoomTransport({
    url: "wss://relay.invalid/ws",
    roomId: "room_ws_disconnect",
    actorId: "alice",
    WebSocketImpl: FakeWebSocket,
  });
  const controller = new MultiplayerController({
    collaboration: await CollaborativeGrid.create({
      workspace,
      sessionId: "room_ws_disconnect",
      host: participant,
      localActorId: "alice",
    }),
    localParticipant: participant,
    transport,
    isHost: true,
  });

  const connecting = controller.connect();
  const socket = FakeWebSocket.instances.at(-1);
  socket.readyState = 1;
  socket.emit("open");
  await connecting;
  assert.equal(controller.connected, true);
  assert.equal(controller.ready, true);

  socket.readyState = 3;
  socket.emit("close");
  assert.equal(controller.connected, false);
  assert.equal(controller.ready, false);
});

test("failed send rolls back a locally staged collaborative edit", async () => {
  const workspace = await multiplayerBase("Rollback room");
  const participant = { actorId: "alice", displayName: "Alice", role: "participant" };
  class FailingTransport {
    onMessage(handler) { this.messageHandler = handler; }
    onStatus(handler) { this.statusHandler = handler; }
    async connect() { this.statusHandler("connected"); }
    send(payload) {
      if (payload?.type === "operation") throw new Error("simulated transport failure");
    }
    close() { this.statusHandler("disconnected"); }
  }
  const controller = new MultiplayerController({
    collaboration: await CollaborativeGrid.create({
      workspace,
      sessionId: "room_rollback",
      host: participant,
      localActorId: "alice",
    }),
    localParticipant: participant,
    transport: new FailingTransport(),
    isHost: true,
  });
  await controller.connect();
  const before = controller.collaboration.workspace.snapshot();

  await assert.rejects(
    () => controller.submitCellEdit(0, { thesis: "transient local edit", antithesis: "", synthesis: "" }, { timestamp: MP_EDIT_A_AT }),
    /simulated transport failure/,
  );
  assert.equal(controller.connected, false);
  assert.equal(controller.ready, false);
  assert.deepEqual(controller.collaboration.workspace.snapshot(), before);
});

test("PeerJS transport provides a host/join P2P data path without changing collaboration semantics", async () => {
  FakePeer.peers.clear();
  const hostMessages = [];
  const joinMessages = [];
  const host = new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_peer", actorId: "alice", host: true });
  const join = new PeerJsRoomTransport({ PeerCtor: FakePeer, roomId: "room_peer", actorId: "bob", host: false });
  host.onMessage((payload) => hostMessages.push(payload));
  join.onMessage((payload) => joinMessages.push(payload));

  await host.connect();
  await join.connect();
  assert.throws(
    () => join.send({ type: "oversize", text: "é".repeat(140000) }),
    /PeerJS message exceeds 262144 bytes/,
  );
  join.send({ type: "join-request", participant: { actorId: "bob" } });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(hostMessages, [{ type: "join-request", participant: { actorId: "bob" } }]);

  host.send({ type: "state", targetActorId: "bob" });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(joinMessages, [{ type: "state", targetActorId: "bob" }]);

  join.close();
  host.close();
});
