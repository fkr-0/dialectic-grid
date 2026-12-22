import { GridWorkspace, MAX_GRID_SIDE } from "./core.mjs";
import {
  analyzeGrid,
  analysisReportToJson,
  analysisReportToMarkdown,
  createOpenAICompatibleProvider,
} from "./analysis.mjs";
import {
  CollaborativeGrid,
  MultiplayerController,
  PeerJsRoomTransport,
  WebSocketRoomTransport,
  createActorId,
  createRoomId,
  loadPeerJs,
} from "./multiplayer.mjs";

const $ = (selector) => document.querySelector(selector);
const gridElement = $("#grid");
const statusElement = $("#status");
const auditElement = $("#audit-list");
const editor = $("#cell-editor");
const importInput = $("#import-file");
const STORAGE_KEY = "dialectic-grid:web-v2:recovery";
const CELL_LABEL_LIMIT = 180;
let workspace;
let selectedIndex = 0;
let analysisReport = null;
let multiplayer = null;
let multiplayerStatus = "Offline · local-only editing";
let localActorId = null;
const ACTOR_STORAGE_KEY = "dialectic-grid:web-v2:actor";

function status(message, kind = "info") {
  statusElement.textContent = "";
  statusElement.textContent = message;
  statusElement.dataset.kind = kind;
}

function multiplayerActive() {
  return Boolean(multiplayer?.connected);
}

function ensureActorId() {
  if (localActorId) return localActorId;
  try {
    const stored = window.sessionStorage.getItem(ACTOR_STORAGE_KEY);
    if (stored) {
      localActorId = stored;
      return localActorId;
    }
  } catch {
    // Session storage is optional; a page-lifetime identity is still sufficient.
  }
  localActorId = createActorId($("#author").value);
  try {
    window.sessionStorage.setItem(ACTOR_STORAGE_KEY, localActorId);
  } catch {
    // Keep the page-lifetime identity when storage is unavailable.
  }
  return localActorId;
}

function editorValues() {
  return {
    thesis: $("#thesis").value,
    antithesis: $("#antithesis").value,
    synthesis: $("#synthesis").value,
  };
}

const CELL_FIELD_IDS = ["thesis", "antithesis", "synthesis"];
let loadedCell = null; // what the editor was last filled with, to tell typed drafts apart
let rejectedRecovery = null;

function dirtyFields() {
  const dirty = {};
  if (!loadedCell) return dirty;
  for (const field of CELL_FIELD_IDS) {
    const value = $("#" + field).value;
    if (value !== loadedCell.values[field]) dirty[field] = value;
  }
  return dirty;
}

function hasDraft() {
  return Object.keys(dirtyFields()).length > 0;
}

function confirmReplace(message) {
  const current = workspace?.snapshot();
  return !(current?.revision > 0 || hasDraft()) || window.confirm(message);
}

function syncEditorPermissions() {
  const fields = ["thesis", "antithesis", "synthesis"];
  const allowed = new Set(fields);
  let reason = "";

  if (multiplayerActive()) {
    const collaboration = multiplayer.collaboration;
    if (!multiplayer.ready || !collaboration) {
      allowed.clear();
      reason = "Waiting for synchronized room state.";
    } else {
      const member = collaboration.members().find((entry) => entry.actorId === ensureActorId());
      if (!member || member.role === "spectator") {
        allowed.clear();
        reason = "Spectator mode is read-only.";
      } else if (collaboration.mode === "turn-based") {
        const turn = collaboration.turnInfo();
        if (turn.actorId !== ensureActorId()) {
          allowed.clear();
          reason = `Waiting for ${turn.displayName ?? turn.actorId ?? "another participant"}.`;
        } else {
          for (const field of fields) {
            if (field !== turn.phase) allowed.delete(field);
          }
          reason = `Turn ${turn.ordinal}: edit the ${turn.phase} field.`;
        }
      }
    }
  }

  for (const field of fields) {
    $("#" + field).disabled = !allowed.has(field);
  }
  const submit = editor.querySelector('button[type="submit"]');
  submit.disabled = allowed.size === 0;
  editor.dataset.permissionNote = reason;
}

