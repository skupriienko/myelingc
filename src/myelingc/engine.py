"""Public high-level API for myelingc."""

from __future__ import annotations

import time
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from .rust_core import (
    check_active_recall_gate_raw,
    mark_and_sweep_notes_raw,
    score_ebbinghaus_decay_raw,
    update_myelin_weights_raw,
)


def mark_and_sweep_notes(
    notes: Sequence[Mapping[str, Any]],
    roots: Sequence[str] | None = None,
    *,
    backend: str = "auto",
) -> dict[str, Any]:
    """Run reachability GC from active root goal notes over wikilinks and Markdown links."""
    return mark_and_sweep_notes_raw(notes, roots, backend=backend)


def score_ebbinghaus_decay(
    records: Sequence[Mapping[str, Any]],
    *,
    now_ts: float | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    """Score forgetting-curve retention R = exp(-t/S) from mtime, review count, and link degree."""
    return score_ebbinghaus_decay_raw(records, now_ts=now_ts, backend=backend)


def update_myelin_weights(
    edges: Sequence[Mapping[str, Any]],
    traversals: Sequence[Any],
    *,
    reinforce_delta: float = 0.25,
    decay_rate: float = 0.10,
    prune_threshold: float = 0.15,
    backend: str = "auto",
) -> dict[str, Any]:
    """Strengthen traversed links via Hebbian myelin update and prune unused links."""
    return update_myelin_weights_raw(
        edges,
        traversals,
        reinforce_delta=reinforce_delta,
        decay_rate=decay_rate,
        prune_threshold=prune_threshold,
        backend=backend,
    )


def check_active_recall_gate(
    prior_prompts: Sequence[Mapping[str, Any]],
    *,
    new_note_count: int = 1,
    min_pass_rate: float = 0.70,
    backend: str = "auto",
) -> dict[str, Any]:
    """Enforce Echo-Chamber Inverse active-recall gate before ingesting new notes."""
    return check_active_recall_gate_raw(
        prior_prompts,
        new_note_count=new_note_count,
        min_pass_rate=min_pass_rate,
        backend=backend,
    )


def scan_vault(
    vault_path: Path, *, roots: Sequence[str] | None = None, backend: str = "auto"
) -> dict[str, Any]:
    """Scan a local directory of Markdown notes and compute reachability GC + Ebbinghaus decay."""
    if not vault_path.exists():
        raise FileNotFoundError(f"Vault path does not exist: {vault_path}")
    now_ts = time.time()
    notes: list[dict[str, Any]] = []
    decay_records: list[dict[str, Any]] = []
    for md_file in sorted(vault_path.rglob("*.md")):
        text = md_file.read_text(encoding="utf-8", errors="replace")
        nid = md_file.stem
        is_root = "#goal" in text.lower() or "#root" in text.lower()
        notes.append({"id": nid, "content": text, "is_root": is_root})
        decay_records.append(
            {
                "id": nid,
                "mtime_ts": md_file.stat().st_mtime,
                "review_count": 0,
                "link_degree": text.count("[["),
            }
        )
    gc = mark_and_sweep_notes(notes, roots=roots, backend=backend)
    decay = score_ebbinghaus_decay(decay_records, now_ts=now_ts, backend=backend)
    return {
        "vault_path": str(vault_path),
        "mark_and_sweep": gc,
        "ebbinghaus": decay,
        "backend": gc["backend"],
    }


def gc_report(bundle: Mapping[str, Any], *, backend: str = "auto") -> dict[str, Any]:
    """Run combined mark-and-sweep, Ebbinghaus decay, and active-recall gate report."""
    gc = mark_and_sweep_notes(bundle.get("notes", []), roots=bundle.get("roots"), backend=backend)
    decay = score_ebbinghaus_decay(
        bundle.get("records", []), now_ts=bundle.get("now_ts"), backend=backend
    )
    gate = check_active_recall_gate(
        bundle.get("prior_prompts", []),
        new_note_count=int(bundle.get("new_note_count", 1)),
        min_pass_rate=float(bundle.get("min_pass_rate", 0.70)),
        backend=backend,
    )
    return {
        "mark_and_sweep": gc,
        "ebbinghaus": decay,
        "recall_gate": gate,
        "backend": gc["backend"],
    }
