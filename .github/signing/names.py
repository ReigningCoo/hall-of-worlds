"""What a night's files are called, from expected.json, and its version."""

import json
import os
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
NAMES = json.loads((HERE / "expected.json").read_text("utf-8"))
# The last two stop at 999, as Android's own number has three digits for each
VERSION = re.compile(r"v(0|[1-9]\d*)\.(0|[1-9]\d{0,2})\.(0|[1-9]\d{0,2})(-test\d*)?")
HASH = re.compile(r"[0-9a-f]{64}")
SUMS = "SHA256SUMS.txt"


class Refused(Exception):
    """The draft, or what was asked, isn't as it must be."""


def need(true, why):
    if not true:
        raise Refused(why)


def setting(name):
    value = os.environ.get(name, "")
    need(value, f"{name} isn't set")
    return value


def output(name, value):
    with open(setting("GITHUB_OUTPUT"), "a", encoding="utf-8", newline="\n") as file:
        file.write(f"{name}={value}\n")


def version():
    value, mode = setting("VERSION"), setting("MODE")
    need(VERSION.fullmatch(value), "The version isn't like v0.2.0")
    need(mode in ("test", "publish"), "The mode isn't test or publish")
    need(mode == "test" or "-test" not in value, "A test version can't be published")
    return value


def start():
    """What every file's name begins with. The rest is its system, and its kind."""
    return NAMES["start"].replace("{version}", version())


def filled(ending):
    return f"{start()}-{ending}"


def plain():
    """The files that need no signing, by platform."""
    return {platform: filled(ending) for platform, ending in NAMES["plain"].items()}


def unsigned(platform):
    need(platform in NAMES["sign"], "Not a platform to sign")
    return {filled(ending) for ending in NAMES["sign"][platform]["unsigned"]}


def signed():
    """The signed files on the release page, by platform. iOS has none."""
    return {platform: filled(one["signed"]) for platform, one in NAMES["sign"].items() if one["signed"]}


def hashes():
    """What an earlier job found, by file."""
    found = json.loads(setting("HASHES"))
    need(found and all(HASH.fullmatch(one) for one in found.values()), "HASHES aren't hashes")
    return found


def same_names(found, wanted):
    for name in sorted(found - wanted):
        print(f"Not expected: {name!r}")
    for name in sorted(wanted - found):
        print(f"Missing: {name}")
    need(found == wanted, "The draft doesn't hold exactly the files it should. Run the failed job again if this "
                          "version was being published, or else make a new draft")


def read_list(text):
    """A list of checksums, by file."""
    listed = {}
    for line in text.splitlines():
        digest, _, name = line.partition("  ")
        need(HASH.fullmatch(digest) and name and name not in listed, "The checksum list can't be read")
        listed[name] = digest
    return listed