function renderNetwork() {
  const connected = multiplayerActive();
  const collaboration = multiplayer?.collaboration ?? null;
  $("#multiplayer-status").textContent = multiplayerStatus;
  $("#network-mark").textContent = connected ? "N 00° / E 00° · LIVE" : "N 00° / E 00° · LOCAL";

  for (const selector of ["#room-id", "#transport", "#debate-mode", "#join-role"]) {
    $(selector).disabled = connected;
  }
  $("#relay-url").disabled = connected;
  $("#relay-url-label").hidden = $("#transport").value !== "websocket";
  $("#host-session").disabled = connected;
  $("#join-session").disabled = connected;
  $("#leave-session").disabled = !connected;

  for (const input of document.querySelectorAll("#create-form input")) input.disabled = connected;
  $("#create-form button[type='submit']").disabled = connected;
  $("#resize-grid").disabled = connected;
  $("#import-trigger").disabled = connected;

  const presenceList = $("#presence-list");
  presenceList.replaceChildren();
  const presence = multiplayer?.presence() ?? [];
  if (!connected || !presence.length) {
    const item = document.createElement("li");
    item.textContent = "Local only";
    presenceList.append(item);
  } else {
    for (const participant of presence) {
      const item = document.createElement("li");
      const editing = participant.editingCell == null ? "" : ` · editing cell ${participant.editingCell + 1}`;
      item.textContent = `${participant.displayName} · ${participant.role}${editing}`;
      if (participant.actorId === ensureActorId()) item.dataset.local = "true";
      presenceList.append(item);
    }
  }

  const turnStatus = $("#turn-status");
  if (!collaboration) {
    turnStatus.textContent = connected ? "Waiting for room state." : "No multiplayer turn is active.";
  } else {
    const turn = collaboration.turnInfo();
    turnStatus.textContent =
      turn.mode === "turn-based"
        ? `Turn ${turn.ordinal} · ${turn.phase} · ${turn.displayName ?? turn.actorId ?? "waiting"}`
        : `Freeform collaboration · ${collaboration.members().filter((member) => member.role === "participant").length} participant(s)`;
  }

  const conflictList = $("#conflict-list");
  conflictList.replaceChildren();
  const conflicts = collaboration?.conflicts() ?? [];
  if (!conflicts.length) {
    const item = document.createElement("li");
    item.textContent = "No conflicts.";
    conflictList.append(item);
  } else {
    const columns = workspace?.snapshot().columns ?? 1;
    for (const conflict of conflicts.slice(-6).reverse()) {
      const row = Math.floor(conflict.index / columns) + 1;
      const column = (conflict.index % columns) + 1;
      const item = document.createElement("li");
      item.textContent = `Cell ${row},${column} · ${conflict.field} · ${conflict.losingOperation ?? "base"} → ${conflict.winningOperation}`;
      conflictList.append(item);
    }
  }

  syncEditorPermissions();
}

function adoptMultiplayerState(collaboration) {
  workspace = collaboration.workspace;
  render({ restoreGridFocus: gridElement.contains(document.activeElement) });
  invalidateAnalysis();
  void persistWorkspace();
  renderNetwork();
}

async function makeTransport({ isHost, roomId, actorId }) {
  if ($("#transport").value === "websocket") {
    const url = $("#relay-url").value.trim();
    if (!url) throw new Error("WebSocket relay URL is required");
    if (location.protocol === "https:" && url.startsWith("ws://")) {
      throw new Error("HTTPS pages require a secure wss:// relay");
    }
    return new WebSocketRoomTransport({ url, roomId, actorId });
  }
  const PeerCtor = await loadPeerJs();
  return new PeerJsRoomTransport({ PeerCtor, roomId, actorId, host: isHost });
}

