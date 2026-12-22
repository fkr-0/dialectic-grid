import { GridWorkspace, MAX_CELL_TEXT } from "./core.mjs";

export const MULTIPLAYER_SCHEMA = "dialectic-grid/multiplayer-v1";
export const RELAY_SCHEMA = "dialectic-grid/relay-v1";
export const PEERJS_CDN = "https://unpkg.com/peerjs@1.5.5/dist/peerjs.min.js";
export const TURN_PHASES = Object.freeze(["thesis", "antithesis", "synthesis"]);

const CELL_FIELDS = TURN_PHASES;
const MAX_OPERATIONS = 5000;
const MAX_MESSAGE_BYTES = 262144;
const MAX_ID_LENGTH = 64;
const MAX_DISPLAY_LENGTH = 64;
const ACTOR_PATTERN = /^[A-Za-z0-9_-]+$/;

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}

function utf8ByteLength(value) {
  const text = String(value);
  if (typeof TextEncoder === "function") return new TextEncoder().encode(text).byteLength;
  let bytes = 0;
  for (const character of text) {
    const codePoint = character.codePointAt(0);
    bytes += codePoint <= 0x7f ? 1 : codePoint <= 0x7ff ? 2 : codePoint <= 0xffff ? 3 : 4;
  }
  return bytes;
}

function assertMessageSize(value, label = "multiplayer message") {
  let encoded;
  try {
    encoded = typeof value === "string" ? value : JSON.stringify(value);
  } catch {
    throw new Error(label + " is not serializable");
  }
  if (utf8ByteLength(encoded) > MAX_MESSAGE_BYTES) {
    throw new Error(label + " exceeds " + MAX_MESSAGE_BYTES + " bytes");
  }
  return encoded;
}

function assertObject(value, label) {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error(label + " is invalid");
}

function assertText(value, label, { max = MAX_CELL_TEXT, allowEmpty = false } = {}) {
  if (typeof value !== "string") throw new Error(label + " must be text");
  if (!allowEmpty && value.trim() === "") throw new Error(label + " is required");
  if (value.length > max) throw new Error(label + " exceeds " + max + " characters");
  if (value.includes("\0")) throw new Error(label + " contains a forbidden NUL character");
}

function assertId(value, label) {
  assertText(value, label, { max: MAX_ID_LENGTH });
  if (!ACTOR_PATTERN.test(value)) throw new Error(label + " must use ASCII letters, digits, '-' or '_'");
}

function normalizeRole(role) {
  if (role !== "participant" && role !== "spectator") throw new Error("participant role must be participant or spectator");
  return role;
}

function normalizeMode(mode) {
  if (mode !== "freeform" && mode !== "turn-based") throw new Error("debate mode must be freeform or turn-based");
  return mode;
}

function normalizeParticipant(raw) {
  assertObject(raw, "participant");
  assertId(raw.actorId, "participant actor id");
  assertText(raw.displayName, "participant display name", { max: MAX_DISPLAY_LENGTH });
  return {
    actorId: raw.actorId,
    displayName: raw.displayName.trim(),
    role: normalizeRole(raw.role),
  };
}

function normalizeRoomId(value) {
  assertId(value, "room id");
  return value;
}

function normalizePatch(raw) {
  assertObject(raw, "cell patch");
  const patch = {};
  for (const field of Object.keys(raw)) {
    if (!CELL_FIELDS.includes(field)) throw new Error("cell patch contains unsupported field '" + field + "'");
    assertText(raw[field], "cell " + field, { allowEmpty: true });
    patch[field] = raw[field];
  }
  if (!Object.keys(patch).length) throw new Error("cell patch must change at least one field");
  return patch;
}

function compareText(a, b) {
  return a < b ? -1 : a > b ? 1 : 0;
}

export function compareOperations(a, b) {
  if (a.clock !== b.clock) return a.clock - b.clock;
  const actor = compareText(a.actorId, b.actorId);
  if (actor) return actor;
  if (a.sequence !== b.sequence) return a.sequence - b.sequence;
  return compareText(a.id, b.id);
}

