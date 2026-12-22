export const WEB_SCHEMA = "dialectic-grid/web-v2";
export const LEGACY_WEB_SCHEMA = "dialectic-grid/web-v1";
export const MAX_GRID_SIDE = 24;
export const MAX_CELL_TEXT = 4000;
const ZERO_HASH = "0".repeat(64);

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}

function validateChangeFields(change) {
  const fields = CHANGE_FIELDS[change?.kind];
  if (!fields) throw new Error(`unsupported audit change '${change?.kind ?? "missing"}'`);
  assertExactFields(change, fields, `audit ${change.kind} change`);
}

function assertText(value, label, { allowEmpty = false, max = MAX_CELL_TEXT } = {}) {
  if (typeof value !== "string") throw new Error(`${label} must be text`);
  if (!allowEmpty && value.trim() === "") throw new Error(`${label} is required`);
  if (value.length > max) throw new Error(`${label} exceeds ${max} characters`);
  if (/\0/.test(value)) throw new Error(`${label} contains a forbidden NUL character`);
}

function assertDimension(value, label) {
  if (!Number.isInteger(value) || value < 1 || value > MAX_GRID_SIDE) {
    throw new Error(`${label} must be an integer 1..${MAX_GRID_SIDE}`);
  }
}

function blankCell() {
  return { thesis: "", antithesis: "", synthesis: "" };
}

function validateCell(cell) {
  if (!cell || typeof cell !== "object" || Array.isArray(cell)) throw new Error("cell is invalid");
  assertExactFields(cell, ["thesis", "antithesis", "synthesis"], "cell");
  for (const field of ["thesis", "antithesis", "synthesis"]) {
    assertText(cell[field], `cell ${field}`, { allowEmpty: true });
  }
  return { thesis: cell.thesis, antithesis: cell.antithesis, synthesis: cell.synthesis };
}

function cellHasContent(cell) {
  return ["thesis", "antithesis", "synthesis"].some((field) => cell[field].trim() !== "");
}

function validateResizeDimensions(raw, label) {
  assertExactFields(raw, ["rows", "columns"], label);
  assertDimension(raw.rows, `${label} rows`);
  assertDimension(raw.columns, `${label} columns`);
  return { rows: raw.rows, columns: raw.columns };
}

function resizedGrid(grid, rows, columns) {
  assertDimension(rows, "rows");
  assertDimension(columns, "columns");
  const cells = Array.from({ length: rows * columns }, blankCell);
  for (let row = 0; row < grid.rows; row += 1) {
    for (let column = 0; column < grid.columns; column += 1) {
      const cell = grid.cells[row * grid.columns + column];
      if (row < rows && column < columns) {
        cells[row * columns + column] = validateCell(cell);
      } else if (cellHasContent(cell)) {
        throw new Error("cannot shrink grid across non-empty cells; clear or move those cells first");
      }
    }
  }
  return { ...grid, rows, columns, cells };
}

function markdownTable(value) {
  return value.replace(/[\r\n]+/g, " ").replace(/\\/g, "\\\\").replace(/\|/g, "\\|").trim();
}

