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
        head = re.match(r"error(\[[EW]\d+\])?: (.*)", block)
        if not head:
            continue
        code = (head.group(1) or "error").strip("[]")
        msg = head.group(2)
        loc = re.search(r"^\s*--> (\S+?):(\d+)", block, re.M)
        attrs = f"title={code},"
        if loc:
            rel = loc.group(1).replace("\\", "/")
            rel = re.sub(r"^[A-Za-z]:/", "/", rel)
            attrs += f"file={rel},line={loc.group(2)}"
        help_line = next(
            (l.strip()[:140] for l in block.split("\n") if l.strip().startswith(("help:", "note:"))),
            "",
        )
        detail = f"{code}: {msg}" + (f" | expected vs found: {help_line}" if help_line else "")
        detail = detail.replace("%", "%25").replace("\r", " ").replace("\n", " ")[:500]
        print(f"::error {attrs}::{detail}")
        emitted += 1
        if emitted >= 45:
            break
    if not emitted:
        tail = [l for l in text.splitlines() if l.startswith(("error", "-->"))][-12:]
        for l in tail:
            print(f"::error::{l[:400]}")
            emitted += 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "build.log"))
