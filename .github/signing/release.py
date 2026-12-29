"""A night's draft release on GitHub, for `draft.py`: what is asked for, the
release, its files and its tag. Only Python itself is needed."""

import hashlib
import json
import os
import re
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
# The last two stop at 999, as Android's own number has three digits for each
VERSION = re.compile(r"v(0|[1-9]\d*)\.(0|[1-9]\d{0,2})\.(0|[1-9]\d{0,2})(-test\d*)?")
HASH = re.compile(r"[0-9a-f]{64}")


class Refused(Exception):
    """The draft, or what was asked, isn't as it must be."""


def need(true, why):
    if not true:
        raise Refused(why)


def setting(name):
    value = os.environ.get(name, "")
    need(value, f"{name} isn't set")
    return value


def version():
    value, mode = setting("VERSION"), setting("MODE")
    need(VERSION.fullmatch(value), "The version isn't like v0.2.0")
    need(mode in ("test", "publish"), "The mode is neither test nor publish")
    need(mode == "test" or "-test" not in value, "A test version can't be published")
    return value


def expected(kind):
    names = json.loads((HERE / "expected.json").read_text("utf-8"))
    if kind == "ios":
        return names["ios"]
    found = list(names[kind]) + (names["to_sign_ios"] if kind == "to_sign" and names["ios"] else [])
    return {name.replace("{version}", version()) for name in found}


def checksums_name():
    return f"checksums-{version()}.txt"


# GitHub

def ask(method, address, data=None, kind="application/json", accept="application/vnd.github+json"):
    """GitHub's answer, still open. The token isn't sent on when GitHub answers
    with the address of the place it really keeps a file."""
    request = urllib.request.Request(address, data=data, method=method)
    request.add_unredirected_header("Authorization", "Bearer " + setting("GH_TOKEN"))
    request.add_header("Accept", accept)
    request.add_header("X-GitHub-Api-Version", "2022-11-28")
    if data is not None:
        request.add_header("Content-Type", kind)
    return urllib.request.urlopen(request, timeout=300)


def repository():
    return f"{setting('GITHUB_API_URL')}/repos/{setting('GITHUB_REPOSITORY')}"


def release_address():
    number = setting("RELEASE_ID")
    need(re.fullmatch(r"[0-9]{1,20}", number), "The release's id isn't a number")
    return f"{repository()}/releases/{number}"


def read(address):
    with ask("GET", address) as answer:
        return json.load(answer)


def draft():
    """The release, which must be this version's and not public."""
    found = read(release_address())
    need(found["draft"] is True, "The release is public already")
    need(found["tag_name"] == version(), "The draft is for another version")
    return found


def assets():
    """The draft's files by name: every page of them. Another job may still be
    adding one, so `whole` says which must be there completely."""
    found, page = {}, 1
    while True:
        some = read(f"{release_address()}/assets?per_page=100&page={page}")
        for one in some:
            need(one["name"] not in found, f"Twice in the draft: {one['name']}")
            found[one["name"]] = one
        if len(some) < 100:
            return found
        page += 1


def whole(files, names):
    for name in sorted(names):
        need(files[name]["state"] == "uploaded", f"Not wholly uploaded: {name}")


def read_if_there(address):
    try:
        return read(address)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise


def tag_commit():
    """What the version's tag is on, or None without one."""
    found = read_if_there(f"{repository()}/git/ref/tags/{version()}")
    return found and found["object"]["sha"]


def nothing_public():
    need(read_if_there(f"{repository()}/releases/tags/{version()}") is None, f"{version()} is published already")


def tag_is_free():
    """No tag yet, or one an interrupted run left: it is on this run's commit,
    and nothing was published with it."""
    commit, name = tag_commit(), version()
    if commit is None:
        return
    nothing_public()
    need(commit == setting("GITHUB_SHA"),
         f"The tag {name} is on another commit, with nothing published: an administrator must delete it first")
    print(f"An interrupted run left the tag {name}: carrying on with it")


def download(asset, path):
    """Copies a file here, and says its SHA-256."""
    digest = hashlib.sha256()
    address = f"{repository()}/releases/assets/{int(asset['id'])}"
    with ask("GET", address, accept="application/octet-stream") as answer, open(path, "wb") as file:
        while block := answer.read(1 << 20):
            digest.update(block)
            file.write(block)
    return digest.hexdigest()


def remove(asset):
    ask("DELETE", f"{repository()}/releases/assets/{int(asset['id'])}").close()


def upload(name, data):
    """Adds a file, in place of one left by an earlier try."""
    old = assets().get(name)
    if old:
        remove(old)
    address = draft()["upload_url"].split("{")[0] + "?" + urllib.parse.urlencode({"name": name})
    ask("POST", address, data=data, kind="application/octet-stream").close()
