"""Classify only the explicit ADR-0024 documentation scope as lightweight."""

import datetime
import hashlib
import re
import subprocess
import sys


RIGHTS = "PROJECT-RIGHTS.md"
TABLE = "| 文件 | 内容 SHA-256 | 范围 |\n|---|---|---|\n"
DATE = re.compile(r"^采用日期：([0-9]{4}-[0-9]{2}-[0-9]{2})$", re.MULTILINE)
ROW = re.compile(r"\| ([^|]+) \| ([a-f0-9]{64}) \| ([^|]+) \|")


def plain_path(path):
    return re.fullmatch(r"[\w+./-]+", path) and not {
        "", ".", "..", ".git"
    }.intersection(path.lower().split("/"))


def document(path):
    return path in ("README.md", "AGENTS.md") or (
        path.startswith(("docs/spec/", "docs/proposals/")) and plain_path(path)
    )


def git(*args):
    return subprocess.check_output(["git", "--no-optional-locks", "--no-replace-objects", *args])


def rights_snapshot(oid, documents):
    """Validate each affected row and mask only its digest and the adoption date."""
    text = git("cat-file", "blob", oid).decode()
    header, body = text.split(TABLE)
    (date,) = DATE.findall(header)
    rows, separator, footer = body.partition("\n\n")
    if (not header.endswith("\n") or "|" in header or "|" in footer
            or text.count("采用日期：") != 1 or "\0" in text):
        raise ValueError("ambiguous rights table")
    seen = set()
    normalized = []
    for line in rows.split("\n"):
        row = ROW.fullmatch(line)
        if not row or not plain_path(row[1]) or row[1].casefold() in seen:
            raise ValueError("invalid or duplicate rights entry")
        path, digest, scope = row.groups()
        seen.add(path.casefold())
        if path in documents:
            blob = git("cat-file", "blob", documents.pop(path))
            if scope != "所选协议范围" and not scope.startswith("所选协议范围<br>公开说明："):
                raise ValueError("unexpected license scope")
            if hashlib.sha256(blob).hexdigest() != digest:
                raise ValueError("unverified document digest")
            line = line[:row.start(2)] + line[row.end(2):]
        normalized.append(line)
    if documents:
        raise ValueError("missing document digest")
    remainder = DATE.sub("采用日期：", header), normalized, separator, footer
    return datetime.date.fromisoformat(date), remainder


def docs_only(base, head):
    try:
        commits = [
            git("rev-parse", "--verify", "--quiet", "--end-of-options", ref + "^{commit}").strip()
            for ref in (base, head)
        ]
    except subprocess.CalledProcessError as error:
        if error.returncode == 1:  # Missing comparison revision.
            return False
        raise
    raw = git(
        "diff-tree", "--raw", "-r", "-z", "--no-commit-id", "--no-renames",
        "--no-abbrev", "--ignore-submodules=none", *commits, "--",
    )
    records = raw.decode().split("\0")
    if records.pop() or not records or len(records) % 2:
        return False
    blobs = {}
    modified_only = True
    for metadata, path in zip(records[::2], records[1::2]):
        if path in blobs or (path != RIGHTS and not document(path)):
            return False
        old_mode, new_mode, old, new, status = metadata.split()
        if (old_mode, new_mode, status) not in (
            (":100644", "100644", "M"),
            (":000000", "100644", "A"),
            (":100644", "000000", "D"),
        ):
            return False
        modified_only &= status == "M"
        blobs[path] = (old, new)
    if RIGHTS not in blobs:
        return True

    # Require a complete set of existing documents and a byte-identical remainder.
    rights = blobs.pop(RIGHTS)
    if not blobs or not modified_only:
        return False
    (start, before), (end, after) = (
        rights_snapshot(oid, {path: pair[i] for path, pair in blobs.items()})
        for i, oid in enumerate(rights)
    )
    return start <= end and before == after


if __name__ == "__main__":
    args = sys.argv[1:]
    if args[:1] == ["--paths"]:
        docs = len(args) > 1 and all(map(document, args[1:]))
    elif len(args) == 2:
        try:
            docs = docs_only(*args)
        except ValueError:
            docs = False
        except subprocess.CalledProcessError as error:
            sys.exit(f"Git classification failed (exit {error.returncode})")
    else:
        print("usage: scripts/classify-ci-change.sh BASE HEAD | --paths [PATH ...]", file=sys.stderr)
        sys.exit(64)
    print("docs" if docs else "code")
