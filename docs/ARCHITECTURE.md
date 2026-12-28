# `myelingc` Architecture (`v1.0.1`)

`myelingc` treats Markdown knowledge vaults like a **managed memory heap** to stop notes from rotting into unlinked orphans and passive highlights. It provides four deterministic primitives—**reachability mark-and-sweep GC** (`mark_and_sweep_notes`), **Ebbinghaus decay scoring** (`score_ebbinghaus_decay`), **Hebbian myelin link reinforcement** (`update_myelin_weights`), and **active-recall gating** (`check_active_recall_gate`)—backed by zero runtime Python dependencies, an optional Pure Safe Rust worker (`#![forbid(unsafe_code)]`), CLI (`myelingc`), and an 8-tool `MCP 2026-07-28` `stdio` server.

## 1. Vault Garbage-Collection & Consolidation Pipeline

```text
  Markdown Vault (./vault) OR JSON Graph (vault_graph.json, notes.json)
        |
        v  1. Scan & Parse Links (`myelingc scan-vault ./vault --json`)
  Directed Knowledge Graph (root goal notes + wikilinks/edges)
        |
        +--> 2a. mark_and_sweep_notes(notes, roots)
        |        Reachability GC from root goal notes -> flags orphan notes
        |
        +--> 2b. score_ebbinghaus_decay()
        |        Retention scoring from elapsed time & review count
        |
        +--> 2c. update_myelin_weights()
        |        Strengthens co-accessed Hebbian links ("fire together, wire together")
        |
        +--> 2d. check_active_recall_gate()
                 Enforces active-recall verification before ingesting new notes
        |
        v  3. Output Surfaces
  myelingc CLI (`scan-vault`, `mark-sweep`, `ebbinghaus`, `gc-report`)
  Python API  |  MCP Server (8 tools: pkm_*, MCP 2026-07-28)
```

## 2. Core Components & Real API Surface

| Surface | Symbol / Command | Purpose | Invariant |
| :--- | :--- | :--- | :--- |
| **Mark & Sweep** | `myelingc.mark_and_sweep_notes(notes, roots)` | Flags notes unreachable from `roots` | Deterministic graph traversal |
| **Decay Scorer** | `myelingc.score_ebbinghaus_decay()` | Computes Ebbinghaus retention score | Monotonic decay with elapsed time |
| **Myelin Weights** | `myelingc.update_myelin_weights()` | Reinforces co-accessed link weights | Bounded deterministic updates |
| **Recall Gate** | `myelingc.check_active_recall_gate()` | Gates new-note ingestion on active recall | Prevents passive hoarding |
| **CLI Scan** | `myelingc scan-vault ./vault --json` | Indexes local Markdown vault | Zero mutation (read-only) |
| **CLI GC** | `myelingc mark-sweep vault_graph.json --json` | Runs reachability mark-and-sweep | Reports reachable vs orphans |
| **CLI Report** | `myelingc gc-report vault_graph.json --json` | Combined vault health report | Deterministic JSON output |
| **Rust Worker** | `rust/Cargo.toml` (`#![forbid(unsafe_code)]`) | Pure Safe Rust graph acceleration | Exact-parity Python fallback |

## 3. Exposed MCP Tools (`MCP 2026-07-28`)

1. `pkm_mark_and_sweep` — Reachability garbage collection from root goal notes.
2. `pkm_ebbinghaus_decay` — Retention decay scoring across note histories.
3. `pkm_update_myelin` — Hebbian co-access edge weight reinforcement.
4. `pkm_active_recall_gate` — Active-recall check before admitting new highlights.
5. `pkm_scan_vault` — Read-only Markdown vault scanner.
6. `pkm_gc_report` — Comprehensive vault hygiene verdict.
7. `pkm_verify_license` — Offline license status check.
8. `pkm_benchmark` — Deterministic throughput benchmark.

## 4. AIAG-VDA FMEA Controls