function operationStamp(operation) {
  return operation.id;
}

function fieldKey(index, field) {
  return String(index) + ":" + field;
}

function normalizeTurn(raw) {
  if (raw == null) return null;
  assertObject(raw, "turn metadata");
  if (!Number.isInteger(raw.ordinal) || raw.ordinal < 0) throw new Error("turn ordinal is invalid");
  if (!TURN_PHASES.includes(raw.phase)) throw new Error("turn phase is invalid");
  assertId(raw.actorId, "turn actor id");
  return { ordinal: raw.ordinal, phase: raw.phase, actorId: raw.actorId };
}

function normalizeOperation(raw, sessionId) {
  assertObject(raw, "multiplayer operation");
  assertId(raw.actorId, "operation actor id");
  assertId(raw.sessionId, "operation session id");
  if (raw.sessionId !== sessionId) throw new Error("operation belongs to another multiplayer session");
  if (!Number.isInteger(raw.sequence) || raw.sequence < 1) throw new Error("operation sequence is invalid");
  if (!Number.isInteger(raw.clock) || raw.clock < 1) throw new Error("operation Lamport clock is invalid");
  assertText(raw.timestamp, "operation timestamp", { max: 64 });
  if (Number.isNaN(Date.parse(raw.timestamp))) throw new Error("operation timestamp must be ISO-8601 compatible");
  const expectedId = raw.actorId + ":" + raw.sequence;
  if (raw.id !== expectedId) throw new Error("operation id does not match actor/sequence");

  if (raw.kind === "member-join") {
    return {
      id: expectedId,
      sessionId,
      kind: "member-join",
      actorId: raw.actorId,
      sequence: raw.sequence,
      clock: raw.clock,
      timestamp: raw.timestamp,
      member: normalizeParticipant(raw.member),
    };
  }

  if (raw.kind === "cell-edit") {
    if (!Number.isInteger(raw.index) || raw.index < 0) throw new Error("cell edit index is invalid");
    if (!Number.isInteger(raw.baseRevision) || raw.baseRevision < 0) throw new Error("cell edit base revision is invalid");
    const patch = normalizePatch(raw.patch);
    assertObject(raw.fieldBases, "cell edit field bases");
    const patchFields = Object.keys(patch).sort();
    const baseFields = Object.keys(raw.fieldBases).sort();
    if (JSON.stringify(patchFields) !== JSON.stringify(baseFields)) throw new Error("cell edit field bases do not match patch fields");
    const fieldBases = {};
    for (const field of patchFields) {
      const value = raw.fieldBases[field];
      if (value !== null && typeof value !== "string") throw new Error("cell edit field base is invalid");
      fieldBases[field] = value;
    }
    return {
      id: expectedId,
      sessionId,
      kind: "cell-edit",
      actorId: raw.actorId,
      sequence: raw.sequence,
      clock: raw.clock,
      timestamp: raw.timestamp,
      index: raw.index,
      patch,
      fieldBases,
      baseRevision: raw.baseRevision,
      turn: normalizeTurn(raw.turn),
    };
  }

  throw new Error("unsupported multiplayer operation kind '" + String(raw.kind) + "'");
}

function randomBytes(length) {
  const bytes = new Uint8Array(length);
  if (globalThis.crypto?.getRandomValues) return globalThis.crypto.getRandomValues(bytes);
  for (let index = 0; index < bytes.length; index += 1) bytes[index] = Math.floor(Math.random() * 256);
  return bytes;
}

function hex(bytes) {
  return Array.from(bytes, (value) => value.toString(16).padStart(2, "0")).join("");
}

function slug(value, fallback) {
  const normalized = String(value ?? "").toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 24);
  return normalized || fallback;
}

export function createActorId(displayName = "participant") {
  return slug(displayName, "participant") + "-" + hex(randomBytes(4));
}

export function createRoomId() {
  return "room-" + hex(randomBytes(4));
}

function initialTurn() {
  return { ordinal: 0, cursor: 0, phaseIndex: 0, order: [] };
}

