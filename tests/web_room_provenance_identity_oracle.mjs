import assert from "node:assert/strict";
import { test } from "node:test";

import { GridWorkspace } from "../web/core.mjs";
import { CollaborativeGrid } from "../web/multiplayer.mjs";

const T0 = "2026-11-20T00:00:00.000Z";
const T1 = "2026-11-20T00:00:01.000Z";
const T2 = "2026-11-20T00:00:02.000Z";

async function room({ rows = 1, columns = 1 } = {}) {
  const workspace = await GridWorkspace.create({
    title: "Room provenance oracle",
    rows,
    columns,
    author: "host",
    timestamp: T0,
  });
  const collaboration = await CollaborativeGrid.create({
    workspace,
    sessionId: "room-session",
    host: { actorId: "host", displayName: "Host", role: "participant" },
    localActorId: "host",
  });
  return collaboration;
}

function editOperation({ actorId, sequence = 1, clock = 2, sessionId = "room-session", index = 0, value = "remote", field = "thesis", timestamp = T1 }) {
  return {
    id: actorId + ":" + sequence,
    sessionId,
    kind: "cell-edit",
    actorId,
    sequence,
    clock,
    timestamp,
    index,
    patch: { [field]: value },
    fieldBases: { [field]: null },
    baseRevision: 0,
    turn: null,
  };
}

async function admittedRoom() {
  const host = await room();
  await host.addMember({ actorId: "bob", displayName: "Bob", role: "participant" }, { timestamp: T1 });
  await host.addMember({ actorId: "spectator", displayName: "Spectator", role: "spectator" }, { timestamp: T1 });
  return host;
}

function unchanged(collaboration, before) {
  assert.deepEqual(collaboration.workspace.snapshot(), before.grid);
  assert.deepEqual(collaboration.workspace.provenance(), before.provenance);
  assert.equal(collaboration.workspace.chainTip, before.chainTip);
}

test("actor IDs are roster labels, not authenticated identities: an admitted ID can be impersonated", async () => {
  const collaboration = await admittedRoom();
  const forged = editOperation({ actorId: "bob", value: "written by whoever knows bob's label" });

  assert.equal(await collaboration.receiveOperation(forged), true);
  assert.equal(collaboration.workspace.snapshot().cells[0].thesis, forged.patch.thesis);
  assert.equal(collaboration.operations().some((operation) => operation.id === "bob:1"), true);
  // No signature, transport-peer binding, credential, or proof-of-possession is present.
});

test("actor-ID collision is rejected in the host roster, but that does not authenticate the transport sender", async () => {
  const collaboration = await room();
  await collaboration.addMember({ actorId: "bob", displayName: "Bob", role: "participant" }, { timestamp: T1 });
  await assert.rejects(
    () => collaboration.addMember({ actorId: "bob", displayName: "Mallory", role: "participant" }, { timestamp: T2 }),
    /already bound to another participant/,
  );
  assert.equal(await collaboration.receiveOperation(editOperation({ actorId: "bob", value: "spoofed" })), true);
});

test("wrong-session operations are rejected without changing grid or audit chain", async () => {
  const collaboration = await admittedRoom();
  const before = {
    grid: collaboration.workspace.snapshot(),
    provenance: collaboration.workspace.provenance(),
    chainTip: collaboration.workspace.chainTip,
  };
  await assert.rejects(
    () => collaboration.receiveOperation(editOperation({ actorId: "bob", sessionId: "other-session" })),
    /another multiplayer session/,
  );
  unchanged(collaboration, before);
});

test("spectator mutation is rejected atomically and leaves document plus audit chain unchanged", async () => {
  const collaboration = await admittedRoom();
  const before = {
    grid: collaboration.workspace.snapshot(),
    provenance: collaboration.workspace.provenance(),
    chainTip: collaboration.workspace.chainTip,
  };
  await assert.rejects(
    () => collaboration.receiveOperation(editOperation({ actorId: "spectator", value: "unauthorized" })),
    /spectator.*attempted a mutation/,
  );
  unchanged(collaboration, before);
});

