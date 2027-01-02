# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Compares the library `zip` with the `zipfile` of Python, in both directions, on archives drawn from a seed.

Usage: python3 compare.py ZIPPER [ROUNDS] [SEED], where ZIPPER is examples/zipper.rs, built.
"""

import io
import random
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

PARTS = ("a", "b.txt", "with space", "café", "日本", "..x", "-v", "long" * 30)


class OneWay(io.RawIOBase):
    """A file that can't go back, so that `zipfile` writes the sizes behind the bytes."""

    def __init__(self) -> None:
        self.data = b""

    def writable(self) -> bool:
        return True

    def write(self, data) -> int:
        self.data += bytes(data)
        return len(data)


def content(rng: random.Random) -> bytes:
    size = rng.choice((0, 1, 100, 5000, 70_000, rng.randint(0, 200_000)))
    if rng.random() < 0.4:
        return rng.randbytes(size)
    word = rng.randbytes(rng.randint(1, 40))
    return (word * (size // len(word) + 1))[:size]


def tree(rng: random.Random) -> dict[str, bytes]:
    """Files by their names, none of which is the folder of another."""
    files: dict[str, bytes] = {}
    for _ in range(rng.randint(0, 12)):
        name = "/".join(rng.choice(PARTS) for _ in range(rng.randint(1, 3)))
        if not any(it == name or it.startswith(name + "/") or name.startswith(it + "/") for it in files):
            files[name] = content(rng)
    return files


def by_python(rng: random.Random, files: dict[str, bytes]) -> bytes:
    out = OneWay() if rng.random() < 0.3 else io.BytesIO()
    with zipfile.ZipFile(out, "w") as archive:
        for name, data in files.items():
            info = zipfile.ZipInfo(name, (rng.randint(1980, 2107), 2, 3, 4, 5, 6))
            info.compress_type = rng.choice((zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED))
            with archive.open(info, "w", force_zip64=rng.random() < 0.2) as file:
                file.write(data)
        archive.comment = rng.randbytes(rng.choice((0, 0, 30))).replace(b"P", b"")
    return out.data if isinstance(out, OneWay) else out.getvalue()


def files_below(folder: Path) -> dict[str, bytes]:
    return {it.relative_to(folder).as_posix(): it.read_bytes() for it in folder.rglob("*") if it.is_file()}


def main() -> int:
    zipper = Path(sys.argv[1]).resolve()
    rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 200
    rng = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    entries = refused = 0
    for number in range(rounds):
        with tempfile.TemporaryDirectory() as folder:
            here = Path(folder)
            files = tree(rng)
            entries += len(files)
            data = by_python(rng, files)
            (here / "python.zip").write_bytes(data)
            subprocess.run([zipper, "unpack", "python.zip", "out"], cwd=here, check=True)
            assert files_below(here / "out") == files, f"round {number}: what Python packed"
            subprocess.run([zipper, "pack", "../ours.zip", *files], cwd=here / "out", check=True)
            with zipfile.ZipFile(here / "ours.zip") as archive:
                assert archive.testzip() is None and archive.namelist() == list(files), f"round {number}: the list"
                assert {name: archive.read(name) for name in files} == files, f"round {number}: what the library packed"
            # Changed bytes: an error, or the right files, and never the end by a signal.
            for turn in range(5):
                broken = bytearray(data)
                for _ in range(rng.randint(1, 3)):
                    broken[rng.randrange(len(broken))] = rng.randrange(256)
                (here / "broken.zip").write_bytes(broken)
                done = subprocess.run([zipper, "unpack", "broken.zip", f"broken{turn}"], cwd=here, capture_output=True)
                assert done.returncode in (0, 1) and b"panicked" not in done.stderr, f"round {number}: {done}"
                refused += done.returncode
                if done.returncode == 0:
                    assert sorted(files_below(here / f"broken{turn}").values()) == sorted(files.values()), f"round {number}"
    print(f"{rounds} archives and {entries} files, the same both ways; {refused} of {5 * rounds} broken ones refused")
    return 0


if __name__ == "__main__":
    sys.exit(main())