export class CollaborativeGrid {
  #sessionId;
  #mode;
  #host;
  #localActorId;
  #baseDocument;
  #operations = new Map();
  #workspace;
  #members = new Map();
  #fieldStamps = new Map();
  #conflicts = [];
  #turn = initialTurn();
  #clock = 0;
  #sequence = 0;

  constructor({ sessionId, mode, host, localActorId, baseDocument }) {
    this.#sessionId = normalizeRoomId(sessionId);
    this.#mode = normalizeMode(mode);
    this.#host = normalizeParticipant(host);
    if (this.#host.role !== "participant") throw new Error("session host must be a participant");
    assertId(localActorId, "local actor id");
    this.#localActorId = localActorId;
    assertObject(baseDocument, "base grid document");
    this.#baseDocument = clone(baseDocument);
  }

  static async create({ workspace, sessionId, host, localActorId = host.actorId, mode = "freeform" }) {
    if (!(workspace instanceof GridWorkspace)) throw new Error("multiplayer requires a GridWorkspace");
    const collaboration = new CollaborativeGrid({
      sessionId,
      mode,
      host,
      localActorId,
      baseDocument: await workspace.exportDocument(),
    });
    await collaboration.#rebuild();
    return collaboration;
  }

  static async fromState(state, { localActorId }) {
    assertObject(state, "multiplayer state");
    if (state.schema !== MULTIPLAYER_SCHEMA) throw new Error("unsupported multiplayer state schema");
    if (!Array.isArray(state.operations)) throw new Error("multiplayer operations must be an array");
    if (state.operations.length > MAX_OPERATIONS) throw new Error("multiplayer operation history exceeds " + MAX_OPERATIONS);
    const collaboration = new CollaborativeGrid({
      sessionId: state.sessionId,
      mode: state.mode,
      host: state.host,
      localActorId,
      baseDocument: state.baseDocument,
    });
    for (const raw of state.operations) {
      const operation = normalizeOperation(raw, collaboration.#sessionId);
      if (collaboration.#operations.has(operation.id)) throw new Error("duplicate operation id in multiplayer state");
      collaboration.#operations.set(operation.id, operation);
      collaboration.#clock = Math.max(collaboration.#clock, operation.clock);
      if (operation.actorId === localActorId) collaboration.#sequence = Math.max(collaboration.#sequence, operation.sequence);
    }
    await collaboration.#rebuild();
    return collaboration;
  }

  get sessionId() {
    return this.#sessionId;
  }

  get mode() {
    return this.#mode;
  }

  get localActorId() {
    return this.#localActorId;
  }

  get workspace() {
    return this.#workspace;
  }

  members() {
    return Array.from(this.#members.values(), clone);
  }

  conflicts() {
    return clone(this.#conflicts);
  }

  operations() {
    return Array.from(this.#operations.values(), clone).sort(compareOperations);
  }

  turnInfo() {
    if (this.#mode === "freeform") return { mode: "freeform", ordinal: this.#turn.ordinal, order: clone(this.#turn.order) };
    const actorId = this.#turn.order.length ? this.#turn.order[this.#turn.cursor % this.#turn.order.length] : null;
    const member = actorId ? this.#members.get(actorId) : null;
    return {
      mode: "turn-based",
      ordinal: this.#turn.ordinal,
      phase: TURN_PHASES[this.#turn.phaseIndex],
      actorId,
      displayName: member?.displayName ?? null,
      order: clone(this.#turn.order),
    };
  }

  exportState() {
    return {
      schema: MULTIPLAYER_SCHEMA,
      sessionId: this.#sessionId,
      mode: this.#mode,
      host: clone(this.#host),
      baseDocument: clone(this.#baseDocument),
      operations: this.operations(),
    };
  }

  #nextBase(kind, timestamp = new Date().toISOString()) {
    this.#sequence += 1;
    this.#clock += 1;
    return {
      id: this.#localActorId + ":" + this.#sequence,
      sessionId: this.#sessionId,
      kind,
      actorId: this.#localActorId,
      sequence: this.#sequence,
      clock: this.#clock,
      timestamp,
    };
  }

  async addMember(member, { timestamp } = {}) {
    if (this.#localActorId !== this.#host.actorId) throw new Error("only the session host can admit members");
    const normalized = normalizeParticipant(member);
    const existing = this.#members.get(normalized.actorId);
    if (existing) {
      if (JSON.stringify(existing) !== JSON.stringify(normalized)) throw new Error("actor id is already bound to another participant");
      return null;
    }
    const operation = { ...this.#nextBase("member-join", timestamp), member: normalized };
    await this.#acceptLocal(operation);
    return clone(operation);
  }

  async editCell(index, values, { timestamp } = {}) {
    const member = this.#members.get(this.#localActorId);
    if (!member) throw new Error("local actor is not admitted to this multiplayer session");
    if (member.role === "spectator") throw new Error("spectators are read-only");
    if (!Number.isInteger(index) || index < 0 || index >= this.#workspace.snapshot().cells.length) throw new Error("cell index is outside the grid");
    assertObject(values, "cell values");
    const current = this.#workspace.snapshot().cells[index];
    const patch = {};
    const fieldBases = {};
    for (const field of CELL_FIELDS) {
      assertText(values[field], "cell " + field, { allowEmpty: true });
      if (values[field] !== current[field]) {
        patch[field] = values[field];
        fieldBases[field] = this.#fieldStamps.get(fieldKey(index, field)) ?? null;
      }
    }
    if (!Object.keys(patch).length) return null;

    let turn = null;
    if (this.#mode === "turn-based") {
      const info = this.turnInfo();
      if (info.actorId !== this.#localActorId) throw new Error("it is " + (info.displayName ?? info.actorId ?? "another participant") + "'s turn");
      const fields = Object.keys(patch);
      if (fields.length !== 1 || fields[0] !== info.phase) {
        throw new Error("turn " + info.ordinal + " accepts only the " + info.phase + " field");
      }
      turn = { ordinal: info.ordinal, phase: info.phase, actorId: this.#localActorId };
    }

    const operation = {
      ...this.#nextBase("cell-edit", timestamp),
      index,
      patch,
      fieldBases,
      baseRevision: this.#workspace.snapshot().revision,
      turn,
    };
    await this.#acceptLocal(operation);
    return clone(operation);
  }

  async receiveOperation(raw) {
    const operation = normalizeOperation(raw, this.#sessionId);
    if (this.#operations.has(operation.id)) {
      this.#clock = Math.max(this.#clock, operation.clock);
      return false;
    }
    if (this.#operations.size >= MAX_OPERATIONS) throw new Error("multiplayer operation history exceeds " + MAX_OPERATIONS);
    this.#operations.set(operation.id, operation);
    try {
      await this.#rebuild();
    } catch (error) {
      this.#operations.delete(operation.id);
      await this.#rebuild();
      throw error;
    }
    this.#clock = Math.max(this.#clock, operation.clock);
    if (operation.actorId === this.#localActorId) this.#sequence = Math.max(this.#sequence, operation.sequence);
    return true;
  }

  async #acceptLocal(raw) {
    const operation = normalizeOperation(raw, this.#sessionId);
    if (this.#operations.size >= MAX_OPERATIONS) throw new Error("multiplayer operation history exceeds " + MAX_OPERATIONS);
    this.#operations.set(operation.id, operation);
    try {
      await this.#rebuild();
    } catch (error) {
      this.#operations.delete(operation.id);
      await this.#rebuild();
      throw error;
    }
  }

  async #rebuild() {
    const workspace = await GridWorkspace.importDocument(clone(this.#baseDocument));
    const members = new Map([[this.#host.actorId, clone(this.#host)]]);
    const fieldStamps = new Map();
    const conflicts = [];
    const turn = initialTurn();
    turn.order = [this.#host.actorId];

    for (const operation of Array.from(this.#operations.values()).sort(compareOperations)) {
      if (operation.kind === "member-join") {
        if (operation.actorId !== this.#host.actorId) throw new Error("only the host may issue member-join operations");
        if (members.has(operation.member.actorId)) throw new Error("participant '" + operation.member.actorId + "' was admitted more than once");
        members.set(operation.member.actorId, clone(operation.member));
        if (operation.member.role === "participant") turn.order.push(operation.member.actorId);
        continue;
      }

      const member = members.get(operation.actorId);
      if (!member) throw new Error("operation actor '" + operation.actorId + "' is not admitted");
      if (member.role !== "participant") throw new Error("spectator '" + operation.actorId + "' attempted a mutation");
      const snapshot = workspace.snapshot();
      if (operation.index >= snapshot.cells.length) throw new Error("operation cell index is outside the grid");

      const patchFields = Object.keys(operation.patch);
      if (this.#mode === "turn-based") {
        if (!turn.order.length) throw new Error("turn-based session has no participants");
        const expectedActor = turn.order[turn.cursor % turn.order.length];
        const expectedPhase = TURN_PHASES[turn.phaseIndex];
        const expectedTurn = { ordinal: turn.ordinal, phase: expectedPhase, actorId: expectedActor };
        if (JSON.stringify(operation.turn) !== JSON.stringify(expectedTurn)) {
          throw new Error("operation '" + operation.id + "' violates turn order");
        }
        if (patchFields.length !== 1 || patchFields[0] !== expectedPhase) {
          throw new Error("turn-based operation '" + operation.id + "' must edit only " + expectedPhase);
        }
      } else if (operation.turn !== null) {
        throw new Error("freeform operation must not carry turn metadata");
      }

      const before = snapshot.cells[operation.index];
      const after = { ...before };
      for (const field of patchFields) {
        const key = fieldKey(operation.index, field);
        const currentStamp = fieldStamps.get(key) ?? null;
        const expectedBase = operation.fieldBases[field];
        if (expectedBase !== currentStamp && before[field] !== operation.patch[field]) {
          conflicts.push({
            index: operation.index,
            field,
            losingOperation: currentStamp,
            winningOperation: operationStamp(operation),
            losingValue: before[field],
            winningValue: operation.patch[field],
          });
        }
        after[field] = operation.patch[field];
        fieldStamps.set(key, operationStamp(operation));
      }
      await workspace.editCell(operation.index, after, { author: member.displayName, timestamp: operation.timestamp });

      if (this.#mode === "turn-based") {
        turn.ordinal += 1;
        turn.phaseIndex = (turn.phaseIndex + 1) % TURN_PHASES.length;
        turn.cursor = (turn.cursor + 1) % turn.order.length;
      }
    }

    this.#workspace = workspace;
    this.#members = members;
    this.#fieldStamps = fieldStamps;
    this.#conflicts = conflicts;
    this.#turn = turn;
  }
}

function attachListener(target, event, listener) {
  if (typeof target.addEventListener === "function") {
    target.addEventListener(event, listener);
    return;
  }
  if (typeof target.on === "function") {
    target.on(event, listener);
    return;
  }
  target["on" + event] = listener;
}

export class WebSocketRoomTransport {
  #url;
  #roomId;
  #actorId;
  #WebSocketImpl;
  #socket = null;
  #messageHandler = () => {};
  #statusHandler = () => {};

  constructor({ url, roomId, actorId, WebSocketImpl = globalThis.WebSocket }) {
    assertText(url, "WebSocket relay URL", { max: 2048 });
    this.#url = url;
    this.#roomId = normalizeRoomId(roomId);
    assertId(actorId, "transport actor id");
    this.#actorId = actorId;
    if (typeof WebSocketImpl !== "function") throw new Error("WebSocket is unavailable in this runtime");
    this.#WebSocketImpl = WebSocketImpl;
  }

  onMessage(handler) {
    this.#messageHandler = handler;
  }

  onStatus(handler) {
    this.#statusHandler = handler;
  }

  async connect() {
    if (this.#socket) return;
    const socket = new this.#WebSocketImpl(this.#url);
    this.#socket = socket;
    await new Promise((resolve, reject) => {
      attachListener(socket, "open", () => {
        this.#statusHandler("connected");
        socket.send(JSON.stringify({ schema: RELAY_SCHEMA, kind: "join", roomId: this.#roomId, actorId: this.#actorId }));
        resolve();
      });
      attachListener(socket, "error", () => reject(new Error("WebSocket relay connection failed")));
      attachListener(socket, "close", () => this.#statusHandler("disconnected"));
      attachListener(socket, "message", (event) => {
        try {
          const text = typeof event.data === "string" ? event.data : String(event.data);
          assertMessageSize(text, "WebSocket message");
          const frame = JSON.parse(text);
          if (frame?.schema !== RELAY_SCHEMA || frame?.kind !== "message" || frame?.roomId !== this.#roomId) return;
          if (frame.actorId === this.#actorId) return;
          this.#messageHandler(frame.payload);
        } catch (error) {
          this.#statusHandler("error: " + error.message);
        }
      });
    });
  }

  send(payload) {
    if (!this.#socket || this.#socket.readyState !== 1) throw new Error("WebSocket relay is not connected");
    const frame = assertMessageSize({
      schema: RELAY_SCHEMA,
      kind: "message",
      roomId: this.#roomId,
      actorId: this.#actorId,
      payload,
    }, "WebSocket message");
    this.#socket.send(frame);
  }

  close() {
    this.#socket?.close();
    this.#socket = null;
  }
}

function peerHostId(roomId) {
  return "dialectic-grid-" + normalizeRoomId(roomId);
}

export class PeerJsRoomTransport {
  #PeerCtor;
  #roomId;
  #actorId;
  #host;
  #peer = null;
  #connections = new Set();
  #upstream = null;
  #messageHandler = () => {};
  #statusHandler = () => {};

  constructor({ PeerCtor, roomId, actorId, host = false }) {
    if (typeof PeerCtor !== "function") throw new Error("PeerJS constructor is unavailable");
    this.#PeerCtor = PeerCtor;
    this.#roomId = normalizeRoomId(roomId);
    assertId(actorId, "transport actor id");
    this.#actorId = actorId;
    this.#host = Boolean(host);
  }

  onMessage(handler) {
    this.#messageHandler = handler;
  }

  onStatus(handler) {
    this.#statusHandler = handler;
  }

  #wireConnection(connection, { forward = false } = {}) {
    this.#connections.add(connection);
    attachListener(connection, "data", (payload) => {
      try {
        assertMessageSize(payload, "PeerJS message");
        this.#messageHandler(payload);
        if (forward) {
          for (const peer of this.#connections) {
            if (peer !== connection && peer.open) peer.send(payload);
          }
        }
      } catch (error) {
        this.#statusHandler("error: " + error.message);
      }
    });
    attachListener(connection, "close", () => {
      this.#connections.delete(connection);
      if (connection === this.#upstream) {
        this.#upstream = null;
        this.#statusHandler("disconnected");
      }
    });
    attachListener(connection, "error", (error) => this.#statusHandler("error: " + (error?.message ?? "PeerJS data connection failed")));
  }

  async connect() {
    if (this.#peer) return;
    const id = this.#host ? peerHostId(this.#roomId) : undefined;
    const peer = new this.#PeerCtor(id);
    this.#peer = peer;

    await new Promise((resolve, reject) => {
      attachListener(peer, "error", (error) => reject(new Error(error?.message ?? "PeerJS connection failed")));
      attachListener(peer, "open", () => {
        if (this.#host) {
          attachListener(peer, "connection", (connection) => this.#wireConnection(connection, { forward: true }));
          this.#statusHandler("connected");
          resolve();
          return;
        }
        const connection = peer.connect(peerHostId(this.#roomId), { reliable: true, metadata: { actorId: this.#actorId } });
        this.#upstream = connection;
        this.#wireConnection(connection);
        attachListener(connection, "open", () => {
          this.#statusHandler("connected");
          resolve();
        });
      });
    });
  }

  send(payload) {
    assertMessageSize(payload, "PeerJS message");
    if (this.#host) {
      for (const connection of this.#connections) {
        if (connection.open) connection.send(payload);
      }
      return;
    }
    if (!this.#upstream?.open) throw new Error("PeerJS room is not connected");
    this.#upstream.send(payload);
  }

  close() {
    for (const connection of this.#connections) connection.close?.();
    this.#connections.clear();
    this.#upstream = null;
    this.#peer?.destroy?.();
    this.#peer = null;
    this.#statusHandler("disconnected");
  }
}

let peerJsLoadPromise = null;

const PEERJS_INTEGRITY = "sha384-x0YgkOr/3UOZP2CRDxGW9e0Q+2Qjyr3uJrm4xU32Y7ZCNAo7Cc7bjhrZMi/dwczu";

export async function loadPeerJs({ src = PEERJS_CDN, documentImpl = globalThis.document } = {}) {
  if (typeof globalThis.Peer === "function") return globalThis.Peer;
  if (!documentImpl) throw new Error("PeerJS must be supplied explicitly outside a browser");
  if (!peerJsLoadPromise) {
    peerJsLoadPromise = new Promise((resolve, reject) => {
      const script = documentImpl.createElement("script");
      script.src = src;
      script.async = true;
      script.crossOrigin = "anonymous";
      if (src === PEERJS_CDN) script.integrity = PEERJS_INTEGRITY;
      script.addEventListener("load", () => {
        if (typeof globalThis.Peer === "function") resolve(globalThis.Peer);
        else reject(new Error("PeerJS loaded without exposing the Peer constructor"));
      }, { once: true });
      script.addEventListener("error", () => reject(new Error("PeerJS could not be loaded from the configured source")), { once: true });
      documentImpl.head.append(script);
    });
  }
  return peerJsLoadPromise;
}

export class MultiplayerController {
  #collaboration;
  #local;
  #transport;
  #isHost;
  #ready = false;
  #connected = false;
  #presence = new Map();
  #onUpdate;
  #onPresence;
  #onStatus;
  #onError;
  #tail = Promise.resolve();

  // Messages and local edits rebuild shared state asynchronously, so they run in arrival order.
  #serialize(task) {
    const result = this.#tail.then(task);
    this.#tail = result.catch(() => {});
    return result;
  }

  constructor({
    collaboration = null,
    localParticipant,
    transport,
    isHost = false,
    onUpdate = () => {},
    onPresence = () => {},
    onStatus = () => {},
    onError = () => {},
  }) {
    this.#collaboration = collaboration;
    this.#local = normalizeParticipant(localParticipant);
    this.#transport = transport;
    this.#isHost = Boolean(isHost);
    if (this.#isHost && !collaboration) throw new Error("host controller requires a collaboration state");
    this.#onUpdate = onUpdate;
    this.#onPresence = onPresence;
    this.#onStatus = onStatus;
    this.#onError = onError;
    this.#presence.set(this.#local.actorId, { ...this.#local, editingCell: null });
  }

  get connected() {
    return this.#connected;
  }

  get ready() {
    return this.#ready;
  }

  get collaboration() {
    return this.#collaboration;
  }

  presence() {
    return Array.from(this.#presence.values(), clone);
  }

  editorsForCell(index) {
    return this.presence().filter((participant) => participant.editingCell === index && participant.actorId !== this.#local.actorId);
  }

  #handleTransportStatus(message) {
    if (message === "connected") {
      this.#connected = true;
    } else if (message === "disconnected") {
      this.#connected = false;
      this.#ready = false;
      this.#presence.clear();
      this.#presence.set(this.#local.actorId, { ...this.#local, editingCell: null });
      this.#onPresence(this.presence());
    }
    this.#onStatus(message);
  }

  async connect() {
    this.#transport.onMessage((message) => {
      this.#serialize(() => this.#handleMessage(message)).catch((error) => this.#onError(error));
    });
    this.#transport.onStatus((message) => this.#handleTransportStatus(message));
    await this.#transport.connect();
    if (!this.#connected) throw new Error("multiplayer transport disconnected during connection");
    this.#ready = this.#isHost;
    if (this.#isHost) {
      this.#announcePresence();
      this.#onUpdate(this.#collaboration);
      return;
    }
    this.#transport.send({ type: "join-request", participant: clone(this.#local) });
    this.#onStatus("waiting for host state");
  }

  async #handleMessage(message) {
    assertObject(message, "multiplayer message");
    if (message.type === "join-request") {
      if (!this.#isHost) return;
      const participant = normalizeParticipant(message.participant);
      const operation = await this.#collaboration.addMember(participant);
      if (operation) this.#transport.send({ type: "operation", operation });
      this.#presence.set(participant.actorId, { ...participant, editingCell: null });
      this.#transport.send({
        type: "state",
        targetActorId: participant.actorId,
        state: this.#collaboration.exportState(),
      });
      this.#announcePresence();
      this.#onPresence(this.presence());
      this.#onUpdate(this.#collaboration);
      return;
    }

    if (message.type === "state") {
      if (this.#isHost || message.targetActorId !== this.#local.actorId) return;
      const collaboration = await CollaborativeGrid.fromState(message.state, { localActorId: this.#local.actorId });
      const admitted = collaboration.members().find((member) => member.actorId === this.#local.actorId);
      if (!admitted) throw new Error("host state did not admit this participant");
      this.#collaboration = collaboration;
      this.#ready = true;
      this.#announcePresence();
      this.#onStatus("synchronized");
      this.#onUpdate(this.#collaboration);
      this.#onPresence(this.presence());
      return;
    }

    if (message.type === "operation") {
      if (!this.#collaboration) return;
      const changed = await this.#collaboration.receiveOperation(message.operation);
      if (changed) this.#onUpdate(this.#collaboration);
      return;
    }

    if (message.type === "presence") {
      const participant = normalizeParticipant(message.participant);
      const editingCell = message.editingCell == null ? null : Number(message.editingCell);
      if (editingCell !== null && (!Number.isInteger(editingCell) || editingCell < 0)) return;
      this.#presence.set(participant.actorId, { ...participant, editingCell });
      this.#onPresence(this.presence());
      return;
    }

    if (message.type === "presence-leave") {
      if (message.actorId !== this.#local.actorId) {
        this.#presence.delete(message.actorId);
        this.#onPresence(this.presence());
      }
    }
  }

  #announcePresence(editingCell = this.#presence.get(this.#local.actorId)?.editingCell ?? null) {
    const record = { ...this.#local, editingCell };
    this.#presence.set(this.#local.actorId, record);
    if (this.#connected) this.#transport.send({ type: "presence", participant: clone(this.#local), editingCell });
    this.#onPresence(this.presence());
  }

  async submitCellEdit(index, values, options = {}) {
    return this.#serialize(() => this.#submitNow(index, values, options));
  }

  async #submitNow(index, values, options) {
    if (!this.#connected || !this.#ready || !this.#collaboration) throw new Error("multiplayer session is not synchronized yet");
    const before = this.#collaboration.exportState();
    const operation = await this.#collaboration.editCell(index, values, options);
    if (!operation) return null;
    try {
      this.#transport.send({ type: "operation", operation });
    } catch (error) {
      this.#collaboration = await CollaborativeGrid.fromState(before, { localActorId: this.#local.actorId });
      this.#onUpdate(this.#collaboration);
      this.#handleTransportStatus("disconnected");
      throw error;
    }
    this.#onUpdate(this.#collaboration);
    return operation;
  }

  setEditingCell(index) {
    if (!this.#connected) return;
    if (index !== null && (!Number.isInteger(index) || index < 0)) throw new Error("editing cell is invalid");
    this.#announcePresence(index);
  }

  disconnect() {
    if (this.#connected) {
      try {
        this.#transport.send({ type: "presence-leave", actorId: this.#local.actorId });
      } catch {
        // The transport may already be gone; local teardown must still complete.
      }
    }
    this.#transport.close();
    if (this.#connected || this.#ready) this.#handleTransportStatus("disconnected");
  }
}
