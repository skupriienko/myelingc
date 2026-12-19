"""Rust-first dispatch layer with exact pure-Python fallback parity."""

from __future__ import annotations

import time
from collections.abc import Mapping, Sequence
from typing import Any

from . import fallback
from .worker import call_worker, find_worker_binary


def using_rust_backend() -> bool:
    return find_worker_binary() is not None


def _dispatch(op: str, payload: dict[str, Any], backend: str) -> dict[str, Any] | None:
    if backend == "python":
        return None
    if backend in ("auto", "rust"):
        res = call_worker(op, payload)
        if res is not None:
            return res
        if backend == "rust":
            raise RuntimeError("Rust worker binary 'pkm-myelin-worker' is unavailable")
        return None
    raise ValueError(f"Unknown backend {backend!r}; expected 'auto', 'rust', or 'python'.")


def ping_raw(*, backend: str = "auto") -> dict[str, Any]:
    res = _dispatch("ping", {}, backend)
    return res if res is not None else fallback.ping()


def mark_and_sweep_notes_raw(
    notes: Sequence[Mapping[str, Any]],
    roots: Sequence[str] | None = None,
    *,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_notes = [dict(n) for n in notes]
    norm_roots = [str(r) for r in roots] if roots else []
    res = _dispatch("mark_and_sweep_notes", {"notes": norm_notes, "roots": norm_roots}, backend)
    return res if res is not None else fallback.mark_and_sweep_notes(norm_notes, norm_roots)


def score_ebbinghaus_decay_raw(
    records: Sequence[Mapping[str, Any]],
    *,
    now_ts: float | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_recs = [dict(r) for r in records]
    payload: dict[str, Any] = {"records": norm_recs}
    if now_ts is not None:
        payload["now_ts"] = float(now_ts)
    res = _dispatch("score_ebbinghaus_decay", payload, backend)
    return res if res is not None else fallback.score_ebbinghaus_decay(norm_recs, now_ts=now_ts)


def update_myelin_weights_raw(
    edges: Sequence[Mapping[str, Any]],
    traversals: Sequence[Any],
    *,
    reinforce_delta: float = 0.25,
    decay_rate: float = 0.10,
    prune_threshold: float = 0.15,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_edges = [dict(e) for e in edges]
    norm_trav = [dict(t) if isinstance(t, Mapping) else list(t) for t in traversals]
    res = _dispatch(
        "update_myelin_weights",
        {
            "edges": norm_edges,
            "traversals": norm_trav,
            "reinforce_delta": reinforce_delta,
            "decay_rate": decay_rate,
            "prune_threshold": prune_threshold,
        },
        backend,
    )
    return (
        res
        if res is not None
        else fallback.update_myelin_weights(
            norm_edges,
            norm_trav,
            reinforce_delta=reinforce_delta,
            decay_rate=decay_rate,
            prune_threshold=prune_threshold,
        )
    )


def check_active_recall_gate_raw(
    prior_prompts: Sequence[Mapping[str, Any]],
    *,
    new_note_count: int = 1,
    min_pass_rate: float = 0.70,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_prompts = [dict(p) for p in prior_prompts]
    res = _dispatch(
        "check_active_recall_gate",
        {
            "prior_prompts": norm_prompts,
            "new_note_count": new_note_count,
            "min_pass_rate": min_pass_rate,
        },
        backend,
    )
    return (
        res
        if res is not None
        else fallback.check_active_recall_gate(
            norm_prompts,
            new_note_count=new_note_count,
            min_pass_rate=min_pass_rate,
        )
    )


def benchmark_backends(iterations: int = 200) -> dict[str, Any]:
    iters = max(1, min(int(iterations), 5000))
    notes = [
        {"id": "goal-q3", "content": "See [[arch]]"},
        {"id": "arch", "content": "Core"},
        {"id": "orphan", "content": "Stale"},
    ]
    roots = ["goal-q3"]
    records = [
        {"id": "fresh", "elapsed_days": 0.5, "review_count": 3, "link_degree": 2},
        {"id": "stale", "elapsed_days": 30.0, "review_count": 0, "link_degree": 0},
    ]
    edges = [{"src": "a", "dst": "b", "weight": 0.5}, {"src": "c", "dst": "d", "weight": 0.16}]
    traversals = [["a", "b"]]
    prompts: list[dict[str, Any]] = [{"passed": True}, {"expected": "TCP", "answer": "tcp"}]

    t0 = time.perf_counter()
    for _ in range(iters):
        fallback.mark_and_sweep_notes(notes, roots)
        fallback.score_ebbinghaus_decay(records)
        fallback.update_myelin_weights(edges, traversals)
        fallback.check_active_recall_gate(prompts)
    py_us = ((time.perf_counter() - t0) / iters) * 1_000_000.0

    rust_avail = using_rust_backend()
    rust_us: float | None = None
    if rust_avail:
        r_iters = min(iters, 100)
        t1 = time.perf_counter()
        for _ in range(r_iters):
            mark_and_sweep_notes_raw(notes, roots, backend="rust")
            score_ebbinghaus_decay_raw(records, backend="rust")
            update_myelin_weights_raw(edges, traversals, backend="rust")
            check_active_recall_gate_raw(prompts, backend="rust")
        rust_us = ((time.perf_counter() - t1) / r_iters) * 1_000_000.0

    speedup = round(py_us / rust_us, 2) if (rust_us is not None and rust_us > 0) else None
    return {
        "ok": True,
        "iterations": iters,
        "rust_available": rust_avail,
        "rust_forbid_unsafe": True,
        "backend_active": "rust" if rust_avail else "python",
        "python_us_per_call": round(py_us, 2),
        "rust_us_per_call": round(rust_us, 2) if rust_us is not None else None,
        "speedup": speedup,
    }
