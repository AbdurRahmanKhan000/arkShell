#!/usr/bin/env python3
"""Seal a built arkShell.exe with its own SHA-256 fingerprint.

The seal is a 48-byte trailer at the end of the file: a 16-byte marker
and the SHA-256 fingerprint of everything before it. A sealed copy
checks itself at start and refuses to run if it has been changed. A
copy built from source has no seal and runs normally.

Usage:
    python tools/stamp.py path/to/arkShell.exe           seal it
    python tools/stamp.py --check path/to/arkShell.exe   verify the seal

Sealing a file that is already sealed replaces the old seal. The
SHA-256 of the finished file is printed, so it can be published for
people to compare their copy against.
"""

import hashlib
import pathlib
import sys

MAGIC = b"SEALED-EXE-v1\0\0\0"
TRAILER_LEN = 16 + 32


def body_of(data: bytes) -> bytes:
    """The file without its seal, if it has one."""
    if len(data) >= TRAILER_LEN and data[-TRAILER_LEN:-32] == MAGIC:
        return data[:-TRAILER_LEN]
    return data


def seal(path: pathlib.Path) -> None:
    body = body_of(path.read_bytes())
    trailer = MAGIC + hashlib.sha256(body).digest()
    finished = body + trailer
    path.write_bytes(finished)
    print(f"sealed {path} ({len(finished)} bytes)")
    print(f"SHA-256: {hashlib.sha256(finished).hexdigest()}")


def check(path: pathlib.Path) -> int:
    data = path.read_bytes()
    if len(data) < TRAILER_LEN or data[-TRAILER_LEN:-32] != MAGIC:
        print(f"{path} has no seal (a copy built from source).")
        return 0
    body, stored = data[:-TRAILER_LEN], data[-32:]
    if hashlib.sha256(body).digest() == stored:
        print(f"{path} is genuine: the seal matches.")
        print(f"SHA-256: {hashlib.sha256(data).hexdigest()}")
        return 0
    print(f"{path} has been changed: the seal does not match.")
    return 1


def main(argv: list) -> int:
    args = [a for a in argv if a != "--check"]
    if len(args) != 1:
        print(__doc__)
        return 2
    path = pathlib.Path(args[0])
    if "--check" in argv:
        return check(path)
    seal(path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
