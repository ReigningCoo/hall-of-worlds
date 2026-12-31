#!/usr/bin/env python3
"""Publishes a night's draft release with what is ready.

    publish.py check        the draft is as it was handed over, and so is what was signed
    publish.py gather       puts the signed files in it
    publish.py prepare      leaves only what is published, all of it checked
    publish.py publish      publishes it, once its tag is there
    publish.py unpublished  fails if it is published after all

The server says which runs' files to take (RUNS), and exactly those are
published: nothing is added to a release later (owner). Nothing in a file is
run. Only Python itself is needed.
"""

import datetime
import hashlib
import json
import sys
from pathlib import Path

from handed import signed_hashes
from names import NAMES, SUMS, hashes, need, output, plain, same_names, setting, signed, version
from notes import changes, notes
from release import (
    Release, ask, check_each, compare, download, nothing_public, remove, tag_commit, tag_is_free, whole,
)
from words import run


def the_release():
    return Release(setting("RELEASE_ID"), version())


def the_unsigned():
    return Release(setting("UNSIGNED_ID"), f"{version()}-unsigned")


def list_name():
    return f"checksums-{version()}.txt"


def copy_signed(name, digest):
    """A signed file from the other draft, as the run that signed it left it."""
    unsigned = the_unsigned()
    unsigned.now()
    files = unsigned.files()
    need(name in files, f"Not in the draft of unsigned files: {name}")
    path = Path(name)
    need(download(files[name], path) == digest, f"Changed since it was signed: {name}")
    data = path.read_bytes()
    path.unlink()
    return data


def check():
    changes()  # Before anything is done
    release = the_release()
    tag_is_free()
    release.now()
    listed, files = release.listed(list_name(), setting("CHECKSUMS")), release.files()
    need(set(listed) <= set(plain().values()), "The checksum list names other files than those of a release")
    for platform in NAMES["must"]:
        need(plain()[platform] in listed, f"No version comes out without its {platform} files")
    # An earlier try may have put signed ones there
    same_names(set(files) - set(signed().values()), set(listed) | {list_name()})
    whole(files, listed)
    check_each(files, listed, listed)
    output("hashes", json.dumps(listed | signed_hashes()))


def gather():
    release, wanted = the_release(), hashes()
    release.now()
    for name in sorted(set(wanted) & set(signed().values())):
        there = release.files().get(name)
        if not there or there["state"] != "uploaded" or there["digest"] != f"sha256:{wanted[name]}":
            release.upload(name, copy_signed(name, wanted[name]))
    files = release.files()
    same_names(set(files) - {list_name(), SUMS}, set(wanted))
    whole(files, wanted)
    compare(files, wanted)


def sums(wanted):
    return "".join(f"{digest}  {name}\n" for name, digest in sorted(wanted.items())).encode()


def prepare():
    need(setting("MODE") == "publish", "This run doesn't publish")
    # Or a later failure would take back a published version's tag
    tag_is_free()
    release, wanted = the_release(), hashes()
    release.now()
    files = release.files()
    # What isn't published, or nothing if an earlier try got further
    leave = {list_name(), SUMS} & set(files)
    same_names(set(files) - leave, set(wanted))
    whole(files, wanted)
    compare(files, wanted)
    for name in sorted(leave):
        remove(files[name])
    release.upload(SUMS, sums(wanted))


def publish():
    need(setting("MODE") == "publish", "This run doesn't publish")
    need(tag_commit() == setting("GITHUB_SHA"), "The version's tag isn't there, or is on another commit")
    release, wanted = the_release(), hashes()
    today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    words = {
        "name": f"Nightly {version()} ({today})",
        "body": notes(set(wanted), today),
        "prerelease": True,
        "draft": False,
        "make_latest": "false",
    }
    wanted[SUMS] = hashlib.sha256(sums(wanted)).hexdigest()
    release.now()
    files = release.files()
    same_names(set(files), set(wanted))
    whole(files, files)
    compare(files, wanted)
    with ask("PATCH", release.address, data=json.dumps(words).encode()) as answer:
        found = json.load(answer)
    need(found["draft"] is False, "GitHub didn't publish it")
    # Nothing can undo it now, but somebody should know
    files = release.files()
    need(found["tag_name"] == version() and set(files) == set(wanted), "PUBLISHED, but changed at the last moment")
    compare(files, wanted)
    print(f"Published: {found['html_url']}")


def unpublished():
    the_release().now()
    nothing_public()  # Nor another release, whose tag it would be


if __name__ == "__main__":
    run({"check": check, "gather": gather, "prepare": prepare, "publish": publish,
         "unpublished": unpublished}, __doc__, sys.argv[1:])
