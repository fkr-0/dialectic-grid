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
  statusElement.textContent = message;
  statusElement.dataset.kind = kind;
}

function download(name, text, type) {
  const blob = new Blob([text], { type });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  URL.revokeObjectURL(url);
}

function cellLabel(cell) {
  if (cell.synthesis.trim()) return cell.synthesis.trim();
  if (cell.antithesis.trim()) return cell.antithesis.trim();
  if (cell.thesis.trim()) return cell.thesis.trim();
  return "Empty dialectic";
}

function render() {
  const snapshot = workspace.snapshot();
  $("#grid-title-display").textContent = snapshot.title;
  $("#grid-meta").textContent = `${snapshot.rows}×${snapshot.columns} · revision ${snapshot.revision} · ${workspace.provenance().length} provenance records`;
  $("#chain-tip").textContent = workspace.chainTip;
  gridElement.style.gridTemplateColumns = `repeat(${snapshot.columns}, minmax(8rem, 1fr))`;
  gridElement.replaceChildren();
  snapshot.cells.forEach((cell, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "cell";
    if (index === selectedIndex) button.dataset.selected = "true";
    const row = Math.floor(index / snapshot.columns) + 1;
    const column = (index % snapshot.columns) + 1;
    button.innerHTML = `<span class="cell-coord">${row},${column}</span><strong></strong><span class="cell-state"></span>`;
    button.querySelector("strong").textContent = cellLabel(cell);
    button.querySelector(".cell-state").textContent = cell.synthesis ? "synthesis" : cell.antithesis ? "counterpoint" : cell.thesis ? "thesis" : "open";
    button.addEventListener("click", () => selectCell(index));
    gridElement.append(button);
  });
  renderAudit();
  loadEditor();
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

function selectCell(index) {
  selectedIndex = index;
  render();
  $("#thesis").focus();
}

function loadEditor() {
  const snapshot = workspace.snapshot();
  if (selectedIndex >= snapshot.cells.length) selectedIndex = 0;
  const cell = snapshot.cells[selectedIndex];
  const row = Math.floor(selectedIndex / snapshot.columns) + 1;
  const column = (selectedIndex % snapshot.columns) + 1;
  $("#selected-cell").textContent = `Cell ${row},${column}`;
  $("#thesis").value = cell.thesis;
  $("#antithesis").value = cell.antithesis;
  $("#synthesis").value = cell.synthesis;
}

async function createGrid(event) {
  event.preventDefault();
  try {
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
importInput.addEventListener("change", () => importInput.files?.[0] && importGrid(importInput.files[0]));

for (const input of [$("#rows"), $("#columns")]) {
  input.max = String(MAX_GRID_SIDE);
}

workspace = await GridWorkspace.create({ title: "Release Review", rows: 3, columns: 3, author: $("#author").value });
render();
status("Ready. Create a grid or select a cell to begin a thesis → antithesis → synthesis flow.");