async function connectMultiplayer(isHost) {
  if (multiplayerActive()) return;
  try {
    let roomId = $("#room-id").value.trim();
    if (!roomId && isHost) {
      roomId = createRoomId();
      $("#room-id").value = roomId;
    }
    if (!roomId) throw new Error("Room ID is required");

    const displayName = $("#author").value.trim();
    if (!displayName) throw new Error("Author is required before joining a room");
    const actorId = ensureActorId();
    if (!isHost && !confirmReplace("Joining replaces your current grid with the room's grid. Export first if you need to keep it. Continue?")) {
      status("Join cancelled; current work is unchanged.");
      return;
    }
    const role = isHost ? "participant" : $("#join-role").value;
    const localParticipant = { actorId, displayName, role };
    const transport = await makeTransport({ isHost, roomId, actorId });
    const collaboration = isHost
      ? await CollaborativeGrid.create({
          workspace,
          sessionId: roomId,
          host: localParticipant,
          localActorId: actorId,
          mode: $("#debate-mode").value,
        })
      : null;

    multiplayerStatus = isHost ? `Opening room ${roomId}…` : `Joining room ${roomId}…`;
    const controller = new MultiplayerController({
      collaboration,
      localParticipant,
      transport,
      isHost,
      onUpdate: (next) => adoptMultiplayerState(next),
      onPresence: () => {
        render({ restoreGridFocus: gridElement.contains(document.activeElement) });
        renderNetwork();
      },
      onStatus: (message) => {
        multiplayerStatus = `${$("#transport").value === "peerjs" ? "PeerJS" : "WebSocket"} · ${message}`;
        renderNetwork();
      },
      onError: (error) => {
        multiplayerStatus = `Network error · ${error.message}`;
        renderNetwork();
        status(`Multiplayer error: ${error.message}`, "error");
      },
    });
    multiplayer = controller;
    renderNetwork();
    await controller.connect();
    multiplayerStatus = `${$("#transport").value === "peerjs" ? "PeerJS" : "WebSocket"} · ${controller.ready ? "synchronized" : "connected; awaiting host state"} · room ${roomId}`;
    renderNetwork();
    status(isHost ? `Room ${roomId} is live.` : `Connected to room ${roomId}; waiting for verified host state if needed.`, "good");
  } catch (error) {
    try {
      multiplayer?.disconnect();
    } catch {
      // Preserve the primary connection error.
    }
    multiplayer = null;
    multiplayerStatus = `Offline · ${error.message}`;
    renderNetwork();
    status(`Could not start multiplayer: ${error.message}`, "error");
  }
}

async function leaveMultiplayer() {
  if (!multiplayer) return;
  if (multiplayer.collaboration) workspace = multiplayer.collaboration.workspace;
  multiplayer.disconnect();
  multiplayer = null;
  multiplayerStatus = "Offline · synchronized grid retained locally";
  render();
  renderNetwork();
  await persistAndStatus("Left multiplayer; the last synchronized grid remains available locally.");
}

function moveSelection(key, { ctrlKey = false, metaKey = false } = {}) {
  const snapshot = workspace.snapshot();
  const count = snapshot.cells.length;
  const rowStart = Math.floor(selectedIndex / snapshot.columns) * snapshot.columns;
  const rowEnd = Math.min(rowStart + snapshot.columns - 1, count - 1);
  let next = selectedIndex;
  switch (key) {
    case "ArrowLeft":
      next = Math.max(rowStart, selectedIndex - 1);
      break;
    case "ArrowRight":
      next = Math.min(rowEnd, selectedIndex + 1);
      break;
    case "ArrowUp":
      next = Math.max(0, selectedIndex - snapshot.columns);
      break;
    case "ArrowDown":
      next = Math.min(count - 1, selectedIndex + snapshot.columns);
      break;
    case "Home":
      next = ctrlKey || metaKey ? 0 : rowStart;
      break;
    case "End":
      next = ctrlKey || metaKey ? count - 1 : rowEnd;
      break;
    default:
      return false;
  }
  selectCell(next);
  return true;
}

function download(name, text, type) {
  const blob = new Blob([text], { type });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 0);
}

function analysisProvider() {
  if ($("#analysis-provider").value === "local") return null;
  return createOpenAICompatibleProvider({
    endpoint: $("#analysis-endpoint").value,
    model: $("#analysis-model").value,
    apiKey: $("#analysis-api-key").value,
  });
}

function syncAnalysisProviderControls() {
  const remote = $("#analysis-provider").value === "api";
  $("#analysis-api-fields").hidden = !remote;
  $("#run-analysis").textContent = remote ? "Run local + API analysis" : "Run local analysis";
}

function analysisList(items, emptyText) {
  const list = document.createElement("ul");
  list.className = "analysis-list";
  if (!items.length) {
    const item = document.createElement("li");
    item.textContent = emptyText;
    list.append(item);
    return list;
  }
  for (const value of items) {
    const item = document.createElement("li");
    item.textContent = value;
    list.append(item);
  }
  return list;
}

