"""Unit and Rust/Python parity tests for pkm-myelin-gc."""
from __future__ import annotations

from pathlib import Path

import pytest

from pkm_myelin_gc import (
    check_active_recall_gate,
    issue_offline_token,
    mark_and_sweep_notes,
    scan_vault,
    score_ebbinghaus_decay,
    update_myelin_weights,
    using_rust_backend,
    verify_license_token,
)


def _strip_backend(res: dict[str, object]) -> dict[str, object]:
    return {k: v for k, v in res.items() if k != "backend"}


def test_rust_python_parity_all_engines() -> None:
    if not using_rust_backend():
        pytest.skip("Rust worker binary not built")

    notes = [
        {"id": "goal-q3", "content": "See [[arch-plan]] and [spec](spec-doc.md)"},
        {"id": "arch-plan", "content": "Core design"},
        {"id": "spec-doc", "content": "Details"},
        {"id": "grudge-old", "content": "Unreachable stale note"},
    ]
    roots = ["goal-q3"]
    assert _strip_backend(mark_and_sweep_notes(notes, roots, backend="rust")) == _strip_backend(
        mark_and_sweep_notes(notes, roots, backend="python")
    )

    records = [
        {"id": "fresh", "elapsed_days": 0.5, "review_count": 3, "link_degree": 2},
        {"id": "stale", "elapsed_days": 30.0, "review_count": 0, "link_degree": 0},
    ]
    assert _strip_backend(score_ebbinghaus_decay(records, backend="rust")) == _strip_backend(
        score_ebbinghaus_decay(records, backend="python")
    )

    edges = [{"src": "a", "dst": "b", "weight": 0.5}, {"src": "c", "dst": "d", "weight": 0.16}]
    traversals = [["a", "b"]]
    assert _strip_backend(update_myelin_weights(edges, traversals, backend="rust")) == _strip_backend(
        update_myelin_weights(edges, traversals, backend="python")
    )

    prompts = [{"passed": True}, {"expected": "TCP", "answer": "tcp"}, {"passed": False}]
    assert _strip_backend(check_active_recall_gate(prompts, new_note_count=4, backend="rust")) == _strip_backend(
        check_active_recall_gate(prompts, new_note_count=4, backend="python")
    )


def test_scan_vault(tmp_path: Path) -> None:
    (tmp_path / "goal.md").write_text("#goal\nSee [[linked-note]].\n", encoding="utf-8")
    (tmp_path / "linked-note.md").write_text("Active knowledge.\n", encoding="utf-8")
    (tmp_path / "orphan.md").write_text("Forgotten note.\n", encoding="utf-8")

    res = scan_vault(tmp_path)
    assert res["mark_and_sweep"]["reachable_count"] == 2
    assert res["mark_and_sweep"]["unreachable_ids"] == ["orphan"]
    assert res["ebbinghaus"]["note_count"] == 3


def test_license_guard(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.delenv("PKM_ENFORCE_LICENSE", raising=False)
    monkeypatch.delenv("PKM_LICENSE_TOKEN", raising=False)
    assert verify_license_token(None)["tier"] == "community_seed"

    tok = issue_offline_token("acme", tier="pro")
    verified = verify_license_token(tok)
    assert verified["valid"] is True
    assert verified["tier"] == "pro"

    assert verify_license_token("pkm_live_1234567890abcdef")["valid"] is True

    monkeypatch.setenv("PKM_ENFORCE_LICENSE", "1")
    assert verify_license_token(None)["valid"] is False
    assert verify_license_token("pkm_offline_acme_pro_badbad")["valid"] is False
