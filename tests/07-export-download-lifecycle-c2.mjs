import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import test from "node:test";

// Extract the unchanged production functions; no browser, imports, or network.
const source = fs.readFileSync(new URL("../web/app.mjs", import.meta.url), "utf8");
const downloadSource = source.slice(source.indexOf("function download("), source.indexOf("\nfunction analysisProvider("));
const exportsSource = source.slice(source.indexOf("function exportAnalysisJson("), source.indexOf("\nfunction cellLabel("));
assert.ok(downloadSource.startsWith("function download("));
assert.ok(exportsSource.startsWith("function exportAnalysisJson("));

function fixture(fault = "", kind = "json") {
  const record = { nodes: [], urls: new Set(), revoked: [], scheduled: [], downloaded: [], status: [], report: { identity: "prior-sink" }, previous: ["old-file"] };
  function fail(phase) { if (fault === phase) throw new Error("injected:" + phase); }
  class BlobStub {
    constructor(parts, opts) { fail("Blob"); this.parts = parts; this.type = opts.type; }
  }
  const link = {
    href: "", download: "", hidden: false,
    click() { fail("click"); record.downloaded.push({ name: this.download, href: this.href }); record.previous.push(this.download); },
    remove() { fail("remove"); const i = record.nodes.indexOf(this); if (i !== -1) record.nodes.splice(i, 1); }
  };
  const ctx = {
    Blob: BlobStub,
    URL: {
      createObjectURL() { fail("createObjectURL"); record.urls.add("blob:one"); return "blob:one"; },
      revokeObjectURL(url) { fail("revokeObjectURL"); record.urls.delete(url); record.revoked.push(url); }
    },
    document: {
      createElement(tag) { assert.equal(tag, "a"); fail("createElement"); return link; },
      body: { append(node) { fail("append"); record.nodes.push(node); } }
    },
    window: { setTimeout(callback, delay) { fail("setTimeout"); assert.equal(delay, 0); record.scheduled.push(callback); return 1; } },
    analysisReport: record.report,
    analysisReportToJson(report) { assert.equal(report, record.report); return '{"ok":true}'; },
    analysisReportToMarkdown(report) { assert.equal(report, record.report); return "# ok"; },
    status(message, level) { record.status.push({ message, level }); }
  };
  vm.runInNewContext(downloadSource + "\n" + exportsSource + "\nthis.invoke = " + (kind === "json" ? "exportAnalysisJson" : "exportAnalysisMarkdown") + ";", ctx);
  return {
    record,
    invoke() { return ctx.invoke(); },
    flush() { for (const callback of record.scheduled.splice(0)) callback(); }
  };
}

for (const kind of ["json", "markdown"]) {
  test(kind + ": success, async revoke and prior file survival", () => {
    const f = fixture("", kind);
    f.invoke();
    assert.equal(f.record.downloaded.length, 1);
    assert.equal(f.record.status[0].level, "good");
    assert.equal(f.record.nodes.length, 0);
    assert.equal(f.record.urls.size, 1);
    assert.deepEqual(f.record.previous.slice(0, 1), ["old-file"]);
    f.flush();
    assert.equal(f.record.urls.size, 0);
    assert.equal(f.record.revoked.length, 1);
    assert.equal(f.record.report.identity, "prior-sink");
  });
  for (const phase of ["Blob", "createObjectURL", "createElement", "append", "click", "remove", "setTimeout", "revokeObjectURL"]) {
    test(kind + ": injection " + phase, () => {
      const f = fixture(phase, kind);
      if (phase === "revokeObjectURL") {
        f.invoke();
        assert.equal(f.record.status[0].level, "good");
        assert.throws(() => f.flush(), /injected:revokeObjectURL/);
      } else {
        assert.throws(() => f.invoke(), new RegExp("injected:" + phase));
        assert.equal(f.record.status.length, 0);
      }
      assert.equal(f.record.report.identity, "prior-sink");
      assert.equal(f.record.previous[0], "old-file");
      const expectNode = ["click", "remove"].includes(phase);
      const expectURL = !["Blob", "createObjectURL"].includes(phase);
      assert.equal(f.record.nodes.length > 0, expectNode);
      assert.equal(f.record.urls.size > 0, expectURL);
      if (phase === "setTimeout" || phase === "remove") {
        assert.equal(f.record.downloaded.length, 1);
        assert.equal(f.record.status.length, 0);
      }
    });
  }
}