function renderAnalysis() {
  const summary = $("#analysis-summary");
  const cellsElement = $("#analysis-cells");
  const semanticElement = $("#analysis-semantic");
  $("#export-analysis-json").disabled = !analysisReport;
  $("#export-analysis-markdown").disabled = !analysisReport;
  cellsElement.replaceChildren();
  semanticElement.replaceChildren();

  if (!analysisReport) {
    summary.textContent = "No analysis yet. Run the local analyzer; optionally add an API semantic pass.";
    return;
  }

  summary.textContent = analysisReport.summary;
  for (const cell of analysisReport.cells.filter((entry) => entry.populated)) {
    const card = document.createElement("article");
    card.className = "analysis-card";

    const heading = document.createElement("h3");
    heading.textContent = `Cell ${cell.coordinate.row},${cell.coordinate.column} · ${cell.strength.score}/100`;

    const meta = document.createElement("p");
    meta.className = "analysis-meta";
    meta.textContent = `${cell.strength.label} · evidence ${cell.evidence.score}/100 · ${cell.structure.unsupportedClaims.length} unsupported-claim signal(s) · ${cell.fallacies.length} possible fallacy signal(s)`;
    card.append(heading, meta);

    const structureHeading = document.createElement("h4");
    structureHeading.textContent = "Structure / support";
    card.append(structureHeading, analysisList(
      [
        ...cell.structure.findings.map((finding) => finding.message),
        ...cell.structure.unsupportedClaims.map((finding) => `[${finding.field}] ${finding.reason} — “${finding.excerpt}”`),
      ],
      "No structural support warnings detected.",
    ));

    const fallacyHeading = document.createElement("h4");
    fallacyHeading.textContent = "Possible fallacies";
    card.append(fallacyHeading, analysisList(
      cell.fallacies.map((finding) => `${finding.name}: ${finding.explanation}`),
      "No lexical fallacy signals detected.",
    ));

    const counterHeading = document.createElement("h4");
    counterHeading.textContent = "Counterargument prompts";
    card.append(counterHeading, analysisList(cell.counterarguments, "No counterargument prompt generated."));

    const strengthenHeading = document.createElement("h4");
    strengthenHeading.textContent = "Strengthening moves";
    card.append(strengthenHeading, analysisList(
      cell.strengtheningSuggestions,
      "No additional strengthening move generated.",
    ));
    cellsElement.append(card);
  }

  if (analysisReport.semanticProvider) {
    const heading = document.createElement("h3");
    heading.textContent = "API semantic supplement";
    const summaryText = document.createElement("p");
    summaryText.textContent = analysisReport.semanticProvider.summary || "Semantic provider returned structured findings without a summary.";
    semanticElement.append(heading, summaryText);
    for (const [label, values] of Object.entries(analysisReport.semanticProvider)) {
      if (label === "summary" || !Array.isArray(values) || !values.length) continue;
      const subheading = document.createElement("h4");
      subheading.textContent = label.replace(/([A-Z])/g, " $1").replace(/^./, (value) => value.toUpperCase());
      semanticElement.append(
        subheading,
        analysisList(values.map((value) => typeof value === "string" ? value : JSON.stringify(value)), "No findings."),
      );
    }
  }
}

function invalidateAnalysis() {
  analysisReport = null;
  renderAnalysis();
}

async function runAnalysis() {
  const button = $("#run-analysis");
  button.disabled = true;
  status("Analyzing the current argument grid…");
  try {
    analysisReport = await analyzeGrid(workspace.snapshot(), { provider: analysisProvider() });
    renderAnalysis();
    if (analysisReport.providerError) {
      status(analysisReport.providerError, "error");
      return;
    }
    status(
      analysisReport.engine.mode === "hybrid-api"
        ? "Local analysis and API semantic supplement completed."
        : "Local explainable argument analysis completed.",
      "good",
    );
  } catch (error) {
    status(`Analysis failed: ${error.message}`, "error");
  } finally {
    button.disabled = false;
  }
}

function exportAnalysisJson() {
  if (!analysisReport) return;
  download("dialectic-grid.analysis.json", analysisReportToJson(analysisReport), "application/json");
  status("Structured argument-analysis JSON exported.", "good");
}

