#!/usr/bin/env python3
"""Summarize Rust (cargo-llvm-cov JSON) and Kotlin (Kover XML) coverage reports into Markdown."""

from __future__ import annotations

import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

MARKER = "<!-- nomibot-coverage-report -->"


def format_metric(covered: int, total: int) -> str:
    if total <= 0:
        return "N/A"
    pct = (covered / total) * 100.0
    return f"{pct:.1f}% ({covered:,}/{total:,})"


def parse_llvm_cov_summary(path: Path) -> dict[str, tuple[int, int]]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    totals = payload["data"][0]["totals"]
    result: dict[str, tuple[int, int]] = {}
    for key in ("lines", "functions", "regions"):
        entry = totals.get(key) or {}
        covered = int(entry.get("covered", 0))
        count = int(entry.get("count", 0))
        result[key] = (covered, count)
    return result


def parse_kover_xml(path: Path) -> tuple[dict[str, tuple[int, int]], list[tuple[str, int, int]]]:
    tree = ET.parse(path)
    root = tree.getroot()
    totals: dict[str, tuple[int, int]] = {}
    for counter in root.findall("counter"):
        ctype = (counter.attrib.get("type") or "").upper()
        missed = int(counter.attrib.get("missed", 0))
        covered = int(counter.attrib.get("covered", 0))
        totals[ctype] = (covered, covered + missed)

    packages: list[tuple[str, int, int]] = []
    for pkg in root.findall("package"):
        name = pkg.attrib.get("name", "").replace("/", ".")
        line_counter = next(
            (c for c in pkg.findall("counter") if (c.attrib.get("type") or "").upper() == "LINE"),
            None,
        )
        if line_counter is not None:
            missed = int(line_counter.attrib.get("missed", 0))
            covered = int(line_counter.attrib.get("covered", 0))
            packages.append((name, covered, covered + missed))
    packages.sort(key=lambda item: item[0])
    return totals, packages


def build_markdown(
    rust_desktop: Path | None,
    mobile_rust: Path | None,
    mobile_kotlin: Path | None,
) -> str:
    rows: list[str] = []
    total_lines_covered = 0
    total_lines_count = 0
    kover_packages: list[tuple[str, int, int]] = []

    if rust_desktop and rust_desktop.is_file():
        m = parse_llvm_cov_summary(rust_desktop)
        lc, lt = m["lines"]
        fc, ft = m["functions"]
        rc, rt = m["regions"]
        total_lines_covered += lc
        total_lines_count += lt
        rows.append(
            f"| Desktop & Engine (Rust) | {format_metric(lc, lt)} | {format_metric(rc, rt)} | {format_metric(fc, ft)} |"
        )
    elif rust_desktop:
        rows.append("| Desktop & Engine (Rust) | Missing report | — | — |")

    if mobile_rust and mobile_rust.is_file():
        m = parse_llvm_cov_summary(mobile_rust)
        lc, lt = m["lines"]
        fc, ft = m["functions"]
        rc, rt = m["regions"]
        total_lines_covered += lc
        total_lines_count += lt
        rows.append(
            f"| Mobile SDK & FFI (Rust) | {format_metric(lc, lt)} | {format_metric(rc, rt)} | {format_metric(fc, ft)} |"
        )
    elif mobile_rust:
        rows.append("| Mobile SDK & FFI (Rust) | Missing report | — | — |")

    if mobile_kotlin and mobile_kotlin.is_file():
        m, kover_packages = parse_kover_xml(mobile_kotlin)
        lc, lt = m.get("LINE", (0, 0))
        bc, bt = m.get("BRANCH", (0, 0))
        ic, it = m.get("INSTRUCTION", (0, 0))
        total_lines_covered += lc
        total_lines_count += lt
        rows.append(
            f"| Mobile App & SDK (Kotlin KMP) | {format_metric(lc, lt)} | Branch: {format_metric(bc, bt)} | Instr: {format_metric(ic, it)} |"
        )
    elif mobile_kotlin:
        rows.append("| Mobile App & SDK (Kotlin KMP) | Missing report | — | — |")

    if total_lines_count > 0:
        rows.append(
            f"| **Overall (Weighted Lines)** | **{format_metric(total_lines_covered, total_lines_count)}** | — | — |"
        )

    lines = [
        MARKER,
        "## Test Coverage Report",
        "",
        "| Suite | Line Coverage | Regions / Branches | Functions / Instructions |",
        "| :--- | ---: | ---: | ---: |",
        *rows,
    ]

    if kover_packages:
        lines.extend(
            [
                "",
                "<details>",
                "<summary>Kotlin KMP package line coverage (Kover)</summary>",
                "",
                "| Package | Line Coverage |",
                "| :--- | ---: |",
            ]
        )
        for name, covered, total in kover_packages:
            lines.append(f"| `{name}` | {format_metric(covered, total)} |")
        lines.extend(["", "</details>"])

    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-desktop", type=Path, help="Path to rust/ desktop cargo-llvm-cov summary JSON")
    parser.add_argument("--mobile-rust", type=Path, help="Path to mobile/rust/ cargo-llvm-cov summary JSON")
    parser.add_argument("--mobile-kotlin", type=Path, help="Path to Kover XML report")
    parser.add_argument("--output", type=Path, help="Optional output markdown file path")
    args = parser.parse_args()

    markdown = build_markdown(args.rust_desktop, args.mobile_rust, args.mobile_kotlin)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(markdown, encoding="utf-8")
    sys.stdout.write(markdown)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
