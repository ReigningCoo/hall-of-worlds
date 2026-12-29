#!/usr/bin/env python3
"""Checks that a finished .dmg holds what was audited before it was signed, and
nothing else.

    check_dmg.py <hall-of-worlds.dmg> <list.txt>

For macOS, with nothing beside it: the machine that signs has no source. The
list is the one `pack_mac.py` wrote. Every file must be there unchanged. Signing
changes the two programs, so they are compared without their signatures, by the
list's `code` lines. Signing and Apple's ticket add the files in ADDED, and the
.dmg a link to Applications. macOS can also attach details to a file (its
extended attributes), which a .dmg keeps: only those in ATTRIBUTES may be there.
Prints what differs, and then exits with 1.
"""

import hashlib
import os
import plistlib
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

APP = "Hall of Worlds.app/Contents/"
SEAL = APP + "_CodeSignature/CodeResources"
TICKET = APP + "CodeResources"
LINK = ("Applications", "/Applications")
# None: a .dmg made and signed as ours is has no attributes at all
ATTRIBUTES = frozenset()

PROGRAM, UNIVERSAL = b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe"
SEGMENT, SIGNATURE = 0x19, 0x1D


def code_hash(data):
    """The hash of a universal program as if it had never been signed."""
    if data[:4] != UNIVERSAL:
        raise ValueError("not a program for both kinds of Mac")
    halves, end = [], 8
    for index in range(struct.unpack_from(">I", data, 4)[0]):
        kind, sort, at, size, _ = struct.unpack_from(">5I", data, 8 + index * 20)
        halves.append((at, size, struct.pack(">2I", kind, sort)))
        end += 20
    whole = hashlib.sha256()
    for at, size, kind in sorted(halves):
        # Only zeros between the halves, or there is something hidden there
        if any(data[end:at]) or at < end or at + size > len(data):
            raise ValueError("something between the halves of a program")
        end = at + size
        whole.update(kind + half_hash(data[at:end]))
    if end != len(data):
        raise ValueError("something after the end of a program")
    return whole.hexdigest()


def half_hash(data):
    if data[:4] != PROGRAM:
        raise ValueError("a half that isn't a program")
    count, size = struct.unpack_from("<2I", data, 16)
    at = commands_end = 32
    commands_end += size
    code_end, commands, kept = len(data), b"", 0
    for _ in range(count):
        command, length = struct.unpack_from("<2I", data, at)
        if length < 8:
            raise ValueError("a command of no size")
        one = data[at:at + length]
        at += length
        if command == SIGNATURE:
            code_end, signed = struct.unpack_from("<2I", one, 8)
            if code_end + signed != len(data):
                raise ValueError("something after a program's signature")
            continue
        # The last part of a program, which the signature is in and makes longer
        if command == SEGMENT and one[8:24].rstrip(b"\0") == b"__LINKEDIT":
            one = one[:32] + bytes(8) + one[40:48] + bytes(8) + one[56:]
        commands, kept = commands + one, kept + 1
    if at != commands_end:
        raise ValueError("commands of another size than they say")
    # Zeros are left after the commands, where the signature's own goes, and
    # after the code, so the signature begins at a multiple of 16
    head = data[:16] + struct.pack("<2I", kept, len(commands)) + data[24:32]
    rest = data[commands_end:code_end]
    padding = len(rest) - len(rest.lstrip(b"\0"))
    start = commands_end + padding
    code = rest[padding:].rstrip(b"\0")
    return hashlib.sha256(head + commands + struct.pack("<Q", start) + code).digest()


def read_list(text):
    """The list's files, and its programs' `code` hashes, by name."""
    files, codes = {}, {}
    for line in text.splitlines():
        first, digest, name = line.split(" ", 2)
        if name in (codes if first == "code" else files):
            raise ValueError(f"twice in the list: {name}")
        if first == "code":
            codes[name] = digest
        else:
            files[name] = (first, digest)
    if not files or len(codes) != 2 or not codes.keys() <= files.keys():
        raise ValueError("not a list of the Mac's files")
    return files, codes


def differences(root, files, codes):
    """What isn't as the list says in the folder a .dmg is opened in."""
    left = dict(files)
    for path in sorted(root.rglob("*")):
        name = path.relative_to(root).as_posix()
        if path.is_symlink():
            if (name, os.readlink(path)) != LINK:
                yield f"a link that isn't the one to Applications: {name}"
        elif path.is_dir():
            if not any(one.startswith(name + "/") for one in (*files, SEAL)):
                yield f"a folder that isn't in the list: {name}"
        elif not path.is_file():
            yield f"neither a file, a folder nor a link: {name}"
        elif name in left:
            mode, digest = left.pop(name)
            data = path.read_bytes()
            if name in codes:
                try:
                    same = code_hash(data) == codes[name]
                except (ValueError, struct.error) as error:
                    yield f"can't be read, {error}: {name}"
                    continue
            else:
                same = hashlib.sha256(data).hexdigest() == digest
            if not same:
                yield f"changed: {name}"
            if (path.stat().st_mode & 0o100 != 0) != (mode == "755"):
                yield f"may be run, or not, unlike in the list: {name}"
        elif name == SEAL:
            yield from seal(path.read_bytes(), files)
        elif name != TICKET:
            yield f"not in the list: {name}"
    yield from (f"missing: {name}" for name in left)
    if not (root / LINK[0]).is_symlink():
        yield "no link to Applications"


def seal(data, files):
    """The app's list of its own files, which codesign writes."""
    for part, sealed in plistlib.loads(data).items():
        if part not in ("files", "files2", "rules", "rules2"):
            yield f"something else in the app's seal: {part}"
        elif part.startswith("files"):
            yield from (f"sealed, but not in the list: {name}" for name in sealed if APP + name not in files)


def attributes(root):
    """The attributes that shouldn't be there, by name only, as one may hold a
    folder or a web address of whoever made it."""
    # -s: the link's own, not those of what it leads to
    said = subprocess.run(["xattr", "-r", "-s", str(root)], check=True, capture_output=True, text=True).stdout
    for line in said.splitlines():
        where, _, name = line.rpartition(": ")
        if name not in ATTRIBUTES:
            yield f"an attribute that shouldn't be there, {name}: {where.removeprefix(str(root)).lstrip('/')}"


def main(dmg, listing):
    files, codes = read_list(Path(listing).read_text("utf-8"))
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["hdiutil", "attach", dmg, "-nobrowse", "-readonly", "-mountpoint", folder],
                       check=True, stdout=subprocess.DEVNULL)
        try:
            found = [*differences(Path(folder), files, codes), *attributes(Path(folder))]
        finally:
            subprocess.run(["hdiutil", "detach", folder, "-quiet"], check=False)
    for one in found:
        print(one)
    print(f"==> FAILED: {len(found)} differences" if found
          else f"==> The .dmg holds the {len(files)} files that were audited, and nothing else")
    return 1 if found else 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("Usage: check_dmg.py <hall-of-worlds.dmg> <list.txt>")
    sys.exit(main(*sys.argv[1:]))
