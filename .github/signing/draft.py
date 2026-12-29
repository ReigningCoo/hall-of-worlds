#!/usr/bin/env python3
"""Reads, checks and publishes the draft release a night's builds are in.

    draft.py check            the draft is as it was handed over
    draft.py fetch <name>...  copies files here, if they are what `check` saw
    draft.py put <file>       adds a signed file
    draft.py prepare          leaves only what is published, all of it checked
    draft.py publish          publishes it, once its tag is there
    draft.py unpublished      fails if it is published after all

Every file is known by its SHA-256. `check` compares them with the server's
list, whose own hash came with the start of the run. Later jobs are given the
hashes by the job before, never by the draft, so a file changed meanwhile is
noticed. Nothing in a file is run. Only Python itself is needed.
"""

import datetime
import hashlib
import json
import sys
import urllib.error
from pathlib import Path

from release import (
    HASH, HERE, Refused, ask, assets, checksums_name, download, draft, expected, need, nothing_public,
    release_address, remove, setting, tag_commit, tag_is_free, upload, version, whole,
)

SUMS = "SHA256SUMS.txt"


def signed_hashes():
    """What the signing jobs made. Each hands on only a hash, whose setting
    expected.json names, as GitHub drops an output with a secret's text in it,
    and a file's name could hold one."""
    names = json.loads((HERE / "expected.json").read_text("utf-8"))["signed"]
    found = {name.replace("{version}", version()): setting(where) for name, where in names.items()}
    need(all(HASH.fullmatch(one) for one in found.values()), "A signed file's hash isn't one")
    return found


def output(name, value):
    with open(setting("GITHUB_OUTPUT"), "a", encoding="utf-8", newline="\n") as file:
        file.write(f"{name}={value}\n")


def same_names(found, wanted):
    for name in sorted(found - wanted):
        print(f"Not expected: {name!r}")
    for name in sorted(wanted - found):
        print(f"Missing: {name}")
    need(found == wanted, "The draft doesn't hold exactly the files it should. Run the failed job again if this "
                          "version was being published, or else make a new draft")


def hashes(name):
    """What an earlier job found, by file."""
    found = json.loads(setting(name))
    need(all(HASH.fullmatch(one) for one in found.values()), f"{name} aren't hashes")
    return found


# What each word does

def check():
    names = expected("published") | expected("to_sign")
    wanted = setting("CHECKSUMS")
    need(HASH.fullmatch(wanted), "The checksum list's own hash isn't a SHA-256")
    tag_is_free()
    draft()
    files = assets()
    same_names(set(files), names | {checksums_name()})
    whole(files, files)

    listing = Path(checksums_name())
    need(download(files[listing.name], listing) == wanted, "The checksum list isn't the one handed over")
    listed = {}
    for line in listing.read_text("utf-8").splitlines():
        digest, _, name = line.partition("  ")
        need(HASH.fullmatch(digest) and name and name not in listed, "The checksum list can't be read")
        listed[name] = digest
    same_names(set(listed), names)

    wrong = []
    for name in sorted(names):
        path = Path(name)
        found = download(files[name], path)
        path.unlink()
        print(f"{found}  {name}")
        if found != listed[name]:
            wrong.append(name)
    need(not wrong, "Not as in the checksum list: " + ", ".join(wrong))
    output("hashes", json.dumps(listed))
    output("ios", json.dumps(expected("ios")))


def fetch(*names):
    known, files = hashes("HASHES"), assets()
    draft()
    for name in names:
        need(name in known and name in files, f"Not in the draft: {name}")
        whole(files, [name])
        need(download(files[name], Path(name)) == known[name], f"Changed since it was checked: {name}")


def put(name):
    need(name in expected("signed"), f"Not a signed file: {name}")
    data = Path(name).read_bytes()
    upload(name, data)
    output("hash", hashlib.sha256(data).hexdigest())


def published_hashes():
    """Every file to publish and its hash, as found in this run."""
    known = hashes("HASHES")
    found = {name: known[name] for name in expected("published")}
    return found | signed_hashes()


def compare(files, wanted):
    """GitHub works out each file's digest itself as it is uploaded."""
    for name, digest in wanted.items():
        need(files[name]["digest"] == f"sha256:{digest}", f"Changed since it was checked: {name}")


def sums(wanted):
    return "".join(f"{digest}  {name}\n" for name, digest in sorted(wanted.items())).encode()


def prepare():
    need(setting("MODE") == "publish", "This run is a test")
    # Or a later failure would take back a published version's tag
    tag_is_free()
    wanted, files = published_hashes(), assets()
    draft()
    # All that isn't published, or nothing if an earlier try got further
    leave = (expected("to_sign") | {checksums_name(), SUMS}) & set(files)
    same_names(set(files) - leave, set(wanted))
    whole(files, wanted)
    compare(files, wanted)
    for name in sorted(leave):
        remove(files[name])
    upload(SUMS, sums(wanted))


def publish():
    need(setting("MODE") == "publish", "This run is a test")
    need(tag_commit() == setting("GITHUB_SHA"), "The version's tag isn't there, or is on another commit")
    wanted = published_hashes()
    wanted[SUMS] = hashlib.sha256(sums(wanted)).hexdigest()
    today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    notes = (HERE / "notes.md").read_text("utf-8")
    words = {
        "name": f"Nightly {version()} ({today})",
        "body": notes.replace("{version}", version()).replace("{date}", today),
        "prerelease": True,
        "draft": False,
        "make_latest": "false",
    }
    draft()
    files = assets()
    same_names(set(files), set(wanted))
    whole(files, files)
    compare(files, wanted)
    with ask("PATCH", release_address(), data=json.dumps(words).encode()) as answer:
        found = json.load(answer)
    need(found["draft"] is False, "GitHub didn't publish it")
    # Nothing can undo it now, but somebody should know
    files = assets()
    need(found["tag_name"] == version() and set(files) == set(wanted), "PUBLISHED, but changed at the last moment")
    compare(files, wanted)
    print(f"Published: {found['html_url']}")


def unpublished():
    draft()
    nothing_public()  # Nor another release, whose tag it would be


def main(arguments):
    words = {"check": check, "fetch": fetch, "put": put, "prepare": prepare,
             "publish": publish, "unpublished": unpublished}
    if not arguments or arguments[0] not in words:
        sys.exit(__doc__)
    try:
        words[arguments[0]](*arguments[1:])
    except Refused as why:
        sys.exit(f"::error::{why}")
    except urllib.error.HTTPError as error:
        sys.exit(f"::error::GitHub answered {error.code} ({error.reason}) to `{arguments[0]}`")
    except (urllib.error.URLError, TimeoutError) as error:
        sys.exit(f"::error::GitHub couldn't be reached for `{arguments[0]}`: {error}")


if __name__ == "__main__":
    main(sys.argv[1:])