| Failure Mode | Potential Effect | Severity | Detection / Control | Mitigation |
| :--- | :--- | :-: | :--- | :--- |
| Unlinked orphan notes accumulate | Silent vault rot / wasted search | Medium | `mark_and_sweep_notes(notes, roots)` | Report & prune unreachable IDs |
| Missing `roots` specification | All notes marked unreachable | High | Input validation on `roots` | Require explicit root goal note IDs |
| Passive highlight hoarding | Low-retention bloat | Medium | `check_active_recall_gate()` | Gate ingestion on recall check |
| Stale unreviewed notes | Forgotten critical knowledge | Medium | `score_ebbinghaus_decay()` | Surface lowest-retention notes first |
| Cyclic wikilinks (`A <-> B`) | Infinite traversal loop | High | Visited set in mark phase | Guarantee `O(V + E)` termination |
| Missing Rust worker binary | Aborted CLI/MCP call | Low | Automatic Python fallback | Zero-dependency execution |
| External leakage of private vault | Personal notes exposed | High | 100% local offline execution | Zero network egress |
| Destructive auto-delete | Accidental loss of notes | Critical | Read-only GC reporting | Never silently delete Markdown files |

## 5. Design Trade-Offs

- **Why mark-and-sweep GC instead of manual folder cleanup?** Manual taxonomy collapses past a few hundred notes; reachability from root goal notes objectively separates living knowledge from abandoned dead ends.
- **Why combine Ebbinghaus + Hebbian?** Ebbinghaus tracks *when* individual notes fade; Hebbian myelin tracks *which connections* are co-activated together in real workflows.
- **Why zero external dependencies?** Works directly over local Markdown vaults with no vector DB, Obsidian plugin lock-in, or cloud sync requirement.

## 6. Operational Checklist

- Run `myelingc scan-vault ./vault --json` to inspect vault connectivity without modifying files.
- Designate explicit root goal notes (e.g., `index`, active project hubs) before running `mark-sweep`.
- Build `rust/Cargo.toml` in `--release` mode for faster sweeps on multi-thousand-note vaults.
- Review `gc-report` periodically to link valuable orphans back into active hubs or archive stale ones.
- Run `python examples/quickstart.py` as a quick smoke test after upgrades.
- Keep `myelingc` MCP server strictly on local `stdio` transport.
- Never commit personal journal notes or private vault contents inside test fixtures.
- Re-verify Rust/Python parity whenever updating decay or weight formulas.

## 7. Packaging & Layout

- `pyproject.toml`: Python `>= 3.11` package configuration (`dependencies = []`) and `myelingc` entrypoints.
- `rust/Cargo.toml`: Optional `#![forbid(unsafe_code)]` Pure Safe Rust worker crate.
- `examples/quickstart.py`: Runnable end-to-end mark-and-sweep and decay example.
- `docs/spec.md`: Formal graph, decay, and MCP specifications.

## 8. Related Documentation

- [README.md](../README.md) — Quickstart, CLI, Python API, and MCP tools.
- [COMPETITIVE_RESEARCH.md](COMPETITIVE_RESEARCH.md) — Comparison vs `Letta`, `Mem0`, `Graphiti` (Zep), `LangGraph`/`LangMem`, and SQLite FTS5 vaults.

## 9. Extension Boundaries

- Do **not** auto-delete user Markdown files inside `scan-vault` or `mark-sweep`; emit actionable reports only.
- Do **not** replace dedicated vector/RAG search engines with `myelingc`; it governs vault hygiene and retention rather than semantic retrieval.
- Preserve zero third-party runtime dependencies in `pyproject.toml`.
- Keep `rust/` strictly `#![forbid(unsafe_code)]`.
- Maintain `MCP 2026-07-28` compliance across all 8 `pkm_*` tools.
- Guarantee `O(V + E)` cycle-safe traversal in `mark_and_sweep_notes`.
- Keep all CLI outputs valid JSON when `--json` is passed.
- Never introduce network calls or telemetry.
- Re-verify `examples/quickstart.py` on every minor release.
- Document any new decay or reinforcement parameters cleanly inside `docs/spec.md`.
- Keep cold startup fast for synchronous agent maintenance hooks.
- Confirm zero personal notes or absolute home paths enter fixtures.
- Verify Python `3.11+` compatibility across Linux, WSL2, and macOS.
