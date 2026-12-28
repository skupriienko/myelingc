# Competitive Research: `myelingc` vs Agent Memory Pruning & Vault GC Tools (2025–2026)

## Executive Summary

`myelingc` (`v1.0.1`) treats Markdown knowledge vaults like a **managed memory heap**. It combines **reachability mark-and-sweep GC** (`mark_and_sweep_notes`), **Ebbinghaus decay scoring** (`score_ebbinghaus_decay`), **Hebbian myelin link reinforcement** (`update_myelin_weights`), and **active-recall gating** (`check_active_recall_gate`) in a zero-dependency Python `3.11+` package with an optional Pure Safe Rust worker (`#![forbid(unsafe_code)]`) and an 8-tool `stdio` MCP server (`MCP 2026-07-28`).

Most modern memory systems (**`Letta`**, **`Mem0`**, **`Graphiti` (Zep)**, **`LangGraph`/`LangMem`**) focus on **writing and retrieving** facts via LLMs, vectors, or temporal graphs—rarely providing deterministic **reachability garbage collection** or **active-recall admission gates** for plain-text Markdown vaults. `myelingc` fills this exact hygiene layer with zero LLM tokens and zero external daemons.

## Key Research Findings (2025–2026)

1. **Unpruned memory causes signal-to-noise degradation:** Long-horizon agent memory guides emphasize active pruning and decay functions to fade obsolete conversational fragments while cementing critical constraints — [FountainCity](https://fountaincity.tech/), [Context Studios](https://contextstudios.ai/).
2. **`Letta` (MemGPT) delegates memory paging to the agent itself:** Treats memory as an OS hierarchy (Core RAM, Recall cache, Archival cold storage) where the LLM calls `core_memory_append` and `archival_memory_insert` to manage its own footprint — [Hindsight](https://hindsight.ai/), [MemU](https://memu.pro/).
3. **`Mem0` focuses on extraction-first deduplication:** Automatically extracts user preferences and updates hybrid vector/graph stores, reducing duplicate noise at the cost of write-side LLM calls — [Coworker.ai](https://coworker.ai/).
4. **`Graphiti` (Zep) resolves contradictions via temporal validity windows:** Tracks `valid_from`/`valid_to` intervals across entity nodes to prevent stale historical facts from polluting multi-hop queries — [Mnemoverse](https://mnemoverse.com/).
5. **`LangGraph`/`LangMem` ties compaction to workflow state nodes:** Embeds summarization and thread-level checkpoint pruning directly inside graph transitions — [AI Engineer Insights](https://aiengineerinsights.com/).
6. **Classic mark-and-sweep GC maps cleanly to PKM/Markdown vaults:** Starting from explicit root goal notes (`roots`), graph reachability objectively identifies orphan notes in `O(V + E)` time without burning LLM tokens or risking accidental data deletion.

## Named Competitor Profiles

### `Letta` (MemGPT Lineage)
An OS-inspired stateful agent runtime with tiered Core, Recall, and Archival memory managed actively by LLM tool calls. Strictly superior for autonomous multi-day agents managing their own context windows, though tightly coupled to Letta's runtime and not designed for plain-text Markdown vault mark-and-sweep GC.

### `Mem0`
An extraction-first universal memory layer storing deduplicated user preferences and facts inside hybrid vector + graph backends. Ideal for app personalization, but incurs write-time LLM cost and does not run Ebbinghaus decay or Hebbian link reinforcement over local Markdown files.

### `Graphiti` (Zep)
A bi-temporal knowledge graph engine resolving entity updates and historical contradictions via validity intervals. Best-in-class for enterprise temporal queries, requiring a graph DB and LLM extraction pipeline rather than a zero-dependency local vault GC tool.

### `LangGraph` / `LangMem`
Graph-native orchestration state management enabling explicit summarization and checkpoint-pruning nodes. Great inside LangGraph apps, yet does not provide standalone CLI/MCP vault reachability GC (`mark-sweep`, `ebbinghaus`, `gc-report`).

### Local Markdown Editors (Obsidian / Logseq Backlinks)
Excellent human UIs for browsing wikilinks and visual graphs. However, they rarely offer headless, deterministic CI/MCP reachability GC, Ebbinghaus decay scoring, and active-recall ingestion gates for automated agent pipelines.

## 10-Dimension Competitive Comparison Matrix

| Dimension | `myelingc` (`v1.0.1`) | `Letta` (MemGPT) | `Mem0` | `Graphiti` (Zep) | `LangMem` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Primary Role** | Vault GC & retention hygiene | Stateful OS runtime | Fact extraction layer | Bi-temporal KG | Graph memory nodes |
| **2. Mark-and-Sweep Reachability GC** | **Yes** (`roots` graph walk) | No | No | No | No |
| **3. Ebbinghaus Decay Scoring** | **Yes** (`score_ebbinghaus_decay`) | No | No | No | No |
| **4. Hebbian Myelin Link Weights** | **Yes** (`update_myelin_weights`) | No | No | Edge weights | No |
| **5. Active-Recall Admission Gate** | **Yes** (`check_active_recall_gate`) | No | No | No | No |
| **6. Runtime Dependencies** | **0 (Python + Safe Rust)** | Full runtime | Vector/graph DB | Graph DB | LangGraph stack |
| **7. Write-Time LLM Cost** | **$0 (deterministic)** | Medium (tool calls) | High (extraction) | High (KG extract) | High (summaries) |
| **8. Semantic Vector Retrieval** | No | **Yes** | **Yes** | **Yes** | **Yes** |
| **9. Native `stdio` MCP Server** | **Yes** (8 `pkm_*` tools) | Runtime API | SDK/API | SDK/API | Framework API |
| **10. Rust `#![forbid(unsafe_code)]`** | **Yes** | No | No | No | No |

## When Competitors Are Strictly Superior

Choose a different memory system instead of `myelingc` when your core need is retrieval or runtime execution:

- **Autonomous agents actively paging their own tiered memory:** Choose **`Letta`**.
- **Drop-in per-user preference extraction and semantic recall:** Choose **`Mem0`**.
- **Bi-temporal enterprise entity graphs with changing validity windows:** Choose **`Graphiti` (Zep)**.
- **Stateful LangGraph workflow checkpointing and summarization:** Choose **`LangGraph` / `LangMem`**.

## Verified Primary Sources

1. Agent Context Garbage Collection & Decay (`FountainCity`) — `https://fountaincity.tech/`
2. Active Memory Lifecycle Management (`Context Studios`) — `https://contextstudios.ai/`
3. `Letta` vs `Mem0` Architecture (`Hindsight`) — `https://hindsight.ai/`
4. Tiered Agent Memory (`MemU`) — `https://memu.pro/`
5. Hybrid Memory Comparisons (`Coworker.ai`) — `https://coworker.ai/`
6. Bi-Temporal Graph Memory (`Mnemoverse`) — `https://mnemoverse.com/`

## Detailed Evaluation Rubric

| Axis | `myelingc` | `Letta` | `Mem0` | `Graphiti` | `LangMem` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Orphan-Note Detection** | **Native (`O(V+E)`)** | None | None | None | None |
| **Zero-Egress Local Vaults** | **Yes (read-only)** | Self-host | Self-host | Self-host | Self-host |
| **Install Footprint** | **0 PyPI deps** | Heavy | Heavy | Heavy | Medium |
| **LLM Token Cost** | **$0** | Medium | High | High | High |
| **MCP Integration** | **8 `pkm_*` tools** | External | External | External | External |
| **Non-Destructive Safety** | **Report-only GC** | Agent writes | Overwrites | Temporal | Checkpoints |

## Complementary Vault Hygiene Workflow

1. **Scan (`myelingc scan-vault ./vault --json`):** Index wikilinks and root goal notes without mutating files.
2. **Garbage-Collect (`mark-sweep`):** Identify dead-end orphan notes unreachable from active hubs.
3. **Prioritize Review (`ebbinghaus` + `update_myelin_weights`):** Surface fading notes and reinforce frequently co-accessed links.
4. **Gate Ingestion (`check_active_recall_gate`):** Block low-effort passive highlight hoarding before it bloats the vault.

## Risk & Limitation Summary

- **No semantic vector search:** Purely structural graph, decay, and recall-gate mechanics.
- **Root-selection sensitivity:** Choosing poor `roots` causes legitimate sub-trees to appear orphaned.
- **Read-only reporting:** Deliberately leaves final archive/delete actions to the human or explicit follow-up workflow.

## Frequently Asked Questions

- **Will `myelingc` delete my notes?** No—it is strictly report-only and never removes Markdown files automatically.
- **Does it require Obsidian or Logseq?** No—it operates directly on plain Markdown directories or JSON graph snapshots.
- **Does it require Rust?** No—pure Python provides identical parity when `rust/` is not built.
- **Why combine Ebbinghaus and Hebbian?** Ebbinghaus captures node-level forgetting over time while Hebbian reinforcement captures edge-level co-use strength.

## Sign-Off Criteria

- Confirm `myelingc scan-vault`, `mark-sweep`, `ebbinghaus`, and `gc-report` execute cleanly.
- Confirm zero third-party runtime dependencies in `pyproject.toml`.
- Confirm `rust/` enforces `#![forbid(unsafe_code)]`.
- Confirm all cited URLs remain accurate each release cycle.
- Re-run `pytest -q --repos myelingc` after any doc edit.
- Confirm zero personal notes or private paths appear in test fixtures.

## Additional Adoption Notes

- Start with 3–5 clear root goal notes (e.g., `index`, `projects`, `principles`) to avoid false-positive orphans.
- Schedule weekly `myelingc gc-report` runs inside local agent maintenance routines.
- Pair `myelingc` with a read-only SQLite FTS5 index for fast lexical search across surviving notes.
- Track orphan-note ratio over time as a concrete vault health metric.
- Re-verify Rust/Python parity tests whenever tuning decay constants.
- Keep `pkm_*` MCP tools strictly local on `stdio` transport.
- Document any custom vault frontmatter conventions cleanly in your project README.
- Never bypass cycle checks during graph traversal.
- Verify Python `3.11+` compatibility before each minor release.
- Maintain strict local-first, zero-egress execution posture.

## Review & Benchmarking Checklist

- Re-run `python examples/quickstart.py` before tagging new releases.
- Benchmark `mark_and_sweep_notes()` on 1,000+ node synthetic vaults in Python vs Rust.
- Verify cycle safety (`A <-> B`) terminates in `O(V + E)` time without recursion overflow.
- Validate `score_ebbinghaus_decay()` ordering across varied review intervals.
- Confirm `update_myelin_weights()` remains bounded under repeated co-accesses.
- Confirm `check_active_recall_gate()` rejects unreviewed passive highlights cleanly.
- Keep all cited URLs (`fountaincity.tech`, `contextstudios.ai`, `hindsight.ai`, `coworker.ai`) current.
- Re-run `pytest -q --repos myelingc` after doc updates.
- Verify all 8 `pkm_*` MCP tools match `MCP 2026-07-28` schemas.
- Confirm zero personal vault notes appear in committed fixtures.
- Track Python `3.11+` compatibility on every minor release.
- Maintain strict local-first, zero-egress execution posture.