function markdownHeading(value) {
  return value.replace(/[\r\n]+/g, " ").replace(/([\\`*_{}\[\]()#+.!|>~-])/g, "\\$1").trim();
}

function markdownLiteral(value) {
  return value.split(/\r\n|\r|\n/).map((line) => `    ${line}`).join("\n");
}

function canonicalAuditPayload(record) {
  return JSON.stringify({
    sequence: record.sequence,
    timestamp: record.timestamp,
    author: record.author,
    description: record.description,
    change: record.change,
    previousHash: record.previousHash,
  });
}

async function sha256(text) {
  if (!globalThis.crypto?.subtle) throw new Error("Web Crypto SHA-256 is unavailable");
  const bytes = new TextEncoder().encode(text);
  const digest = new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes));
  return Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

const AUDIT_RECORD_FIELDS = ["sequence", "timestamp", "author", "description", "change", "previousHash", "hash"];
const CHANGE_FIELDS = {
  "create-grid": ["kind", "grid"],
  "edit-cell": ["kind", "index", "before", "after", "baseRevision", "revision"],
  "resize-grid": ["kind", "before", "after", "baseRevision", "revision"],
};

function assertExactFields(value, expected, label) {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error(`${label} is invalid`);
  const actual = Object.keys(value).sort();
  const wanted = [...expected].sort();
  if (actual.length !== wanted.length || actual.some((field, index) => field !== wanted[index])) {
    throw new Error(`${label} fields are invalid`);
  }
}

function freezeRecord(record) {
  Object.freeze(record.change);
  return Object.freeze(record);
}

export class AuditTrail {
  #records = [];

  static async fromRecords(records) {
    if (!Array.isArray(records)) throw new Error("provenance must be an array");
    const trail = new AuditTrail();
    trail.#records = records.map((record, index) => {
      assertExactFields(record, AUDIT_RECORD_FIELDS, `audit record ${index + 1}`);
      return freezeRecord(clone(record));
    });
    await trail.verify();
    return trail;
  }

  get length() {
    return this.#records.length;
  }

  get chainTip() {
    return this.#records.at(-1)?.hash ?? ZERO_HASH;
  }

  records() {
    return clone(this.#records);
  }

  async append({ timestamp = new Date().toISOString(), author, description, change }) {
    assertText(timestamp, "audit timestamp", { max: 64 });
    if (Number.isNaN(Date.parse(timestamp))) throw new Error("audit timestamp must be ISO-8601 compatible");
    assertText(author, "audit author", { max: 64 });
    assertText(description, "audit change description", { max: 512 });
    if (!change || typeof change !== "object" || Array.isArray(change)) throw new Error("audit change is invalid");
    validateChangeFields(change);
    const record = {
      sequence: this.#records.length + 1,
      timestamp,
      author,
      description,
      change: clone(change),
      previousHash: this.chainTip,
      hash: "",
    };
    record.hash = await sha256(canonicalAuditPayload(record));
    this.#records.push(freezeRecord(record));
    return clone(record);
  }

  async verify() {
    let previousHash = ZERO_HASH;
    for (let index = 0; index < this.#records.length; index += 1) {
      const record = this.#records[index];
      const expectedSequence = index + 1;
      if (record.sequence !== expectedSequence) throw new Error(`audit sequence ${record.sequence} is not append-only`);
      assertText(record.timestamp, "audit timestamp", { max: 64 });
      if (Number.isNaN(Date.parse(record.timestamp))) throw new Error(`audit record ${record.sequence} timestamp is invalid`);
      assertText(record.author, "audit author", { max: 64 });
      assertText(record.description, "audit change description", { max: 512 });
      validateChangeFields(record.change);
      if (record.previousHash !== previousHash) throw new Error(`audit record ${record.sequence} predecessor hash mismatch`);
      const expectedHash = await sha256(canonicalAuditPayload(record));
      if (record.hash !== expectedHash) throw new Error(`audit record ${record.sequence} hash mismatch`);
      previousHash = record.hash;
    }
    return true;
  }

  async jsonl() {
    await this.verify();
    return this.#records.map((record) => JSON.stringify(record)).join("\n") + (this.#records.length ? "\n" : "");
  }
}

export class GridWorkspace {
  #grid;
  #audit;
  #tail = Promise.resolve();

  // Mutations hash asynchronously, so they and the reads that verify them run one at a time.
  #serialize(task) {
    const result = this.#tail.then(task);
    this.#tail = result.catch(() => {});
    return result;
  }

  constructor(grid, audit) {
    this.#grid = grid;
    this.#audit = audit;
  }

  static async create({ title = "Untitled Grid", rows = 3, columns = 3, author = "local-player", timestamp } = {}) {
    assertText(title, "grid title", { max: 120 });
    assertDimension(rows, "rows");
    assertDimension(columns, "columns");
    assertText(author, "author", { max: 64 });
    const grid = { title, rows, columns, revision: 0, cells: Array.from({ length: rows * columns }, blankCell) };
    const audit = new AuditTrail();
    await audit.append({
      timestamp,
      author,
      description: `create grid ${rows}x${columns} '${title}'`,
      change: { kind: "create-grid", grid: clone(grid) },
    });
    return new GridWorkspace(grid, audit);
  }

  static async importDocument(document) {
    const supportedSchema = document?.schema === WEB_SCHEMA || document?.schema === LEGACY_WEB_SCHEMA;
    if (!document || typeof document !== "object" || !supportedSchema) throw new Error("unsupported Dialectic Grid document schema");
    assertExactFields(document, ["schema", "exportedAt", "grid", "provenance", "chainTip"], "document");
    const grid = validateGrid(document.grid);
    const audit = await AuditTrail.fromRecords(document.provenance);
    if (document.chainTip !== audit.chainTip) throw new Error("document chain tip does not match immutable provenance");
    const replayed = replayAudit(audit.records(), { allowResize: document.schema === WEB_SCHEMA });
    if (JSON.stringify(replayed) !== JSON.stringify(grid)) throw new Error("document state does not match immutable provenance replay");
    return new GridWorkspace(grid, audit);
  }

  snapshot() {
    return clone(this.#grid);
  }

  provenance() {
    return this.#audit.records();
  }

  get chainTip() {
    return this.#audit.chainTip;
  }

  async editCell(index, values, { author = "local-player", timestamp } = {}) {
    assertText(author, "author", { max: 64 });
    const after = validateCell(values);
    return this.#serialize(async () => {
      if (!Number.isInteger(index) || index < 0 || index >= this.#grid.cells.length) throw new Error("cell index is outside the grid");
      const before = clone(this.#grid.cells[index]);
      if (JSON.stringify(before) === JSON.stringify(after)) return false;
      const row = Math.floor(index / this.#grid.columns) + 1;
      const column = (index % this.#grid.columns) + 1;
      const nextRevision = this.#grid.revision + 1;
      const change = { kind: "edit-cell", index, before, after: clone(after), baseRevision: this.#grid.revision, revision: nextRevision };
      await this.#audit.append({ timestamp, author, description: `edit cell ${row},${column}`, change });
      this.#grid.cells[index] = after;
      this.#grid.revision = nextRevision;
      return true;
    });
  }

  async resize(rows, columns, { author = "local-player", timestamp } = {}) {
    assertText(author, "author", { max: 64 });
    assertDimension(rows, "rows");
    assertDimension(columns, "columns");
    return this.#serialize(async () => {
      if (rows === this.#grid.rows && columns === this.#grid.columns) return false;
      const before = { rows: this.#grid.rows, columns: this.#grid.columns };
      const after = { rows, columns };
      const next = resizedGrid(this.#grid, rows, columns);
      const nextRevision = this.#grid.revision + 1;
      const change = { kind: "resize-grid", before, after, baseRevision: this.#grid.revision, revision: nextRevision };
      await this.#audit.append({
        timestamp,
        author,
        description: `resize grid ${before.rows}x${before.columns} -> ${rows}x${columns}`,
        change,
      });
      next.revision = nextRevision;
      this.#grid = next;
      return true;
    });
  }

  async #verifyNow() {
    await this.#audit.verify();
    const replayed = replayAudit(this.#audit.records());
    if (JSON.stringify(replayed) !== JSON.stringify(this.#grid)) throw new Error("grid state diverges from provenance replay");
    return true;
  }

  async verify() {
    return this.#serialize(() => this.#verifyNow());
  }

  async exportDocument() {
    return this.#serialize(async () => {
      await this.#verifyNow();
      return { schema: WEB_SCHEMA, exportedAt: new Date().toISOString(), grid: this.snapshot(), provenance: this.provenance(), chainTip: this.chainTip };
    });
  }

  async exportJson() {
    return JSON.stringify(await this.exportDocument(), null, 2) + "\n";
  }

  async exportAuditJsonl() {
    return this.#serialize(() => this.#audit.jsonl());
  }

  async exportMarkdown() {
    const { grid, provenance: records, chainTip } = await this.exportDocument();
    const populated = grid.cells
      .map((cell, index) => ({ cell, index }))
      .filter(({ cell }) => cellHasContent(cell));
    const lines = [
      `# ${markdownHeading(grid.title)}`,
      "",
      `- Grid: ${grid.rows} × ${grid.columns}`,
      `- Revision: ${grid.revision}`,
      `- Populated cells: ${populated.length}`,
      `- Provenance records: ${records.length}`,
      `- Chain tip: \`${chainTip}\``,
      "",
    ];
    if (!populated.length) {
      lines.push("_No populated cells._", "");
    }
    for (const { cell, index } of populated) {
      const row = Math.floor(index / grid.columns) + 1;
      const column = (index % grid.columns) + 1;
      lines.push(`## Cell ${row},${column}`, "");
      for (const [label, value] of [["Thesis", cell.thesis], ["Antithesis", cell.antithesis], ["Synthesis", cell.synthesis]]) {
        lines.push(`### ${label}`, "", value.trim() ? markdownLiteral(value) : "_Empty_", "");
      }
    }
    lines.push("## Provenance", "", "| # | Timestamp | Author | Change |", "| ---: | --- | --- | --- |");
    for (const record of records) {
      lines.push(`| ${record.sequence} | ${markdownTable(record.timestamp)} | ${markdownTable(record.author)} | ${markdownTable(record.description)} |`);
    }
    return lines.join("\n") + "\n";
  }
}

function validateGrid(raw) {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) throw new Error("grid is invalid");
  assertExactFields(raw, ["title", "rows", "columns", "revision", "cells"], "grid");
  assertText(raw.title, "grid title", { max: 120 });
  assertDimension(raw.rows, "rows");
  assertDimension(raw.columns, "columns");
  if (!Number.isInteger(raw.revision) || raw.revision < 0) throw new Error("grid revision is invalid");
  if (!Array.isArray(raw.cells) || raw.cells.length !== raw.rows * raw.columns) throw new Error("grid cell count does not match dimensions");
  return { title: raw.title, rows: raw.rows, columns: raw.columns, revision: raw.revision, cells: raw.cells.map(validateCell) };
}

