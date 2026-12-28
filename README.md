# myelingc

![Version](https://img.shields.io/badge/version-1.0.1-blue.svg) [![CI](https://github.com/skupriienko/myelingc/actions/workflows/ci.yml/badge.svg)](https://github.com/skupriienko/myelingc/actions/workflows/ci.yml) [![Python 3.11+](https://img.shields.io/badge/python-3.11+-3776AB.svg?logo=python&logoColor=white)](https://www.python.org/) [![Safe Rust](https://img.shields.io/badge/rust-%23![forbid(unsafe__code)]-DEA584.svg?logo=rust&logoColor=black)](rust/Cargo.toml) [![Zero Dependencies](https://img.shields.io/badge/dependencies-0%20runtime-2ea44f.svg)](pyproject.toml) [![MCP 2026-07-28](https://img.shields.io/badge/MCP-2026--07--28-6f42c1.svg)](https://modelcontextprotocol.io/) [![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) [![Try Live](https://img.shields.io/badge/Try%20Live-skupriienko.github.io%2F%23ai--lab-ff69b4.svg)](https://skupriienko.github.io/#ai-lab)

> Stop letting Markdown vaults rot into unlinked orphan notes — run reachability mark-and-sweep GC, Ebbinghaus decay scoring, Hebbian link reinforcement, and active-recall gating.

## The Problem
Markdown knowledge vaults silently accumulate dead-end orphan notes, stale links, and passive highlights that you never revisit or recall. `myelingc` treats your vault like a managed heap: running reachability mark-and-sweep from root goal notes, scoring Ebbinghaus retention, strengthening co-accessed Hebbian myelin links, and enforcing active-recall gates before ingesting new notes.

## Installation

```bash
pip install "git+https://github.com/skupriienko/myelingc.git"
```

Optional Pure Safe Rust worker build:

```bash
cargo build --release --manifest-path rust/Cargo.toml
```

## Quickstart

Overview of this section for `myelingc`.

### CLI

```bash
myelingc scan-vault ./vault --json
myelingc mark-sweep vault_graph.json --json
myelingc ebbinghaus notes.json --json
myelingc gc-report vault_graph.json --json
```

## Python API Quickstart

```python
from myelingc import (
    mark_and_sweep_notes,
    score_ebbinghaus_decay,
    update_myelin_weights,
    check_active_recall_gate,
)

gc = mark_and_sweep_notes(
    notes=[
        {"id": "index", "links": ["note-a"]},
        {"id": "note-a", "links": []},
        {"id": "orphan", "links": []},
    ],
    roots=["index"],
)
print(gc)
```

See [`examples/quickstart.py`](examples/quickstart.py) for a runnable end-to-end example and [`docs/spec.md`](docs/spec.md) for the specification.

## MCP Server Configuration

`myelingc` ships a zero-dependency stdio JSON-RPC 2.0 MCP server (`2026-07-28`) exposing: `pkm_mark_and_sweep`, `pkm_ebbinghaus_decay`, `pkm_update_myelin`, `pkm_active_recall_gate`, `pkm_scan_vault`, `pkm_gc_report`, `pkm_verify_license`, `pkm_benchmark`.

```json
{
  "mcpServers": {
    "myelingc": {
      "command": "myelingc-mcp",
      "args": []
    }
  }
}
```

## Technical Architecture & Specialist Reference

| Module | Responsibility |
| :--- | :--- |
| `engine.py` / `fallback.py` | Mark-and-sweep GC, Ebbinghaus decay, Hebbian myelin weights, vault scanner, and recall gate |
| `worker.py` | Line-delimited JSON stdio client for Pure Safe Rust `pkm-myelin-worker` |
| `cli.py` | 9-subcommand CLI (`mark-sweep`, `ebbinghaus`, `myelin`, `recall-gate`, `scan-vault`, `gc-report`, `verify-license`, `benchmark`, `mcp`) |
| `mcp_server.py` | Stdio JSON-RPC 2.0 MCP server (`2026-07-28`) |
| `license_guard.py` | Offline and online HMAC-SHA256 commercial license verification |
| `rust/` | Pure Safe Rust (`#![forbid(unsafe_code)]`) core worker with deterministic Python parity |

## Competitive Comparison Matrix

| Dimension | Generic Note Apps | Vector Memory Suites | `myelingc` |
| :--- | :--- | :--- | :--- |
| Link-Topology Mark-and-Sweep GC | No | No | Yes (`pkm_mark_and_sweep`) |
| Ebbinghaus + Active-Recall Gate | No | No | Yes |
| Safe Rust Zero-Dep Worker | No | No | Yes (`pkm-myelin-worker`) |

## When NOT to Use

- Full-text or semantic vector search across notes — `myelingc` operates on link topology, timestamps, and recall scores, not embeddings.
- Real-time collaborative note editing or conflict resolution.
- Vaults that intentionally keep unlinked scratchpads without root-note reachability.

## Maintainer

Serhii Kupriienko (@skupriienko) — https://github.com/skupriienko · https://skupriienko.github.io/

## License

Licensed under **MIT** (see [LICENSE](LICENSE)).

- **Community Seed Tier:** Free for individuals, open-source projects, and organizations with `<200 employees` and `<$10M` annual revenue.
- **Commercial & Enterprise SLA:** Organizations exceeding those thresholds or requiring priority support, custom integrations, or compliance SLAs should review [LICENSE-COMMERCIAL.md](LICENSE-COMMERCIAL.md).
