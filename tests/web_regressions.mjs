import assert from "node:assert/strict";
import { test } from "node:test";

import { analyzeGrid, createOpenAICompatibleProvider } from "../web/analysis.mjs";
import { GridWorkspace } from "../web/core.mjs";
import { CollaborativeGrid, MultiplayerController } from "../web/multiplayer.mjs";

const cell = (thesis) => ({ thesis, antithesis: "", synthesis: "" });
const blankGrid = (rows = 1, columns = 2) => GridWorkspace.create({ rows, columns, author: "tester" });

test("concurrent edits get distinct revisions and keep a verifiable chain", async () => {
  const grid = await blankGrid();
  await Promise.all([grid.editCell(0, cell("A")), grid.editCell(1, cell("B"))]);
  assert.equal(grid.snapshot().revision, 2);
  assert.deepEqual(grid.snapshot().cells.map((item) => item.thesis), ["A", "B"]);
  assert.equal(await grid.verify(), true);
});

test("an edit made while a resize is pending is not lost", async () => {
  const grid = await blankGrid();
  await Promise.all([grid.resize(1, 3), grid.editCell(0, cell("A"))]);
  assert.equal(grid.snapshot().columns, 3);
  assert.equal(grid.snapshot().cells[0].thesis, "A");
  assert.equal(await grid.verify(), true);
});

test("export requested during an edit sees a consistent document", async () => {
  const grid = await blankGrid();
  const [, document] = await Promise.all([grid.editCell(0, cell("A")), grid.exportDocument()]);
  assert.equal(document.grid.revision, 1);
  await GridWorkspace.importDocument(document);
});

test("overlapping multiplayer edits are both kept", async () => {
  const session = await CollaborativeGrid.create({
    workspace: await blankGrid(), sessionId: "room-regression",
    host: { actorId: "host", displayName: "Host", role: "participant" },
  });
  await Promise.all([session.editCell(0, cell("A")), session.editCell(1, cell("B"))]);
  assert.deepEqual(session.workspace.snapshot().cells.map((item) => item.thesis), ["A", "B"]);
});

const input = { snapshot: { title: "t", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } };
const provider = (fetchImpl) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "m", fetchImpl, timeoutMs: 20,
});

test("a transport that ignores AbortSignal cannot outlive the deadline", { timeout: 2000 }, async () => {
  await assert.rejects(provider(() => new Promise(() => {})).analyze(input), /timed out/);
});

test("an oversized body is cancelled instead of buffered to the end", async () => {
  let pulls = 0;
  let cancelled = false;
  const body = new ReadableStream({
    pull(controller) {
      pulls += 1;
      if (pulls > 100) controller.close();
      else controller.enqueue(new Uint8Array(65536).fill(32));
    },
    cancel() { cancelled = true; },
  });
  await assert.rejects(provider(async () => new Response(body)).analyze(input), /too large/);
  assert.equal(cancelled, true);
  assert.ok(pulls < 10, "stopped after " + pulls + " chunks");
});

test("the response limit counts bytes, not UTF-16 units", async () => {
  const oversized = JSON.stringify({ choices: [{ message: { content: "{}" } }], padding: "é".repeat(140000) });
  await assert.rejects(provider(async () => ({ ok: true, text: async () => oversized })).analyze(input), /too large/);
});

test("an oversized HTTP error body still yields a truncated diagnostic", async () => {
  const response = new Response("unavailable " + "x".repeat(1024 * 1024), { status: 503 });
  await assert.rejects(provider(async () => response).analyze(input), /HTTP 503: unavailable x/);
});

test("a provider timeout is reported as a timeout", async () => {
  const workspace = await blankGrid();
  const report = await analyzeGrid(workspace.snapshot(), { provider: provider(() => new Promise(() => {})) });
  assert.match(report.providerError, /\(timeout\)/);
});

test("an operation that arrives while a guest is still syncing is not dropped", async () => {
  const member = (actorId) => ({ actorId, displayName: actorId, role: "participant" });
  const host = await CollaborativeGrid.create({ workspace: await blankGrid(), sessionId: "room-ordering", host: member("host") });
  await host.addMember(member("guest"));
  const state = host.exportState();
  const operation = await host.editCell(0, cell("sent right after the state"));

  let deliver;
  const controller = new MultiplayerController({
    localParticipant: member("guest"),
    transport: {
      onMessage(handler) { deliver = handler; },
      onStatus(handler) { this.status = handler; },
      async connect() { this.status("connected"); },
      send() {},
      close() {},
    },
  });
  await controller.connect();
  deliver({ type: "state", targetActorId: "guest", state });
  deliver({ type: "operation", operation });
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.equal(controller.collaboration.workspace.snapshot().cells[0].thesis, "sent right after the state");
});