function exportAnalysisMarkdown() {
  if (!analysisReport) return;
  download("dialectic-grid.analysis.md", analysisReportToMarkdown(analysisReport), "text/markdown");
  status("Readable argument-analysis report exported.", "good");
}

function cellLabel(cell) {
  const full = cell.synthesis.trim() || cell.antithesis.trim() || cell.thesis.trim();
  if (!full) return "Empty dialectic";
  return full.length > CELL_LABEL_LIMIT ? `${full.slice(0, CELL_LABEL_LIMIT - 1)}…` : full;
}

function syncSetupFields() {
  const snapshot = workspace.snapshot();
  $("#title").value = snapshot.title;
  $("#rows").value = snapshot.rows;
  $("#columns").value = snapshot.columns;
}

async function persistWorkspace() {
  try {
    if (rejectedRecovery) {
      window.localStorage.setItem(STORAGE_KEY + ":rejected", rejectedRecovery);
      rejectedRecovery = null;
    }
    window.localStorage.setItem(STORAGE_KEY, await workspace.exportJson());
    return true;
  } catch {
    return false;
  }
}

async function persistAndStatus(message, kind = "good") {
  const persisted = await persistWorkspace();
  status(
    persisted ? `${message} Local recovery updated.` : `${message} Local recovery unavailable; export the grid to keep a portable copy.`,
    persisted ? kind : "info",
  );
}

function cellState(cell) {
  return cell.synthesis ? "synthesis" : cell.antithesis ? "counterpoint" : cell.thesis ? "thesis" : "open";
}

function cellButton(index) {
  return gridElement.querySelector(`[data-cell-index="${index}"]`);
}

function render({ restoreGridFocus = false } = {}) {
  const snapshot = workspace.snapshot();
  if (selectedIndex >= snapshot.cells.length) selectedIndex = 0;
  $("#grid-title-display").textContent = snapshot.title;
  $("#grid-meta").textContent = `${snapshot.rows}×${snapshot.columns} · revision ${snapshot.revision} · ${workspace.provenance().length} provenance records`;
  $("#chain-tip").textContent = workspace.chainTip;
  gridElement.style.gridTemplateColumns = `repeat(${snapshot.columns}, minmax(8rem, 1fr))`;
  gridElement.replaceChildren();
  snapshot.cells.forEach((cell, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "cell";
    button.dataset.cellIndex = String(index);
    button.tabIndex = index === selectedIndex ? 0 : -1;
    button.setAttribute("aria-controls", "cell-editor");
    if (index === selectedIndex) {
      button.dataset.selected = "true";
      button.setAttribute("aria-current", "true");
    }
    const row = Math.floor(index / snapshot.columns) + 1;
    const column = (index % snapshot.columns) + 1;
    const state = cellState(cell);
    const label = cellLabel(cell);
    button.setAttribute("aria-label", `Cell ${row},${column}, ${state}: ${label}`);

    const coord = document.createElement("span");
    coord.className = "cell-coord";
    coord.textContent = `${row},${column}`;
    const summary = document.createElement("strong");
    summary.textContent = label;
    const stateElement = document.createElement("span");
    stateElement.className = "cell-state";
    stateElement.textContent = state;
    button.append(coord, summary, stateElement);
    const editors = multiplayer?.editorsForCell(index) ?? [];
    if (editors.length) {
      const live = document.createElement("span");
      live.className = "cell-presence";
      live.textContent = editors.length === 1 ? editors[0].displayName : `${editors.length} live`;
      live.title = editors.map((participant) => participant.displayName).join(", ");
      button.append(live);
    }
    gridElement.append(button);
  });
  renderAudit();
  loadEditor();
  if (restoreGridFocus) cellButton(selectedIndex)?.focus();
}

function renderAudit() {
  auditElement.replaceChildren();
  for (const record of workspace.provenance().slice().reverse()) {
    const item = document.createElement("li");
    const time = document.createElement("time");
    time.dateTime = record.timestamp;
    time.textContent = new Date(record.timestamp).toLocaleString();
    const description = document.createElement("strong");
    description.textContent = `#${record.sequence} ${record.description}`;
    const meta = document.createElement("span");
    meta.textContent = `${record.author} · ${record.hash.slice(0, 16)}…`;
    item.append(description, time, meta);
    auditElement.append(item);
  }
}

