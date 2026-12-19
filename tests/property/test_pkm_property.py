"""Hypothesis property tests for myelingc."""

from __future__ import annotations

from hypothesis import given
from hypothesis import strategies as st

from myelingc import (
    check_active_recall_gate,
    mark_and_sweep_notes,
    score_ebbinghaus_decay,
    update_myelin_weights,
)


@given(st.integers(min_value=1, max_value=8))
def test_mark_sweep_partition(n: int) -> None:
    notes = [{"id": f"n{i}", "links": [f"n{i + 1}"] if i == 0 and n > 1 else []} for i in range(n)]
    res = mark_and_sweep_notes(notes, roots=["n0"], backend="python")
    assert res["reachable_count"] + res["unreachable_count"] == res["total_notes"]
    assert 0.0 <= res["gc_ratio"] <= 1.0


@given(
    st.floats(min_value=0.0, max_value=365.0, allow_nan=False, allow_infinity=False),
    st.integers(min_value=0, max_value=20),
    st.integers(min_value=0, max_value=20),
)
def test_ebbinghaus_retention_bounds(elapsed: float, reviews: int, degree: int) -> None:
    res = score_ebbinghaus_decay(
        [{"id": "n1", "elapsed_days": elapsed, "review_count": reviews, "link_degree": degree}],
        backend="python",
    )
    ret = res["scores"][0]["retention"]
    assert 0.0 <= ret <= 1.0


@given(st.floats(min_value=0.0, max_value=1.0, allow_nan=False, allow_infinity=False))
def test_myelin_weight_bounds(w: float) -> None:
    res = update_myelin_weights(
        [{"src": "a", "dst": "b", "weight": w}], [["a", "b"]], backend="python"
    )
    assert res["active_count"] + res["pruned_count"] == 1
    assert 0.0 <= res["mean_weight"] <= 1.0


@given(st.lists(st.booleans(), min_size=1, max_size=10))
def test_recall_gate_bounds(flags: list[bool]) -> None:
    prompts = [{"passed": f} for f in flags]
    res = check_active_recall_gate(prompts, new_note_count=2, backend="python")
    assert 0.0 <= res["pass_rate"] <= 1.0
    assert res["allowed_ingest_count"] in {0, 2}
