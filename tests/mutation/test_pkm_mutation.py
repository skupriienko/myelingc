"""Deterministic mutation tests for myelingc."""

from __future__ import annotations

from myelingc import (
    check_active_recall_gate,
    mark_and_sweep_notes,
    score_ebbinghaus_decay,
    update_myelin_weights,
)


def test_mutation_breaking_link_creates_unreachable_note() -> None:
    linked = [{"id": "root", "content": "[[leaf]]"}, {"id": "leaf", "content": "ok"}]
    broken = [{"id": "root", "content": "no link"}, {"id": "leaf", "content": "ok"}]
    assert mark_and_sweep_notes(linked, roots=["root"])["unreachable_count"] == 0
    assert mark_and_sweep_notes(broken, roots=["root"])["unreachable_count"] == 1


def test_mutation_review_count_increases_retention() -> None:
    unreviewed = score_ebbinghaus_decay([{"id": "n", "elapsed_days": 5.0, "review_count": 0}])
    reviewed = score_ebbinghaus_decay([{"id": "n", "elapsed_days": 5.0, "review_count": 5}])
    assert reviewed["mean_retention"] > unreviewed["mean_retention"]


def test_mutation_traversal_prevents_pruning() -> None:
    edge = [{"src": "a", "dst": "b", "weight": 0.16}]
    untraversed = update_myelin_weights(edge, [], decay_rate=0.2, prune_threshold=0.15)
    traversed = update_myelin_weights(
        edge, [["a", "b"]], reinforce_delta=0.25, prune_threshold=0.15
    )
    assert untraversed["pruned_count"] == 1
    assert traversed["active_count"] == 1


def test_mutation_failed_recall_closes_gate() -> None:
    open_g = check_active_recall_gate([{"passed": True}, {"passed": True}], new_note_count=5)
    closed_g = check_active_recall_gate([{"passed": False}, {"passed": False}], new_note_count=5)
    assert open_g["gate_open"] is True
    assert closed_g["gate_open"] is False
    assert closed_g["allowed_ingest_count"] == 0
