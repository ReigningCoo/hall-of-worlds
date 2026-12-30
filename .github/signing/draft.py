#!/usr/bin/env python3
"""For signing: the hidden draft with the files that need it, of which one
platform's (PLATFORM) are signed in a run.

    draft.py check            this platform's files are as they were handed over,
                              and what they and the signed one are called
    draft.py fetch <name>...  copies files here, if they are what `check` saw
    draft.py put <file>       adds the signed file, and writes signed.json

Every file is known by its SHA-256. `check` compares them with the server's
list, whose own hash came with the start of the run. The signing job is given
the hashes by the job before, never by the draft, so a file changed meanwhile
is noticed. signed.json goes on to `publish.py` as the run's artifact. It has
only the hash, as anybody logged in to GitHub can download an artifact. Nothing
in a file is run. Only Python itself is needed.
"""

import hashlib
import json
import sys
from pathlib import Path

from names import NAMES, filled, hashes, need, output, same_names, setting, signed, unsigned, version
from release import Release, check_each, download, whole
from words import run


def the_draft():
    tag = f"{version()}-unsigned"
    found = Release(setting("RELEASE_ID"), tag)
    found.now()
    return found


def check():
    mine, draft = unsigned(setting("PLATFORM")), the_draft()
    listing = f"checksums-{draft.tag}.txt"
    listed, files = draft.listed(listing, setting("CHECKSUMS")), draft.files()
    every = set().union(*(unsigned(platform) for platform in NAMES["sign"]))
    need(set(listed) <= every, "The checksum list names other files than those to sign")
    # Another platform's run may have added its own signed one
    same_names(set(files) - set(signed().values()), set(listed) | {listing})
    need(mine <= set(listed), "This platform's files aren't in the draft")
    whole(files, mine)
    check_each(files, listed, mine)
    output("hashes", json.dumps({name: listed[name] for name in sorted(mine)}))
    # For the signing job: the app, the list of what is in it, and the signed one
    app, *others = NAMES["sign"][setting("PLATFORM")]["unsigned"]
    output("unsigned", filled(app))
    output("listing", filled(others[0]) if others else "")
    output("signed", signed().get(setting("PLATFORM"), ""))


def fetch(*names):
    known, files = hashes(), the_draft().files()
    for name in names:
        need(name in known and name in files, f"Not in the draft: {name}")
        whole(files, [name])
        need(download(files[name], Path(name)) == known[name], f"Changed since it was checked: {name}")


def put(name):
    platform = setting("PLATFORM")
    need(name == signed().get(platform), f"Not this platform's signed file: {name}")
    data = Path(name).read_bytes()
    the_draft().upload(name, data)
    told = {"version": version(), "platform": platform, "sha256": hashlib.sha256(data).hexdigest()}
    Path("signed.json").write_text(json.dumps(told), "utf-8")


if __name__ == "__main__":
    run({"check": check, "fetch": fetch, "put": put}, __doc__, sys.argv[1:])
