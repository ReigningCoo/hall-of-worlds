#!/usr/bin/env python3
"""Checks that a signed Android app is the unsigned one, byte for byte, but for
its signature.

    same_apk.py <unsigned.apk> <signed.apk>

The signature lies between a package's files and its list of them, so nothing
else changes but where that list begins.
"""

import struct
import sys
import zipfile
from pathlib import Path

MAGIC = b"APK Sig Block 42"
SIGNATURE = 0xF05368C0  # The kind Android 9 and newer reads
PADDING = 0x42726577
END = b"PK\5\6"  # What a package's last 22 bytes begin with
MOST_ZEROS = 4096  # Before the signature, as Android checks in steps of that


class Different(Exception):
    pass


def list_start(path):
    with zipfile.ZipFile(path) as package:
        return package.start_dir


def signature_start(data, end):
    """Where the signature that ends at `end` begins. Nothing else is in it."""
    if data[end - 16:end] != MAGIC:
        raise Different("There is no signature")
    size = struct.unpack_from("<Q", data, end - 24)[0]
    start = end - size - 8
    if start < 0 or struct.unpack_from("<Q", data, start)[0] != size:
        raise Different("The signature can't be read")
    kinds, at = [], start + 8
    while at < end - 24:
        length, kind = struct.unpack_from("<QI", data, at)
        kinds.append(kind)
        if kind == PADDING and data[at + 12:at + 8 + length].strip(b"\0"):
            raise Different("Something is hidden beside the signature")
        at += 8 + length
    if at != end - 24 or kinds not in ([SIGNATURE], [SIGNATURE, PADDING]):
        raise Different("Something else is beside the signature")
    return start


def check(unsigned, signed):
    before, after = Path(unsigned).read_bytes(), Path(signed).read_bytes()
    files, end = list_start(unsigned), list_start(signed)
    start = signature_start(after, end)
    zeros = after[files:start]
    if start < files or len(zeros) >= MOST_ZEROS or zeros.strip(b"\0") or after[:files] != before[:files]:
        raise Different("The files aren't as they were")
    if before[-22:-18] != END or after[-22:-18] != END:
        raise Different("Something is after the end")
    # The last lines say where the list begins, which moved
    if after[end:-6] != before[files:-6] or after[-2:] != before[-2:] or \
            struct.unpack_from("<I", after, len(after) - 6)[0] != end:
        raise Different("The list of files isn't as it was")


if __name__ == "__main__":
    try:
        check(*sys.argv[1:3])
    except (Different, struct.error, zipfile.BadZipFile) as why:
        sys.exit(f"{why}")
    print("The same app as before signing, but for its signature")
