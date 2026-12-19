"""Runnable quickstart for myelingc: mark-and-sweep GC, Ebbinghaus decay, and myelin weights."""

from __future__ import annotations

import json
import time

from myelingc import (
    check_active_recall_gate,
    mark_and_sweep_notes,
    score_ebbinghaus_decay,
    update_myelin_weights,
)


def main() -> None:
    notes = [
        {"id": "index", "links": ["architecture"]},
        {"id": "architecture", "links": ["storage-notes"]},
        {"id": "storage-notes", "links": []},
        {"id": "orphan-draft", "links": []},
    ]
    gc = mark_and_sweep_notes(notes, roots=["index"])
    print("Mark-and-sweep GC:", json.dumps(gc, indent=2))

    now_ts = time.time()
    records = [
        {"id": "architecture", "mtime": now_ts - 86400, "reviews": 4, "degree": 3},
        {"id": "orphan-draft", "mtime": now_ts - 86400 * 60, "reviews": 0, "degree": 0},
    ]
    decay = score_ebbinghaus_decay(records, now_ts=now_ts)
    print("Ebbinghaus decay:", json.dumps(decay, indent=2))

    edges = [
        {"source": "index", "target": "architecture", "weight": 0.4},
        {"source": "architecture", "target": "old-note", "weight": 0.12},
    ]
    myelin = update_myelin_weights(edges, traversals=[("index", "architecture")])
    print("Myelin update:", json.dumps(myelin, indent=2))

    gate = check_active_recall_gate(
        [
            {"id": "q1", "recalled": True},
            {"id": "q2", "recalled": True},
            {"id": "q3", "recalled": False},
        ],
        new_note_count=1,
        min_pass_rate=0.6,
    )
    print("Active-recall gate:", json.dumps(gate, indent=2))


if __name__ == "__main__":
    main()
