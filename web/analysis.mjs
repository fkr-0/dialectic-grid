export const ANALYSIS_SCHEMA = "dialectic-grid/argument-analysis-v1";
export const LOCAL_ANALYSIS_ENGINE = "dialectic-grid-local-argument-analysis";
export const LOCAL_ANALYSIS_VERSION = "1.0.0";

const FIELDS = ["thesis", "antithesis", "synthesis"];
const MAX_PROVIDER_ITEMS = 80;
const MAX_PROVIDER_TEXT = 4000;
const MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024;
const STOP_WORDS = new Set([
  "a", "an", "and", "are", "as", "at", "be", "because", "been", "but", "by",
  "for", "from", "has", "have", "he", "her", "his", "i", "if", "in", "is",
  "it", "its", "of", "on", "or", "our", "she", "that", "the", "their", "them",
  "they", "this", "to", "was", "we", "were", "will", "with", "you", "your",
]);

function clamp(value, min = 0, max = 100) {
  return Math.max(min, Math.min(max, Math.round(value)));
}

// Settles with the pending operation, or with AbortError if it is still pending at the
// deadline. It is started before abort is considered, so an already-settled result
// wins a same-tick race, while a transport that ignores the signal cannot hang.
function untilAbort(start, signal) {
  if (!signal) return Promise.resolve().then(start);
  return new Promise((resolve, reject) => {
    const aborted = () => queueMicrotask(() => reject(Object.assign(new Error("request aborted"), { name: "AbortError" })));
    const cleanup = () => signal.removeEventListener("abort", aborted);
    Promise.resolve(start()).then(
      value => { cleanup(); resolve(value); },
      error => { cleanup(); reject(error); });
    if (signal.aborted) aborted();
    else signal.addEventListener("abort", aborted, { once: true });
  });
}

function assertResponseSize(bytes) {
  if (bytes > MAX_PROVIDER_RESPONSE_BYTES) throw new Error("AI endpoint response is too large");
}

// Reads a byte stream up to MAX_PROVIDER_RESPONSE_BYTES and cancels it beyond that:
// an error when the whole body is needed, the leading part when only an excerpt is.
async function readStream(body, signal, { truncate = false } = {}) {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let bytes = 0;
  let text = "";
  try {
    for (;;) {
      const { done, value } = await untilAbort(() => reader.read(), signal);
      if (done) return text + decoder.decode();
      bytes += value.byteLength;
      if (truncate && bytes > MAX_PROVIDER_RESPONSE_BYTES) {
        text += decoder.decode(value.subarray(0, value.byteLength - (bytes - MAX_PROVIDER_RESPONSE_BYTES)), { stream: true });
        Promise.resolve(reader.cancel()).catch(() => {});
        return text;
      }
      assertResponseSize(bytes);
      text += decoder.decode(value, { stream: true });
    }
  } catch (error) {
    Promise.resolve(reader.cancel()).catch(() => {});
    throw error;
  }
}

async function readProviderBody(response, signal) {
  if (typeof response.body?.getReader === "function") return readStream(response.body, signal);
  // Injected transports without a stream can only be measured after the read.
  const text = typeof response.text === "function"
    ? await untilAbort(() => response.text(), signal)
    : JSON.stringify(await untilAbort(() => response.json(), signal));
  assertResponseSize(new TextEncoder().encode(text).byteLength);
  return text;
}

function normalizeSpace(value) {
  return String(value ?? "").replace(/\s+/g, " ").trim();
}

function excerpt(value, max = 220) {
  const text = normalizeSpace(value);
  return text.length <= max ? text : text.slice(0, max - 1).trimEnd() + "…";
}