function selectCell(index, { focusGrid = true } = {}) {
  const snapshot = workspace.snapshot();
  if (!Number.isInteger(index) || index < 0 || index >= snapshot.cells.length) return;
  if (index !== selectedIndex && hasDraft()) {
    if (!window.confirm("Discard the uncommitted text in this cell?")) return;
    loadedCell = null;
  }
  selectedIndex = index;
  render({ restoreGridFocus: focusGrid });
  try {
    multiplayer?.setEditingCell(index);
  } catch (error) {
    status(`Presence update failed: ${error.message}`, "error");
  }
}

function loadEditor() {
  const snapshot = workspace.snapshot();
  const cell = snapshot.cells[selectedIndex];
  const row = Math.floor(selectedIndex / snapshot.columns) + 1;
  const column = (selectedIndex % snapshot.columns) + 1;
  $("#selected-cell").textContent = `Cell ${row},${column}`;
  editor.setAttribute("aria-label", `Editor for cell ${row},${column}`);
  const draft = loadedCell?.index === selectedIndex ? dirtyFields() : {};
  for (const field of CELL_FIELD_IDS) $("#" + field).value = draft[field] ?? cell[field];
  loadedCell = { index: selectedIndex, values: { ...cell } };
  syncEditorPermissions();
}

async function createGrid(event) {
  event.preventDefault();
  if (multiplayerActive()) {
    status("Leave the multiplayer room before replacing the shared grid.", "error");
    return;
  }
  try {
    const current = workspace?.snapshot();
    const hasUnsavedSessionWork = current && (current.revision > 0 || current.cells.some((cell) => cell.thesis || cell.antithesis || cell.synthesis));
    if (hasUnsavedSessionWork && !window.confirm("Create a new grid and replace the current in-memory work? Export first if you need to keep it.")) {
      status("New grid creation cancelled; current work is unchanged.");
      return;
    }
    const form = new FormData(event.currentTarget);
    workspace = await GridWorkspace.create({
      title: String(form.get("title")),
      rows: Number(form.get("rows")),
      columns: Number(form.get("columns")),
      author: String(form.get("author")),
    });
    selectedIndex = 0;
    loadedCell = null;
    render();
    invalidateAnalysis();
    await persistAndStatus("New grid created with an immutable creation record.");
  } catch (error) {
    status(error.message, "error");
  }
}

async function saveCell(event) {
  event.preventDefault();
  try {
    const values = editorValues();
    if (multiplayerActive()) {
      const operation = await multiplayer.submitCellEdit(selectedIndex, values);
      if (operation) {
        workspace = multiplayer.collaboration.workspace;
        invalidateAnalysis();
        await persistAndStatus("Collaborative cell operation accepted, synchronized, and provenance chained.");
      } else {
        status("No cell change to record.");
      }
      return;
    }

    const changed = await workspace.editCell(
      selectedIndex,
      values,
      { author: $("#author").value },
    );
    render();
    if (changed) {
      invalidateAnalysis();
      await persistAndStatus("Cell committed and provenance hash chained.");
    } else status("No cell change to record.");
  } catch (error) {
    status(error.message, "error");
  }
}

async function exportGrid() {
  try {
    download("dialectic-grid.json", await workspace.exportJson(), "application/json");
    status("Verified grid document exported.", "good");
  } catch (error) {
    status(error.message, "error");
  }
}

async function exportAudit() {
  try {
    download("dialectic-grid.audit.jsonl", await workspace.exportAuditJsonl(), "application/x-ndjson");
    status("Verified provenance JSONL exported.", "good");
  } catch (error) {
    status(error.message, "error");
  }
}

async function exportMarkdown() {
  try {
    download("dialectic-grid.md", await workspace.exportMarkdown(), "text/markdown");
    status("Readable Markdown snapshot exported.", "good");
  } catch (error) {
    status(error.message, "error");
  }
}

