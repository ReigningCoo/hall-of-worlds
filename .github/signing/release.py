"""Draft releases on GitHub, with their files and their tag.
Only Python itself is needed."""

import hashlib
import json
import re
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

from names import HASH, need, read_list, setting, version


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


def read(address):
    with ask("GET", address) as answer:
        return json.load(answer)


def read_if_there(address):
    try:
        return read(address)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise


class Release:
    """One release, by its id, which must have this tag's name."""

    def __init__(self, number, tag):
        need(re.fullmatch(r"[0-9]{1,20}", number), "The release's id isn't a number")
        self.address, self.tag = f"{repository()}/releases/{number}", tag

    def now(self):
        found = read(self.address)
        need(found["draft"] is True, "The release is public already")
        need(found["tag_name"] == self.tag, "The release is for another version")
        return found

    def files(self):
        """Its files by name: every page of them. Another run may still be
        adding one, so `whole` says which must be there completely."""
        found, page = {}, 1
        while True:
            some = read(f"{self.address}/assets?per_page=100&page={page}")
            for one in some:
                need(one["name"] not in found, f"Twice in the release: {one['name']}")
                found[one["name"]] = one
            if len(some) < 100:
                return found
            page += 1

    def upload(self, name, data):
        """Adds a file to the draft, in place of one left by an earlier try."""
        address = self.now()["upload_url"].split("{")[0] + "?" + urllib.parse.urlencode({"name": name})
        if (old := self.files().get(name)):
            remove(old)
        ask("POST", address, data=data, kind="application/octet-stream").close()

    def listed(self, name, wanted):
        """The files its list of checksums names, once the list is the one with
        this SHA-256."""
        need(HASH.fullmatch(wanted), "The checksum list's own hash isn't a SHA-256")
        files = self.files()
        need(name in files, f"Not in the draft: {name}")
        whole(files, [name])
        listing = Path(name)
        need(download(files[name], listing) == wanted, "The checksum list isn't the one handed over")
        return read_list(listing.read_text("utf-8"))


def whole(files, names):
    for name in sorted(names):
        need(files[name]["state"] == "uploaded", f"Not wholly uploaded: {name}")


def compare(files, wanted):
    """GitHub works out each file's digest itself as it is uploaded."""
    for name, digest in wanted.items():
        need(files[name]["digest"] == f"sha256:{digest}", f"Changed since it was checked: {name}")


def download(asset, path):
    """Copies a file here, and says its SHA-256."""
    digest = hashlib.sha256()
    address = f"{repository()}/releases/assets/{int(asset['id'])}"
    with ask("GET", address, accept="application/octet-stream") as answer, open(path, "wb") as file:
        while block := answer.read(1 << 20):
            digest.update(block)
            file.write(block)
    return digest.hexdigest()


def check_each(files, listed, names):
    """Downloads these files and compares each with the list."""
    wrong = []
    for name in sorted(names):
        path = Path(name)
        found = download(files[name], path)
        path.unlink()
        print(f"{found}  {name}")
        if found != listed[name]:
            wrong.append(name)
    need(not wrong, "Not as in the checksum list: " + ", ".join(wrong))


def remove(asset):
    ask("DELETE", f"{repository()}/releases/assets/{int(asset['id'])}").close()


# The version's tag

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