function replayAudit(records, { allowResize = true } = {}) {
  if (!records.length || records[0].change?.kind !== "create-grid") throw new Error("audit trail must start with grid creation");
  let grid = validateGrid(records[0].change.grid);
  if (grid.revision !== 0 || grid.cells.some(cellHasContent)) throw new Error("audit creation must start at revision zero with empty cells");
  for (const record of records.slice(1)) {
    const change = record.change;
    if (change?.kind === "edit-cell") {
      if (change.baseRevision !== grid.revision || change.revision !== grid.revision + 1) throw new Error(`audit record ${record.sequence} revision chain is invalid`);
      if (!Number.isInteger(change.index) || change.index < 0 || change.index >= grid.cells.length) throw new Error(`audit record ${record.sequence} cell index is invalid`);
      const current = grid.cells[change.index];
      if (JSON.stringify(current) !== JSON.stringify(validateCell(change.before))) throw new Error(`audit record ${record.sequence} before-state mismatch`);
      grid.cells[change.index] = validateCell(change.after);
      grid.revision = change.revision;
      continue;
    }
    if (change?.kind === "resize-grid") {
      if (!allowResize) throw new Error("legacy web-v1 documents cannot contain resize-grid provenance");
      if (change.baseRevision !== grid.revision || change.revision !== grid.revision + 1) throw new Error(`audit record ${record.sequence} revision chain is invalid`);
      const before = validateResizeDimensions(change.before, `audit record ${record.sequence} resize before`);
      const after = validateResizeDimensions(change.after, `audit record ${record.sequence} resize after`);
      if (before.rows !== grid.rows || before.columns !== grid.columns) throw new Error(`audit record ${record.sequence} resize before-state mismatch`);
      grid = resizedGrid(grid, after.rows, after.columns);
      grid.revision = change.revision;
      continue;
    }
    throw new Error(`unsupported audit change '${change?.kind ?? "missing"}'`);
  }
  return grid;
}
