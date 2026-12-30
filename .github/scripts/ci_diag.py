"""Emit rustc diagnostics as GitHub workflow annotations (::error::).

Temporary helper used while resolving the upstream v0.7.1 merge so that compiler
errors are readable through the Checks API (raw job logs are not fetchable here).
"""
import re
import sys


def main(path: str) -> int:
    try:
        text = open(path, encoding="utf-8", errors="replace").read()
    except OSError as exc:
        print(f"::warning::ci_diag could not read {path}: {exc}")
        return 0
    blocks = re.split(r"(?m)^(?=error(?:\[[EW]\d+\])?:)", text)
    emitted = 0
    for block in blocks:
        head = re.match(r"error(?:\[[EW]\d+\])?: .*", block)
        if not head:
            continue
        loc = re.search(r"^\s*--> (\S+?):(\d+)", block, re.M)
        detail = head.group(0)
        if loc:
            detail += f" | {loc.group(1)}:{loc.group(2)}"
        help_lines = [
            l.strip() for l in block.split("\n") if l.strip().startswith("help:")
        ]
        if help_lines:
            detail += " | " + help_lines[0][:120]
        detail = detail.replace("%", "%25").replace("\r", " ")[:400]
        print(f"::error::{detail}")
        emitted += 1
        if emitted >= 40:
            break
    if not emitted:
        print("::warning::ci_diag found no rustc error blocks in the log tail")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "build.log"))
