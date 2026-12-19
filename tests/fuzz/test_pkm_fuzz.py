"""Fuzz tests for myelingc."""

from __future__ import annotations

import io
import json

from myelingc import (
    check_active_recall_gate,
    mark_and_sweep_notes,
    score_ebbinghaus_decay,
    update_myelin_weights,
)
from myelingc.mcp_server import MAX_STDIN_LINE_BYTES, handle_rpc_request, run_stdio_server


def test_fuzz_empty_and_malformed_inputs() -> None:
    assert mark_and_sweep_notes([])["total_notes"] == 0
    assert score_ebbinghaus_decay([])["mean_retention"] == 1.0
    assert update_myelin_weights([], [])["active_count"] == 0
    assert check_active_recall_gate([])["gate_open"] is True


def test_fuzz_mcp_4mib_guard_and_bad_json() -> None:
    oversized = "x" * (MAX_STDIN_LINE_BYTES + 10) + "\n"
    stdin = io.StringIO(oversized + "{bad json\n")
    stdout = io.StringIO()
    run_stdio_server(stdin, stdout)
    lines = stdout.getvalue().strip().splitlines()
    assert len(lines) == 2
    assert "4 MiB" in lines[0]
    assert "-32700" in lines[1]


def test_fuzz_mcp_unknown_method_and_tool() -> None:
    resp_m = handle_rpc_request({"jsonrpc": "2.0", "id": 1, "method": "nope/method"})
    assert resp_m is not None
    assert resp_m["error"]["code"] == -32601

    resp_t = handle_rpc_request(
        {
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {"name": "unknown_tool", "arguments": {}},
        }
    )
    assert resp_t is not None
    assert resp_t["result"]["isError"] is True
    assert "error" in json.loads(resp_t["result"]["content"][0]["text"])
