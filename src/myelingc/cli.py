"""Command-line interface for myelingc (9 subcommands)."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

from .engine import (
    check_active_recall_gate,
    gc_report,
    mark_and_sweep_notes,
    scan_vault,
    score_ebbinghaus_decay,
    update_myelin_weights,
)
from .license_guard import verify_license_token
from .rust_core import benchmark_backends


def _read_json_input(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def _emit(data: Any, *, as_json: bool = True) -> None:
    if as_json:
        print(json.dumps(data, indent=2))
    else:
        for k, v in data.items():
            print(f"{k}: {v}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="myelingc",
        description="PKM mark-and-sweep garbage collector, Ebbinghaus decay scorer, and myelin link engine.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_ms = sub.add_parser("mark-sweep", help="Run reachability GC from root goal notes")
    p_ms.add_argument("input_json", type=Path)
    p_ms.add_argument("--json", action="store_true")

    p_eb = sub.add_parser("ebbinghaus", help="Score Ebbinghaus forgetting-curve retention")
    p_eb.add_argument("input_json", type=Path)
    p_eb.add_argument("--json", action="store_true")

    p_my = sub.add_parser(
        "myelin", help="Update Hebbian myelin link weights and prune unused links"
    )
    p_my.add_argument("input_json", type=Path)
    p_my.add_argument("--json", action="store_true")

    p_rg = sub.add_parser("recall-gate", help="Check Echo-Chamber Inverse active-recall gate")
    p_rg.add_argument("input_json", type=Path)
    p_rg.add_argument("--json", action="store_true")

    p_sv = sub.add_parser(
        "scan-vault", help="Scan a local Markdown vault for reachability and decay"
    )
    p_sv.add_argument("path", type=Path, default=Path("."), nargs="?")
    p_sv.add_argument("--json", action="store_true")

    p_rep = sub.add_parser(
        "gc-report", help="Run combined mark-sweep, Ebbinghaus, and recall-gate report"
    )
    p_rep.add_argument("input_json", type=Path)
    p_rep.add_argument("--json", action="store_true")

    p_lic = sub.add_parser(
        "verify-license", help="Verify Community Seed or Commercial license token"
    )
    p_lic.add_argument("--token", default=None)
    p_lic.add_argument("--json", action="store_true")

    p_bench = sub.add_parser("benchmark", help="Benchmark Python fallback vs Pure Safe Rust worker")
    p_bench.add_argument("--iterations", type=int, default=200)
    p_bench.add_argument("--json", action="store_true")

    sub.add_parser("mcp", help="Run stdio JSON-RPC 2.0 MCP server (2026-07-28)")

    args = parser.parse_args(argv)
    if args.command == "mark-sweep":
        payload = _read_json_input(args.input_json)
        _emit(
            mark_and_sweep_notes(payload.get("notes", []), roots=payload.get("roots")), as_json=True
        )
        return 0
    if args.command == "ebbinghaus":
        payload = _read_json_input(args.input_json)
        records = payload["records"] if isinstance(payload, dict) else payload
        now_ts = payload.get("now_ts") if isinstance(payload, dict) else None
        _emit(score_ebbinghaus_decay(records, now_ts=now_ts), as_json=True)
        return 0
    if args.command == "myelin":
        payload = _read_json_input(args.input_json)
        _emit(
            update_myelin_weights(
                payload.get("edges", []),
                payload.get("traversals", []),
                reinforce_delta=float(payload.get("reinforce_delta", 0.25)),
                decay_rate=float(payload.get("decay_rate", 0.10)),
                prune_threshold=float(payload.get("prune_threshold", 0.15)),
            ),
            as_json=True,
        )
        return 0
    if args.command == "recall-gate":
        payload = _read_json_input(args.input_json)
        _emit(
            check_active_recall_gate(
                payload.get("prior_prompts", []),
                new_note_count=int(payload.get("new_note_count", 1)),
                min_pass_rate=float(payload.get("min_pass_rate", 0.70)),
            ),
            as_json=True,
        )
        return 0
    if args.command == "scan-vault":
        _emit(scan_vault(args.path), as_json=True)
        return 0
    if args.command == "gc-report":
        payload = _read_json_input(args.input_json)
        _emit(gc_report(payload), as_json=True)
        return 0
    if args.command == "verify-license":
        _emit(verify_license_token(args.token), as_json=True)
        return 0
    if args.command == "benchmark":
        _emit(benchmark_backends(args.iterations), as_json=True)
        return 0
    if args.command == "mcp":
        from .mcp_server import run_stdio_server

        run_stdio_server()
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