async function resizeGrid() {
  if (multiplayerActive()) {
    status("Leave the multiplayer room before changing shared grid dimensions.", "error");
    return;
  }
  try {
    const before = workspace.snapshot();
    const row = Math.floor(selectedIndex / before.columns);
    const column = selectedIndex % before.columns;
    const rows = Number($("#rows").value);
    const columns = Number($("#columns").value);
    if (hasDraft() && !window.confirm("Resizing discards the uncommitted text in the editor. Continue?")) return;
    const changed = await workspace.resize(rows, columns, { author: $("#author").value });
    if (!changed) {
      status("Grid dimensions are unchanged.");
      return;
    }
    selectedIndex = Math.min(row, rows - 1) * columns + Math.min(column, columns - 1);
    loadedCell = null;
    render();
    invalidateAnalysis();
    await persistAndStatus(`Grid resized to ${rows}×${columns} with provenance preserved.`);
  } catch (error) {
    status(error.message, "error");
  }
}

async function importGrid(file) {
  if (multiplayerActive()) {
    status("Leave the multiplayer room before importing another grid.", "error");
    importInput.value = "";
    return;
  }
  try {
    const document = JSON.parse(await file.text());
    const imported = await GridWorkspace.importDocument(document);
    if (!confirmReplace("Importing replaces your current grid. Export first if you need to keep it. Continue?")) {
      status("Import cancelled; current grid is unchanged.");
      return;
    }
    workspace = imported;
    selectedIndex = 0;
    loadedCell = null;
    syncSetupFields();
    render();
    invalidateAnalysis();
    await persistAndStatus("Import verified against the complete provenance replay.");
  } catch (error) {
    status(`Import rejected: ${error.message}`, "error");
  } finally {
    importInput.value = "";
  }
}

$("#create-form").addEventListener("submit", createGrid);
editor.addEventListener("submit", saveCell);
$("#export-grid").addEventListener("click", exportGrid);
$("#export-audit").addEventListener("click", exportAudit);
$("#export-markdown").addEventListener("click", exportMarkdown);
$("#resize-grid").addEventListener("click", resizeGrid);
$("#analysis-provider").addEventListener("change", syncAnalysisProviderControls);
$("#run-analysis").addEventListener("click", runAnalysis);
$("#export-analysis-json").addEventListener("click", exportAnalysisJson);
$("#export-analysis-markdown").addEventListener("click", exportAnalysisMarkdown);
$("#host-session").addEventListener("click", () => connectMultiplayer(true));
$("#join-session").addEventListener("click", () => connectMultiplayer(false));
$("#leave-session").addEventListener("click", leaveMultiplayer);
$("#transport").addEventListener("change", renderNetwork);
$("#import-trigger").addEventListener("click", () => importInput.click());
importInput.addEventListener("change", () => {
  const file = importInput.files?.[0];
  if (file) importGrid(file);
  else status("Import cancelled; current grid is unchanged.");
});
importInput.addEventListener("cancel", () => status("Import cancelled; current grid is unchanged."));
gridElement.addEventListener("click", (event) => {
  const button = event.target.closest("[data-cell-index]");
  if (!button || !gridElement.contains(button)) return;
  selectCell(Number(button.dataset.cellIndex));
});
gridElement.addEventListener("keydown", (event) => {
  const button = event.target.closest("[data-cell-index]");
  if (!button || !gridElement.contains(button)) return;
  selectedIndex = Number(button.dataset.cellIndex);
  if (moveSelection(event.key, event)) event.preventDefault();
});

for (const input of [$("#rows"), $("#columns")]) {
  input.max = String(MAX_GRID_SIDE);
}

async function bootstrap() {
  syncAnalysisProviderControls();
  renderAnalysis();
  ensureActorId();
  $("#room-id").value = createRoomId();
  renderNetwork();
  let recoveryError = "";
  let stored = null;
  try {
    stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored) {
      workspace = await GridWorkspace.importDocument(JSON.parse(stored));
      selectedIndex = 0;
      syncSetupFields();
      render();
      status("Verified local recovery restored from this browser.", "good");
      return;
    }
  } catch (error) {
    rejectedRecovery = stored;
    recoveryError = `Local recovery rejected: ${error.message}. The stored copy was left untouched and will be backed up before anything replaces it.`;
  }
  workspace = await GridWorkspace.create({ title: "Release Review", rows: 3, columns: 3, author: $("#author").value });
  render();
  status(recoveryError || "Ready. Create a grid or select a cell to begin a thesis → antithesis → synthesis flow.", recoveryError ? "error" : "info");
}

window.addEventListener("beforeunload", (event) => {
  if (hasDraft()) event.preventDefault();
});
window.addEventListener("pagehide", () => multiplayer?.disconnect());

await bootstrap();