function splitSentences(value) {
  const text = normalizeSpace(value);
  if (!text) return [];
  return text
    .split(/(?<=[.!?])\s+(?=[A-Z0-9"'(])|[\r\n]+/)
    .map(normalizeSpace)
    .filter(Boolean);
}

function tokens(value) {
  return normalizeSpace(value)
    .toLowerCase()
    .match(/[a-z0-9][a-z0-9'-]*/g)?.filter((token) => token.length > 2 && !STOP_WORDS.has(token)) ?? [];
}

function tokenSet(value) {
  return new Set(tokens(value));
}

function overlapRatio(left, right) {
  const a = tokenSet(left);
  const b = tokenSet(right);
  if (!a.size || !b.size) return 0;
  let intersection = 0;
  for (const token of a) if (b.has(token)) intersection += 1;
  return intersection / Math.min(a.size, b.size);
}

function assertSnapshot(snapshot) {
  if (!snapshot || typeof snapshot !== "object" || Array.isArray(snapshot)) throw new Error("analysis snapshot is invalid");
  if (typeof snapshot.title !== "string" || !snapshot.title.trim()) throw new Error("analysis snapshot title is invalid");
  if (!Number.isInteger(snapshot.rows) || snapshot.rows < 1) throw new Error("analysis snapshot rows are invalid");
  if (!Number.isInteger(snapshot.columns) || snapshot.columns < 1) throw new Error("analysis snapshot columns are invalid");
  if (!Number.isInteger(snapshot.revision) || snapshot.revision < 0) throw new Error("analysis snapshot revision is invalid");
  if (!Array.isArray(snapshot.cells) || snapshot.cells.length !== snapshot.rows * snapshot.columns) {
    throw new Error("analysis snapshot cell count does not match dimensions");
  }
  snapshot.cells.forEach((cell, index) => {
    if (!cell || typeof cell !== "object" || Array.isArray(cell)) throw new Error("analysis cell " + (index + 1) + " is invalid");
    for (const field of FIELDS) {
      if (typeof cell[field] !== "string") throw new Error("analysis cell " + (index + 1) + " " + field + " is invalid");
    }
  });
}

function classifyClaim(text) {
  return {
    causal: /\b(because|caus(?:e|es|ed|ing)|therefore|thus|hence|leads? to|results? in|due to|responsible for)\b/i.test(text),
    normative: /\b(should|must|ought|need(?:s)? to|better|worse|fair|unfair|right|wrong|acceptable|unacceptable)\b/i.test(text),
    universal: /\b(all|always|never|everyone|everybody|nobody|no one|none|only|every)\b/i.test(text),
    quantitative: /(?:\b\d+(?:\.\d+)?\s*%|\b\d{2,}\b|\bmajority\b|\bminority\b|\bmost\b|\bfewer\b|\bmore than\b|\bless than\b)/i.test(text),
    comparative: /\b(more|less|better|worse|higher|lower|stronger|weaker|faster|slower|safer|riskier)\b/i.test(text),
  };
}

export function assessEvidence(text) {
  const value = normalizeSpace(text);
  if (!value) {
    return {
      score: 0,
      quality: "none",
      signals: [],
      cautions: ["No evidence-bearing text is present."],
    };
  }

  let score = 5;
  const signals = [];
  const cautions = [];
  const add = (points, label) => {
    score += points;
    signals.push(label);
  };

  if (/https?:\/\/\S+/i.test(value)) add(28, "verifiable URL");
  if (/\b10\.\d{4,9}\/[-._;()/:a-z0-9]+\b/i.test(value)) add(28, "DOI-style identifier");
  if (/\[[0-9]{1,3}\]/.test(value) || /\([A-Z][A-Za-z-]+,\s*20\d{2}\)/.test(value)) add(18, "citation marker");
  if (/\b(?:19|20)\d{2}\b/.test(value)) add(8, "specific year");
  if (/\b\d+(?:\.\d+)?\s*%|\bn\s*=\s*\d+\b/i.test(value)) add(14, "quantitative detail");
  if (/\b(according to|study|studies|report|survey|dataset|source|evidence|measured|measurement|experiment|trial|analysis found)\b/i.test(value)) {
    add(13, "source or method attribution");
  }
  if (/\b(sample|method|methodology|confidence interval|control group|baseline|denominator)\b/i.test(value)) add(10, "methodological detail");
  if (/"[^"]{12,}"/.test(value) || /“[^”]{12,}”/.test(value)) add(5, "quoted material");

  if (/\b(experts say|scientists say|studies show|research proves|everyone knows|it is known)\b/i.test(value)
      && !/https?:\/\/|\[[0-9]{1,3}\]|\([A-Z][A-Za-z-]+,\s*20\d{2}\)/i.test(value)) {
    score -= 14;
    cautions.push("Attribution is vague or not directly traceable.");
  }
  if (/\b(obviously|clearly|undeniably|certainly|without question)\b/i.test(value)) {
    score -= 6;
    cautions.push("Confidence language is not evidence by itself.");
  }

  score = clamp(score);
  const quality = score >= 70 ? "strong" : score >= 45 ? "moderate" : score >= 20 ? "weak" : "none";
  if (score < 45 && !signals.length) cautions.push("No concrete citation, measurement, or source cue was detected.");
  return { score, quality, signals, cautions };
}

function circularReasoningFinding(text) {
  const match = normalizeSpace(text).match(/^(.{8,}?)\s+because\s+(.{8,})$/i);
  if (!match) return null;
  if (overlapRatio(match[1], match[2]) < 0.58) return null;
  return {
    code: "circular-reasoning",
    name: "Possible circular reasoning",
    confidence: 0.62,
    explanation: "The stated reason substantially repeats the claim instead of adding independent support.",
  };
}

export function detectFallacies(text) {
  const value = normalizeSpace(text);
  if (!value) return [];
  const findings = [];
  const add = (code, name, confidence, explanation, pattern) => {
    if (pattern.test(value)) findings.push({ code, name, confidence, explanation, excerpt: excerpt(value) });
  };

  add(
    "ad-hominem",
    "Possible ad hominem",
    0.72,
    "The wording attacks a person or group rather than addressing the claim itself.",
    /\b(you|he|she|they|opponent|critic|supporter)s?\b.{0,55}\b(idiot|stupid|moron|liar|ignorant|clown|corrupt|pathetic|incompetent)\b|\b(idiot|stupid|moron|liar|ignorant|clown|pathetic)\b.{0,55}\b(you|he|she|they|opponent|critic|supporter)s?\b/i,
  );
  add(
    "false-dilemma",
    "Possible false dilemma",
    0.68,
    "The wording may present two options as exhaustive without establishing that other alternatives are impossible.",
    /\beither\b.{2,140}\bor\b|\bonly (?:choice|option|two choices|two options)\b|\bif (?:we|you|they) (?:do not|don't).{2,80}\bthen\b/i,
  );
  add(
    "straw-man",
    "Possible straw man",
    0.56,
    "An opposing position is summarized with dismissive wording; compare it with the strongest version of that position.",
    /\b(opponents?|critics?|supporters?|they)\s+(?:say|claim|believe|want|think)\b.{0,120}\b(absurd|ridiculous|obvious(?:ly)?|simply|just)\b/i,
  );
  add(
    "bandwagon",
    "Possible bandwagon appeal",
    0.66,
    "Popularity or widespread belief is being used as support for the conclusion.",
    /\b(everyone knows|everybody knows|most people agree|everyone agrees|widely believed|popular opinion|millions of people can't be wrong)\b/i,
  );
  add(
    "appeal-to-authority",
    "Possible unsupported appeal to authority",
    0.6,
    "A broad authority claim is used without enough information to assess the source, method, or relevance.",
    /\b(experts say|scientists say|authorities say|research proves|studies show)\b/i,
  );
  add(
    "slippery-slope",
    "Possible slippery slope",
    0.58,
    "The argument predicts an escalating chain of consequences without showing the intermediate links.",
    /\bif\b.{3,120}\bthen\b.{3,140}\b(inevitably|eventually|soon|automatically|will (?:inevitably )?lead to|must result in)\b/i,
  );
  add(
    "post-hoc",
    "Possible post hoc inference",
    0.55,
    "Sequence in time may be treated as proof of causation; alternative causes should be tested.",
    /\bafter\b.{3,120}\b(?:therefore|thus|so|which proves|caused)\b/i,
  );
  add(
    "burden-of-proof",
    "Possible burden-of-proof shift",
    0.74,
    "The claim asks critics to disprove it instead of supplying support for the claim.",
    /\b(prove me wrong|prove us wrong|unless you can disprove|cannot prove (?:this|it) false)\b/i,
  );

  const classes = classifyClaim(value);
  const evidence = assessEvidence(value);
  if (classes.universal && evidence.score < 30) {
    findings.push({
      code: "hasty-generalization",
      name: "Possible hasty generalization",
      confidence: 0.54,
      explanation: "A broad or universal claim appears without concrete evidence or stated boundary conditions.",
      excerpt: excerpt(value),
    });
  }

  const circular = circularReasoningFinding(value);
  if (circular) findings.push({ ...circular, excerpt: excerpt(value) });

  const seen = new Set();
  return findings.filter((finding) => {
    if (seen.has(finding.code)) return false;
    seen.add(finding.code);
    return true;
  });
}

function looksLikeClaim(sentence) {
  const value = normalizeSpace(sentence);
  if (value.length < 14) return false;
  return /\b(is|are|was|were|will|would|should|must|causes?|leads?|means?|proves?|shows?|makes?|prevents?|increases?|decreases?|better|worse|more|less|all|always|never|most)\b/i.test(value);
}

function unsupportedClaims(text, field) {
  return splitSentences(text)
    .filter(looksLikeClaim)
    .map((sentence) => ({ sentence, evidence: assessEvidence(sentence), classes: classifyClaim(sentence) }))
    .filter((item) => item.evidence.score < 32)
    .map((item) => ({
      field,
      excerpt: excerpt(item.sentence),
      reason: item.classes.quantitative
        ? "A quantitative claim lacks a traceable source, measurement, or denominator."
        : item.classes.causal
          ? "A causal claim lacks a traceable source or explanation of alternative causes."
          : item.classes.universal
            ? "A broad claim lacks evidence or stated boundary conditions."
            : "The claim is asserted without a concrete evidence cue.",
      evidenceScore: item.evidence.score,
    }));
}

function relationFindings(cell) {
  const thesis = normalizeSpace(cell.thesis);
  const antithesis = normalizeSpace(cell.antithesis);
  const synthesis = normalizeSpace(cell.synthesis);
  const findings = [];

  if (thesis && !antithesis) {
    findings.push({ code: "missing-antithesis", message: "The thesis has no explicit counter-position." });
  }
  if ((thesis || antithesis) && !synthesis) {
    findings.push({ code: "missing-synthesis", message: "The cell does not yet reconcile or frame the tension." });
  }
  if (thesis && antithesis && overlapRatio(thesis, antithesis) < 0.08) {
    findings.push({
      code: "counterpoint-relevance",
      message: "The antithesis shares little substantive vocabulary with the thesis; check whether it answers the same claim.",
    });
  }
  if (thesis && antithesis && synthesis) {
    const thesisOverlap = overlapRatio(thesis, synthesis);
    const antithesisOverlap = overlapRatio(antithesis, synthesis);
    if (thesisOverlap < 0.08 || antithesisOverlap < 0.08) {
      findings.push({
        code: "synthesis-coverage",
        message: "The synthesis may not preserve material from both sides of the dialectic.",
      });
    }
    if (overlapRatio(thesis, synthesis) > 0.84 && antithesisOverlap < 0.2) {
      findings.push({
        code: "synthesis-restatement",
        message: "The synthesis closely restates the thesis while incorporating little of the antithesis.",
      });
    }
  }
  return findings;
}

function strengthForCell(cell, layerEvidence, fallacies, structureFindings) {
  let completeness = 0;
  if (normalizeSpace(cell.thesis)) completeness += 20;
  if (normalizeSpace(cell.antithesis)) completeness += 10;
  if (normalizeSpace(cell.synthesis)) completeness += 10;

  const populatedEvidence = FIELDS
    .filter((field) => normalizeSpace(cell[field]))
    .map((field) => layerEvidence[field].score);
  const evidence = populatedEvidence.length
    ? Math.round(populatedEvidence.reduce((sum, score) => sum + score, 0) / populatedEvidence.length * 0.3)
    : 0;
  const reasoning = clamp(30 - fallacies.length * 6 - structureFindings.length * 4, 0, 30);
  const synthesis = normalizeSpace(cell.synthesis)
    ? clamp(10 + overlapRatio(cell.thesis, cell.synthesis) * 5 + overlapRatio(cell.antithesis, cell.synthesis) * 5, 0, 20)
    : 0;
  const score = clamp(completeness + evidence + reasoning + synthesis);
  return {
    score,
    label: score >= 80 ? "well-supported" : score >= 60 ? "developing" : score >= 35 ? "weak" : "incomplete",
    components: { completeness, evidence, reasoning, synthesis },
    note: "Heuristic score: structure, evidence cues, detected reasoning risks, and thesis/counterpoint integration. It is not a truth rating.",
  };
}

function counterargumentsFor(text) {
  const claim = normalizeSpace(text);
  if (!claim) return [];
  const classes = classifyClaim(claim);
  const lead = "For “" + excerpt(claim, 135) + "”: ";
  const suggestions = [];

  if (classes.causal) {
    suggestions.push(lead + "ask whether the observed effect could be explained by a confounder, reverse causation, selection effects, or a common cause.");
  }
  if (classes.quantitative || classes.comparative) {
    suggestions.push(lead + "challenge the baseline, denominator, measurement window, sample selection, and practical significance of the comparison.");
  }
  if (classes.universal) {
    suggestions.push(lead + "look for a counterexample or boundary condition that would make the universal wording too broad.");
  }
  if (classes.normative) {
    suggestions.push(lead + "surface the competing value or trade-off, then ask what principle would justify preferring this value when they conflict.");
  }
  if (/according to|experts say|scientists say|studies show|report|survey/i.test(claim)) {
    suggestions.push(lead + "test whether the cited source is authoritative for this exact question and whether its method supports the conclusion drawn.");
  }
  if (!suggestions.length) {
    suggestions.push(lead + "identify the least-supported premise and construct a plausible alternative explanation that fits the same observations.");
  }
  suggestions.push(lead + "ask what evidence would falsify or materially weaken the claim; if none is conceivable, narrow the claim until it becomes testable.");
  return Array.from(new Set(suggestions)).slice(0, 3);
}

function strengtheningSuggestionsFor(cell, layers, structureFindings, fallacies) {
  const suggestions = [];
  const unsupported = FIELDS.flatMap((field) => layers[field].unsupportedClaims);

  if (structureFindings.some((finding) => finding.code === "missing-antithesis")) {
    suggestions.push("Add the strongest plausible counter-position before treating the thesis as stress-tested.");
  }
  if (structureFindings.some((finding) => finding.code === "missing-synthesis")) {
    suggestions.push("Add a synthesis that states what survives from each side and what uncertainty remains unresolved.");
  }
  if (structureFindings.some((finding) => finding.code === "counterpoint-relevance")) {
    suggestions.push("Rewrite the antithesis so it targets the thesis's key premise or inference rather than an adjacent issue.");
  }
  if (structureFindings.some((finding) => ["synthesis-coverage", "synthesis-restatement"].includes(finding.code))) {
    suggestions.push("Revise the synthesis to incorporate a material constraint from both thesis and antithesis.");
  }
  if (unsupported.length) {
    const quantitative = unsupported.some((finding) => /quantitative/i.test(finding.reason));
    suggestions.push(
      quantitative
        ? "For quantitative claims, add a traceable source plus denominator, population, measurement window, and comparison baseline."
        : "Attach traceable evidence or an explicit reasoning chain to the least-supported claim.",
    );
  }
  if (fallacies.length) {
    suggestions.push("Rephrase the flagged reasoning so the conclusion follows from premises without relying on the detected rhetorical shortcut.");
  }

  const populatedEvidence = FIELDS.filter((field) => layers[field].text).map((field) => layers[field].evidence.score);
  const averageEvidence = populatedEvidence.length
    ? populatedEvidence.reduce((sum, score) => sum + score, 0) / populatedEvidence.length
    : 0;
  if (averageEvidence < 45 && !unsupported.length) {
    suggestions.push("Add a source, measurement, example, or falsifiable observation that a reader can independently inspect.");
  }
  if (!suggestions.length && FIELDS.some((field) => normalizeSpace(cell[field]))) {
    suggestions.push("State the key premise and one condition that would falsify or materially weaken it.");
  }
  return Array.from(new Set(suggestions)).slice(0, 5);
}

function analyzeLayer(text, field) {
  const normalized = normalizeSpace(text);
  const evidence = assessEvidence(normalized);
  return {
    field,
    text: normalized,
    evidence,
    unsupportedClaims: unsupportedClaims(normalized, field),
    fallacies: detectFallacies(normalized).map((finding) => ({ ...finding, field })),
  };
}

function analyzeCell(cell, index, columns) {
  const row = Math.floor(index / columns) + 1;
  const column = (index % columns) + 1;
  const layers = Object.fromEntries(FIELDS.map((field) => [field, analyzeLayer(cell[field], field)]));
  const layerEvidence = Object.fromEntries(FIELDS.map((field) => [field, layers[field].evidence]));
  const populatedEvidence = FIELDS.filter((field) => layers[field].text).map((field) => layerEvidence[field].score);
  const fallacies = FIELDS.flatMap((field) => layers[field].fallacies);
  const unsupported = FIELDS.flatMap((field) => layers[field].unsupportedClaims);
  const structureFindings = relationFindings(cell);
  const strength = strengthForCell(cell, layerEvidence, fallacies, structureFindings);
  const counterarguments = counterargumentsFor(cell.thesis || cell.synthesis || cell.antithesis);
  const strengtheningSuggestions = strengtheningSuggestionsFor(cell, layers, structureFindings, fallacies);

  return {
    index,
    coordinate: { row, column },
    populated: FIELDS.some((field) => normalizeSpace(cell[field])),
    layers,
    structure: {
      findings: structureFindings,
      unsupportedClaims: unsupported,
    },
    fallacies,
    evidence: {
      score: populatedEvidence.length
        ? clamp(populatedEvidence.reduce((sum, score) => sum + score, 0) / populatedEvidence.length)
        : 0,
      byLayer: layerEvidence,
    },
    strength,
    counterarguments,
    strengtheningSuggestions,
  };
}

function summarize(cells) {
  const populated = cells.filter((cell) => cell.populated);
  if (!populated.length) return "No populated arguments are available for analysis.";
  const unsupported = populated.reduce((sum, cell) => sum + cell.structure.unsupportedClaims.length, 0);
  const fallacies = populated.reduce((sum, cell) => sum + cell.fallacies.length, 0);
  const missingCounterpoints = populated.filter((cell) => cell.structure.findings.some((finding) => finding.code === "missing-antithesis")).length;
  const missingSyntheses = populated.filter((cell) => cell.structure.findings.some((finding) => finding.code === "missing-synthesis")).length;
  const average = Math.round(populated.reduce((sum, cell) => sum + cell.strength.score, 0) / populated.length);
  return [
    populated.length + " populated cell" + (populated.length === 1 ? "" : "s") + " analyzed.",
    unsupported + " unsupported-claim signal" + (unsupported === 1 ? "" : "s") + " and " + fallacies + " possible fallacy signal" + (fallacies === 1 ? "" : "s") + " detected.",
    missingCounterpoints + " cell" + (missingCounterpoints === 1 ? "" : "s") + " lack an explicit antithesis; " + missingSyntheses + " lack a synthesis.",
    "Average heuristic argument-strength score: " + average + "/100.",
  ].join(" ");
}

function sanitizeProviderArray(value, label) {
  if (!Array.isArray(value)) throw new Error("AI provider " + label + " must be an array");
  return value.slice(0, MAX_PROVIDER_ITEMS).map((item, index) => {
    if (typeof item === "string") return excerpt(item, MAX_PROVIDER_TEXT);
    if (!item || typeof item !== "object" || Array.isArray(item)) {
      return { note: label + " item " + (index + 1) + " was not structured text." };
    }
    const clean = {};
    for (const [key, raw] of Object.entries(item).slice(0, 20)) {
      if (typeof raw === "string") clean[key] = excerpt(raw, MAX_PROVIDER_TEXT);
      else if (typeof raw === "number" || typeof raw === "boolean" || raw === null) clean[key] = raw;
    }
    return clean;
  });
}

function sanitizeProviderResult(value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("AI provider returned an invalid analysis object");
  const allowed = ["summary", "unsupportedClaims", "fallacies", "counterarguments", "evidenceAssessment", "strengtheningSuggestions"];
  if (Object.keys(value).some((key) => !allowed.includes(key))) throw new Error("AI provider returned unexpected fields");
  if (typeof value.summary !== "string") throw new Error("AI provider summary must be text");
  if (allowed.slice(1).some((key) => !Object.hasOwn(value, key))) throw new Error("AI provider response is missing fields");
  return {
    summary: excerpt(value.summary, MAX_PROVIDER_TEXT),
    unsupportedClaims: sanitizeProviderArray(value.unsupportedClaims, "unsupportedClaims"),
    fallacies: sanitizeProviderArray(value.fallacies, "fallacies"),
    counterarguments: sanitizeProviderArray(value.counterarguments, "counterarguments"),
    evidenceAssessment: sanitizeProviderArray(value.evidenceAssessment, "evidenceAssessment"),
    strengtheningSuggestions: sanitizeProviderArray(value.strengtheningSuggestions, "strengtheningSuggestions"),
  };
}

export async function analyzeGrid(snapshot, { provider = null, now = () => new Date().toISOString() } = {}) {
  assertSnapshot(snapshot);
  const cells = snapshot.cells.map((cell, index) => analyzeCell(cell, index, snapshot.columns));
  const populated = cells.filter((cell) => cell.populated);
  const report = {
    schema: ANALYSIS_SCHEMA,
    generatedAt: now(),
    engine: {
      name: LOCAL_ANALYSIS_ENGINE,
      version: LOCAL_ANALYSIS_VERSION,
      mode: provider ? "hybrid-api" : "local",
      limitations: [
        "Local fallacy detection is lexical and reports possible patterns, not definitive logical judgments.",
        "Evidence scoring measures traceability cues, not whether a source is true, reputable, or correctly interpreted.",
        "Argument strength is a transparent heuristic score and must not be treated as an objective truth rating.",
      ],
    },
    grid: {
      title: snapshot.title,
      rows: snapshot.rows,
      columns: snapshot.columns,
      revision: snapshot.revision,
      populatedCells: populated.length,
    },
    totals: {
      cells: snapshot.cells.length,
      populatedCells: populated.length,
      unsupportedClaims: cells.reduce((sum, cell) => sum + cell.structure.unsupportedClaims.length, 0),
      possibleFallacies: cells.reduce((sum, cell) => sum + cell.fallacies.length, 0),
      counterarguments: cells.reduce((sum, cell) => sum + cell.counterarguments.length, 0),
      strengtheningSuggestions: cells.reduce((sum, cell) => sum + cell.strengtheningSuggestions.length, 0),
      averageStrength: populated.length
        ? Math.round(populated.reduce((sum, cell) => sum + cell.strength.score, 0) / populated.length)
        : 0,
      averageEvidence: populated.length
        ? Math.round(populated.reduce((sum, cell) => sum + cell.evidence.score, 0) / populated.length)
        : 0,
    },
    summary: summarize(cells),
    cells,
    semanticProvider: null,
  };

  if (provider) {
    try {
      if (typeof provider.analyze !== "function") throw new Error("AI provider must expose an analyze function");
      report.semanticProvider = sanitizeProviderResult(await provider.analyze({ snapshot, localReport: report }));
    } catch (error) {
      report.semanticProvider = null;
      report.providerError = "Remote analysis unavailable; local results preserved (" +
        (error instanceof Error && error.message === "AI endpoint timed out" ? "timeout" : "invalid response or connection failure") + ").";
      report.engine.mode = "local";
    }
  }
  return report;
}

function endpointForChatCompletions(endpoint) {
  const url = new URL(endpoint);
  if (url.protocol !== "https:" && !(url.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname))) {
    throw new Error("AI endpoint requires HTTPS except for loopback");
  }
  if (url.username || url.password || url.search || url.hash) throw new Error("AI endpoint must not contain credentials, query or fragment");
  const path = url.pathname.replace(/\/+$/, "");
  if (!path.endsWith("/chat/completions")) url.pathname = (path || "") + "/chat/completions";
  return url.toString();
}

function providerPrompt(snapshot, localReport) {
  return [
    "Analyze the Dialectic Grid as an argument map.",
    "Return JSON only with keys: summary, unsupportedClaims, fallacies, counterarguments, evidenceAssessment, strengtheningSuggestions.",
    "Each array should contain concise structured objects. Mark fallacies as possible, explain uncertainty, and do not invent citations.",
    "Do not replace the local heuristic score. Focus on semantic relationships the lexical baseline may miss.",
    "",
    "GRID:",
    JSON.stringify(snapshot),
    "",
    "LOCAL BASELINE:",
    JSON.stringify({
      summary: localReport.summary,
      totals: localReport.totals,
      cells: localReport.cells.map((cell) => ({
        coordinate: cell.coordinate,
        strength: cell.strength,
        structure: cell.structure,
        fallacies: cell.fallacies,
      })),
    }),
  ].join("\n");
}

function extractAssistantContent(payload) {
  const content = payload?.choices?.[0]?.message?.content;
  if (typeof content === "string") return content;
  if (Array.isArray(content)) {
    return content.map((item) => typeof item?.text === "string" ? item.text : "").join("");
  }
  throw new Error("AI endpoint response did not contain assistant content");
}

function parseJsonObject(text) {
  const trimmed = String(text).trim();
  if (trimmed.length > MAX_PROVIDER_RESPONSE_BYTES) throw new Error("AI endpoint response is too large");
  try { return JSON.parse(trimmed); }
  catch { throw new Error("AI endpoint returned non-JSON content"); }
}

export function createOpenAICompatibleProvider({
  endpoint,
  model,
  apiKey = "",
  fetchImpl = globalThis.fetch,
  timeoutMs = 30000,
} = {}) {
  if (typeof endpoint !== "string" || !endpoint.trim()) throw new Error("AI endpoint is required");
  if (typeof model !== "string" || !model.trim()) throw new Error("AI model is required");
  if (typeof fetchImpl !== "function") throw new Error("fetch is unavailable for AI analysis");
  if (!Number.isFinite(timeoutMs) || timeoutMs < 1 || timeoutMs > 120000) throw new Error("AI timeout is invalid");
  const url = endpointForChatCompletions(endpoint);
  const normalizedModel = model.trim();

  return {
    name: "openai-compatible",
    async analyze({ snapshot, localReport }) {
      const controller = typeof AbortController === "function" ? new AbortController() : null;
      const timer = controller ? setTimeout(() => controller.abort(), timeoutMs) : null;
      try {
        const headers = { "content-type": "application/json" };
        if (apiKey) headers.authorization = "Bearer " + apiKey;
        const response = await untilAbort(() => fetchImpl(url, {
          method: "POST",
          headers,
          signal: controller?.signal,
          body: JSON.stringify({
            model: normalizedModel,
            temperature: 0.2,
            response_format: { type: "json_object" },
            messages: [
              {
                role: "system",
                content: "You are an argument-analysis assistant. Distinguish observation from inference, flag uncertainty, and never fabricate evidence.",
              },
              { role: "user", content: providerPrompt(snapshot, localReport) },
            ],
          }),
        }), controller?.signal);
        if (!response?.ok) {
          let detail = "";
          try {
            const text = typeof response.body?.getReader === "function"
              ? await readStream(response.body, controller?.signal, { truncate: true })
              : await untilAbort(() => response.text(), controller?.signal);
            detail = excerpt(text, 240);
          } catch {
            detail = "";
          }
          throw new Error("AI endpoint failed with HTTP " + response?.status + (detail ? ": " + detail : ""));
        }
        const raw = await readProviderBody(response, controller?.signal);
        const payload = JSON.parse(raw);
        return parseJsonObject(extractAssistantContent(payload));
      } catch (error) {
        if (error?.name === "AbortError") throw new Error("AI endpoint timed out");
        throw error;
      } finally {
        if (timer) clearTimeout(timer);
      }
    },
  };
}

function markdownText(value) {
  return normalizeSpace(value).replace(/\|/g, "\\|");
}

export function analysisReportToJson(report) {
  if (!report || report.schema !== ANALYSIS_SCHEMA) throw new Error("unsupported analysis report");
  return JSON.stringify(report, null, 2) + "\n";
}

export function analysisReportToMarkdown(report) {
  if (!report || report.schema !== ANALYSIS_SCHEMA) throw new Error("unsupported analysis report");
  const lines = [
    "# Argument analysis — " + markdownText(report.grid.title),
    "",
    "- Schema: " + report.schema,
    "- Generated: " + report.generatedAt,
    "- Engine: " + report.engine.name + " " + report.engine.version + " (" + report.engine.mode + ")",
    "- Grid revision: " + report.grid.revision,
    "- Populated cells: " + report.grid.populatedCells + "/" + report.totals.cells,
    "- Average strength: " + report.totals.averageStrength + "/100",
    "- Average evidence: " + report.totals.averageEvidence + "/100",
    "- Unsupported-claim signals: " + report.totals.unsupportedClaims,
    "- Possible fallacy signals: " + report.totals.possibleFallacies,
    "",
    "## Summary",
    "",
    report.summary,
    "",
    "> Scores and fallacy signals are heuristic analysis aids, not truth judgments.",
    "",
  ];

  for (const cell of report.cells.filter((entry) => entry.populated)) {
    lines.push(
      "## Cell " + cell.coordinate.row + "," + cell.coordinate.column,
      "",
      "- Strength: " + cell.strength.score + "/100 (" + cell.strength.label + ")",
      "- Evidence: " + cell.evidence.score + "/100",
      "",
    );
    for (const field of FIELDS) {
      const layer = cell.layers[field];
      if (!layer.text) continue;
      lines.push("### " + field[0].toUpperCase() + field.slice(1), "", layer.text, "");
    }
    if (cell.structure.findings.length) {
      lines.push("### Structure findings", "");
      for (const finding of cell.structure.findings) lines.push("- " + finding.message);
      lines.push("");
    }
    if (cell.structure.unsupportedClaims.length) {
      lines.push("### Unsupported-claim signals", "");
      for (const finding of cell.structure.unsupportedClaims) {
        lines.push("- [" + finding.field + "] " + finding.reason + " — “" + finding.excerpt + "”");
      }
      lines.push("");
    }
    if (cell.fallacies.length) {
      lines.push("### Possible fallacies", "");
      for (const finding of cell.fallacies) {
        lines.push("- " + finding.name + " (" + Math.round(finding.confidence * 100) + "% signal): " + finding.explanation);
      }
      lines.push("");
    }
    if (cell.counterarguments.length) {
      lines.push("### Counterargument prompts", "");
      for (const suggestion of cell.counterarguments) lines.push("- " + suggestion);
      lines.push("");
    }
    if (cell.strengtheningSuggestions.length) {
      lines.push("### Strengthening moves", "");
      for (const suggestion of cell.strengtheningSuggestions) lines.push("- " + suggestion);
      lines.push("");
    }
  }

  if (report.semanticProvider) {
    lines.push("## Optional semantic provider", "");
    if (report.semanticProvider.summary) lines.push(report.semanticProvider.summary, "");
    for (const [key, value] of Object.entries(report.semanticProvider)) {
      if (key === "summary" || !Array.isArray(value) || !value.length) continue;
      lines.push("### " + key, "");
      for (const item of value) {
        lines.push("- " + (typeof item === "string" ? item : JSON.stringify(item)));
      }
      lines.push("");
    }
  }

  lines.push("## Analysis limitations", "");
  for (const limitation of report.engine.limitations) lines.push("- " + limitation);
  return lines.join("\n") + "\n";
}
