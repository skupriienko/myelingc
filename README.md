# pkm-myelin-gc

> **Zero-Dependency PKM Mark-and-Sweep Garbage Collector, Ebbinghaus Decay Scorer, Hebbian Myelin Link Strengthener, and Echo-Chamber Inverse Active-Recall Gate.**

- **Version:** `1.0.0` · **License:** `MIT` + [`LICENSE-COMMERCIAL.md`](LICENSE-COMMERCIAL.md) (Community Seed Free `<200` employees; `$39/mo` Pro)
- **Runtime Dependencies:** `0` (`Python >=3.10` stdlib + `#![forbid(unsafe_code)]` Pure Safe Rust worker `pkm-myelin-worker`)
- **MCP Protocol:** `2026-07-28` (`pkm-myelin-gc-mcp`, 8 tools, 4 MiB stdin guard)

## Quickstart

```bash
pip install -e .
pkm-myelin-gc scan-vault ./notes
pkm-myelin-gc benchmark --iterations 200
```

## CLI Subcommands (9)

- `mark-sweep <notes.json>` — Reachability GC from active root goal notes over `[[wikilinks]]` and Markdown links
- `ebbinghaus <records.json>` — Forgetting-curve retention `R = exp(-t/S)` from mtime, review count, and link degree
- `myelin <edges.json>` — Hebbian link strengthening on traversal and unused link pruning
- `recall-gate <prompts.json>` — Echo-Chamber Inverse active-recall gate before ingesting new notes
- `scan-vault <path>` — Scan a local Markdown vault for reachability and decay
- `gc-report <bundle.json>` — Combined mark-sweep, Ebbinghaus, and active-recall report
- `verify-license` — Community Seed or HMAC-SHA256 commercial token check
- `benchmark` — Python fallback vs Pure Safe Rust worker latency comparison
- `mcp` — Stdio JSON-RPC 2.0 MCP server (`2026-07-28`)
