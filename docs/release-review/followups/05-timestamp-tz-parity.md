# Timezone parse parity — DG05-FU-TIMESTAMP-C2-TZ-PARITY-20261120-A

OCP: `DIALECTIC-GRID-DG05-C2-TZ-PARITY-20261120-20261120-F5C561`; dispatch attempt `2748d9f8dc0c4dd998aae5c08077d7d0`. Parent: `DIALECTIC-GRID-DG05-FU-TIMESTAMP-20261120-C2-20261120-6AE514`.

Host-only, source read-only, no network, device, CI, push, merge or deployment. Verified `git rev-parse HEAD` = `25b4265de3afcd0847f22a4fe389b73e6662857a`; `node --version` = `v26.13.1`. Existing untracked sibling directories and files were preserved. Parent references: [export budget](05-export-budget.md), [timestamp seam](05-timestamp-seam.md).

## Reproducible probe

Run at repository root (the loop produced 24 JSON lines, exit 0):

```sh
for tz in UTC Europe/Berlin America/New_York; do
  TZ="$tz" node --input-type=module -e '
    import {GridWorkspace} from "./web/core.mjs";
    const values=[
      "2026-11-20T12:34:56.789",
      "2026-11-20",
      "2026-11-20T13:34:56.789+01:00",
      "2026-11-20T12:34:56.789Z",
      "2026-10-25T02:30:00",
      "2026-11-01T01:30:00",
      "2026-03-29T02:30:00",
      "2026-03-08T02:30:00"
    ];
    for(const t of values){
      try{
        const w=await GridWorkspace.create({rows:1,columns:1,author:"tz",timestamp:t});
        const d=await w.exportDocument();
        const i=await GridWorkspace.importDocument(d);
        console.log(JSON.stringify({
          tz:process.env.TZ,t,iso:new Date(Date.parse(t)).toISOString(),
          hash:w.chainTip,import:await i.verify(),sameHash:i.chainTip===w.chainTip
        }));
      }catch(e){console.log(JSON.stringify({tz:process.env.TZ,t,error:e.message}));}
    }'
done
```

## Observed parse outputs

Every row: creation succeeds, `import=true`, `sameHash=true` in all three zones; there were zero errors. Columns are `Date.parse` interpreted as ISO UTC.

| Literal timestamp | UTC | Europe/Berlin | America/New_York | SHA-256 chain tip (identical across zones) |
| --- | --- | --- | --- | --- |
| `2026-11-20T12:34:56.789` | 12:34:56.789Z | 11:34:56.789Z | 17:34:56.789Z | `8f145ff9adf87b97348c4023c1c8a1cd73f74460be2266f1cbe1b468d817b4f8` |
| `2026-11-20` | 00:00:00Z | 00:00:00Z | 00:00:00Z | `f447bd9059c2ba794a7c8894bc8defc943da322b5c7b97691db278663b65abf1` |
| `2026-11-20T13:34:56.789+01:00` | 12:34:56.789Z | 12:34:56.789Z | 12:34:56.789Z | `3179574b83f8254d10d6d23dd2284e485253011fda11867d9f1e53f373f95c54` |
| `2026-11-20T12:34:56.789Z` | 12:34:56.789Z | 12:34:56.789Z | 12:34:56.789Z | `8186eb8348929223d5567a14000acaa60df47a736d5020aacfe40f8be1123875` |
| `2026-10-25T02:30:00` | 02:30Z | 00:30Z | 06:30Z | `a47638e4fef3b60c1b1d48bca511ef2e800b6ff72ca32b5decc3e0bcd41dcfd4` |
| `2026-11-01T01:30:00` | 01:30Z | 00:30Z | 05:30Z | `d843f3e7882f0c168fc33fd60f8bcba092cc94d104125ae7cb4f715d62f6413c` |
| `2026-03-29T02:30:00` | 02:30Z | 01:30Z | 06:30Z | `8491e28ce6cbf033b34f800157b423e80f2a18d61085650273be8053590f44c4` |
| `2026-03-08T02:30:00` | 02:30Z | 01:30Z | 07:30Z | `7a0bae3e81e7b0c315ed6a6969ca6a6bf3ad1eb4a95aeb4a4a9d3c613472d1a4` |

The short times above retain the input's date, except ordinary offset-induced day changes (none in this fixture). Berlin fall-back ambiguous local time chooses the earlier instant (00:30Z); New York fall-back likewise (05:30Z). Spring-forward nonexistent 02:30 moves to the later valid local hour (Berlin 01:30Z; New York 07:30Z). These are observed Node/ICU decisions, not an asserted universal cross-engine contract.

## Interpretation and limits

`web/core.mjs` validates only `Date.parse` finiteness/length, but hashes the literal timestamp string in an ordered JSON payload rather than the parsed epoch. Therefore distinct timezone interpretations do not perturb hashes for inputs accepted under all three tested zones. Date-only ISO text parses at UTC midnight, while date-time without an offset uses local time. Explicit offsets and `Z` are stable across tested zones. Verified **same-zone export/import** in all 24 combinations, with cross-zone equivalence of independently generated hashes; this is not a persisted cross-process serialized-document handoff test. No browser engine, other Node version, changed tzdata, historical out-of-range timezone rules, or locale-dependent legacy date syntax was tested. Thus hash parity does not prove full semantic timestamp portability or universal import acceptance.

## Actionable independent follow-ups

1. **Cross-process artifact handoff**: generate one serializable v2 document in UTC and import the identical bytes under Berlin/New York; check full provenance equality, chain tip, and verify. Own a separate report, no source edits.
2. **DST fold/gap disambiguation**: compare zone-less adjacent minute inputs over both 2026 transitions for each region; assert non-monotonic parse epochs and document exact observed offsets, without changing validators.
3. **Nonstandard legacy syntax risk**: bounded matrix of RFC, space-delimited, short numeric and invalid-rollover forms across zones, classify accepted/rejected and chain integrity, with cross-engine portability explicitly unknown.

All three are separate from parent C2-B (atomicity/strict new writes) and C2-C (JSONL/document tamper/export seam). Any implementation requires separate authorization.
