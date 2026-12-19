"""Integration tests for myelingc CLI and MCP server."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from myelingc.cli import main as cli_main
from myelingc.mcp_server import PROTOCOL_VERSION, TOOLS, handle_rpc_request


def test_cli_all_subcommands(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    ms_file = tmp_path / "ms.json"
    ms_file.write_text(
        json.dumps(
            {
                "roots": ["r"],
                "notes": [{"id": "r", "content": "[[a]]"}, {"id": "a", "content": "ok"}],
            }
        ),
        encoding="utf-8",
    )
    assert cli_main(["mark-sweep", str(ms_file)]) == 0
    assert json.loads(capsys.readouterr().out)["reachable_count"] == 2

    eb_file = tmp_path / "eb.json"
    eb_file.write_text(
        json.dumps({"records": [{"id": "a", "elapsed_days": 1.0}]}), encoding="utf-8"
    )
    assert cli_main(["ebbinghaus", str(eb_file)]) == 0
    assert json.loads(capsys.readouterr().out)["note_count"] == 1

    my_file = tmp_path / "my.json"
    my_file.write_text(
        json.dumps(
            {"edges": [{"src": "a", "dst": "b", "weight": 0.5}], "traversals": [["a", "b"]]}
        ),
        encoding="utf-8",
    )
    assert cli_main(["myelin", str(my_file)]) == 0
    assert json.loads(capsys.readouterr().out)["active_count"] == 1

    rg_file = tmp_path / "rg.json"
    rg_file.write_text(
        json.dumps({"prior_prompts": [{"passed": True}], "new_note_count": 2}), encoding="utf-8"
    )
    assert cli_main(["recall-gate", str(rg_file)]) == 0
    assert json.loads(capsys.readouterr().out)["gate_open"] is True

    vault = tmp_path / "vault"
    vault.mkdir()
    (vault / "goal.md").write_text("#goal\n[[child]]", encoding="utf-8")
    (vault / "child.md").write_text("content", encoding="utf-8")
    assert cli_main(["scan-vault", str(vault)]) == 0
    assert json.loads(capsys.readouterr().out)["mark_and_sweep"]["reachable_count"] == 2

    rep_file = tmp_path / "rep.json"
    rep_file.write_text(
        json.dumps(
            {
                "roots": ["r"],
                "notes": [{"id": "r", "content": "ok"}],
                "records": [{"id": "r", "elapsed_days": 0.5}],
                "prior_prompts": [{"passed": True}],
            }
        ),
        encoding="utf-8",
    )
    assert cli_main(["gc-report", str(rep_file)]) == 0
    assert json.loads(capsys.readouterr().out)["recall_gate"]["gate_open"] is True

    assert cli_main(["verify-license"]) == 0
    assert json.loads(capsys.readouterr().out)["valid"] is True

    assert cli_main(["benchmark", "--iterations", "10"]) == 0
    assert json.loads(capsys.readouterr().out)["ok"] is True


def test_mcp_protocol_and_tools() -> None:
    init = handle_rpc_request({"jsonrpc": "2.0", "id": 1, "method": "initialize"})
    assert init is not None
    assert init["result"]["protocolVersion"] == PROTOCOL_VERSION
    assert PROTOCOL_VERSION == "2026-07-28"

    listed = handle_rpc_request({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
    assert listed is not None
    assert len(listed["result"]["tools"]) == 8
    assert len(TOOLS) == 8

    call_res = handle_rpc_request(
        {
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "pkm_mark_and_sweep",
                "arguments": {"notes": [{"id": "r", "content": "[[x]]"}], "roots": ["r"]},
            },
        }
    )
    assert call_res is not None
    assert call_res["result"]["isError"] is False
    payload = json.loads(call_res["result"]["content"][0]["text"])
    assert payload["reachable_count"] == 1
