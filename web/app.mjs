import { GridWorkspace, MAX_GRID_SIDE } from "./core.mjs";

const $ = (selector) => document.querySelector(selector);
const gridElement = $("#grid");
const statusElement = $("#status");
const auditElement = $("#audit-list");
const editor = $("#cell-editor");
const importInput = $("#import-file");
let workspace;
let selectedIndex = 0;

function status(message, kind = "info") {
  statusElement.textContent = "";
  statusElement.textContent = message;
  statusElement.dataset.kind = kind;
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

function cellLabel(cell) {
  if (cell.synthesis.trim()) return cell.synthesis.trim();
  if (cell.antithesis.trim()) return cell.antithesis.trim();
  if (cell.thesis.trim()) return cell.thesis.trim();
  return "Empty dialectic";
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
  selectedIndex = index;
  render({ restoreGridFocus: focusGrid });
}

function loadEditor() {
  const snapshot = workspace.snapshot();
  const cell = snapshot.cells[selectedIndex];
  const row = Math.floor(selectedIndex / snapshot.columns) + 1;
  const column = (selectedIndex % snapshot.columns) + 1;
  $("#selected-cell").textContent = `Cell ${row},${column}`;
  editor.setAttribute("aria-label", `Editor for cell ${row},${column}`);
  $("#thesis").value = cell.thesis;
  $("#antithesis").value = cell.antithesis;
  $("#synthesis").value = cell.synthesis;
}

async function createGrid(event) {
  event.preventDefault();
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
    render();
    status("New grid created with an immutable creation record.", "good");
  } catch (error) {
    status(error.message, "error");
  }
}

async function saveCell(event) {
  event.preventDefault();
  try {
    const changed = await workspace.editCell(
      selectedIndex,
      {
        thesis: $("#thesis").value,
        antithesis: $("#antithesis").value,
        synthesis: $("#synthesis").value,
      },
      { author: $("#author").value },
    );
    render();
    status(changed ? "Cell committed and provenance hash chained." : "No cell change to record.", changed ? "good" : "info");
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

async function importGrid(file) {
  try {
    const document = JSON.parse(await file.text());
    workspace = await GridWorkspace.importDocument(document);
    selectedIndex = 0;
    $("#title").value = workspace.snapshot().title;
    $("#rows").value = workspace.snapshot().rows;
    $("#columns").value = workspace.snapshot().columns;
    render();
    status("Import verified against the complete provenance replay.", "good");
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

workspace = await GridWorkspace.create({ title: "Release Review", rows: 3, columns: 3, author: $("#author").value });
render();
status("Ready. Create a grid or select a cell to begin a thesis → antithesis → synthesis flow.");