test("duplicate operation IDs are idempotently ignored even when the duplicate payload conflicts", async () => {
  const collaboration = await admittedRoom();
  const accepted = editOperation({ actorId: "bob", value: "first payload" });
  assert.equal(await collaboration.receiveOperation(accepted), true);
  const before = {
    grid: collaboration.workspace.snapshot(),
    provenance: collaboration.workspace.provenance(),
    chainTip: collaboration.workspace.chainTip,
  };
  const conflict = { ...accepted, patch: { thesis: "conflicting payload under same ID" } };
  assert.equal(await collaboration.receiveOperation(conflict), false);
  unchanged(collaboration, before);
  assert.equal(collaboration.operations().find((operation) => operation.id === accepted.id).patch.thesis, "first payload");
});

test("Lamport tie-breaking yields identical replay and SHA-256 chain for two delivery orders", async () => {
  const host = await admittedRoom();
  const baseState = host.exportState();
  const hostEdit = await host.editCell(0, { thesis: "host value", antithesis: "", synthesis: "" }, { timestamp: T1 });
  const bob = await CollaborativeGrid.fromState(baseState, { localActorId: "bob" });
  const bobEdit = await bob.editCell(0, { thesis: "bob value", antithesis: "", synthesis: "" }, { timestamp: T2 });

  assert.equal(hostEdit.clock, bobEdit.clock, "fixture should exercise actor-ID Lamport tie-break");
  const left = await CollaborativeGrid.fromState(baseState, { localActorId: "host" });
  const right = await CollaborativeGrid.fromState(baseState, { localActorId: "host" });
  await left.receiveOperation(hostEdit);
  await left.receiveOperation(bobEdit);
  await right.receiveOperation(bobEdit);
  await right.receiveOperation(hostEdit);

  assert.deepEqual(left.workspace.snapshot(), right.workspace.snapshot());
  assert.deepEqual(left.workspace.provenance(), right.workspace.provenance());
  assert.equal(left.workspace.chainTip, right.workspace.chainTip);
  assert.equal(await left.workspace.verify(), true);
  assert.equal(await right.workspace.verify(), true);
  assert.deepEqual(left.operations().map((operation) => operation.id), ["host:1", "host:2", "bob:1", "host:3"]);
});

test("invalid replay rolls back the inserted operation and preserves document and audit chain", async () => {
  const collaboration = await admittedRoom();
  const before = {
    grid: collaboration.workspace.snapshot(),
    provenance: collaboration.workspace.provenance(),
    chainTip: collaboration.workspace.chainTip,
  };
  const invalid = editOperation({ actorId: "unknown", value: "must roll back" });
  await assert.rejects(() => collaboration.receiveOperation(invalid), /is not admitted/);
  unchanged(collaboration, before);
  assert.equal(collaboration.operations().some((operation) => operation.id === invalid.id), false);
});

test("stale reconnect snapshots are internally replay-valid but carry no freshness or epoch proof", async () => {
  const collaboration = await admittedRoom();
  const staleState = collaboration.exportState();
  const current = await CollaborativeGrid.fromState(staleState, { localActorId: "host" });
  await current.receiveOperation(editOperation({ actorId: "bob", value: "newer state" }));
  const reconnectedFromOldState = await CollaborativeGrid.fromState(staleState, { localActorId: "host" });

  assert.equal(current.workspace.snapshot().revision, 1);
  assert.equal(reconnectedFromOldState.workspace.snapshot().revision, 0);
  assert.equal(await reconnectedFromOldState.workspace.verify(), true);
  // A valid old state is not distinguishable from the newest state without an epoch/head handshake.
});

test("room topology is not locked: the exposed GridWorkspace can resize outside operation history", async () => {
  const collaboration = await room();
  assert.equal(typeof collaboration.workspace.resize, "function");
  await collaboration.workspace.resize(1, 2, { author: "host", timestamp: T1 });

  assert.deepEqual(
    { rows: collaboration.workspace.snapshot().rows, columns: collaboration.workspace.snapshot().columns },
    { rows: 1, columns: 2 },
  );
  const reconstructed = await CollaborativeGrid.fromState(collaboration.exportState(), { localActorId: "host" });
  assert.deepEqual(
    { rows: reconstructed.workspace.snapshot().rows, columns: reconstructed.workspace.snapshot().columns },
    { rows: 1, columns: 1 },
  );
});

test("imported base documents remain replay-verified before a room can be reconstructed", async () => {
  const collaboration = await room();
  const state = collaboration.exportState();
  state.baseDocument.grid.cells[0].thesis = "tampered base";
  await assert.rejects(
    () => CollaborativeGrid.fromState(state, { localActorId: "host" }),
    /state does not match immutable provenance replay/,
  );
});
