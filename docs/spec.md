# myelingc Specification

## Purpose

`myelingc` applies garbage-collection and spaced-repetition primitives to Markdown Personal Knowledge Management (PKM) vaults: finding unreachable orphan notes, scoring memory decay, reinforcing co-traversed links, and gating new note ingestion on active recall.

## Core Operations

1. **Reachability Mark-and-Sweep (`mark_and_sweep_notes`)**: Traverses wikilinks and Markdown links starting from root goal notes to separate reachable notes from unreachable orphans.
2. **Ebbinghaus Decay Scorer (`score_ebbinghaus_decay`)**: Computes retention $R = \exp(-t / S)$ from modification timestamp, review count, and link degree.
3. **Hebbian Myelin Weight Updater (`update_myelin_weights`)**: Reinforces traversed edges by `reinforce_delta`, decays untraversed edges by `decay_rate`, and prunes edges below `prune_threshold`.
4. **Active-Recall Gate (`check_active_recall_gate`)**: Blocks new note ingestion if prior prompt recall pass rate falls below `min_pass_rate`.
5. **Vault Scanner (`scan_vault`, `gc_report`)**: Scans a directory of `.md` files and runs mark-and-sweep + Ebbinghaus scoring.

## Execution Backends

- **Pure Safe Rust worker (`pkm-myelin-worker`)**: `#![forbid(unsafe_code)]`, line-delimited JSON over stdio.
- **Pure-Python fallback (`myelingc.rust_core.fallback`)**: deterministic parity implementation when the compiled Rust binary is absent.
- **CLI & MCP**: 9 CLI subcommands (`mark-sweep`, `ebbinghaus`, `myelin`, `recall-gate`, `scan-vault`, `gc-report`, `verify-license`, `benchmark`, `mcp`) and 8 MCP tools (`myelingc-mcp`).
