"""What the signing runs hand over to `publish.py`: each signed file's hash.

Only a job of GitHub's can make a run's artifact, not the server that starts
all this. So a hash is taken from one only if the run is one of `sign.yml`, on
`main` of this repository, that worked."""

import io
import json
import zipfile

from names import HASH, need, setting, signed, version
from release import ask, read, repository

BIGGEST = 10_000


def runs():
    """The runs to take signed files from, by platform, as the server says."""
    found = json.loads(setting("RUNS"))
    need(isinstance(found, dict) and set(found) <= set(signed()), "RUNS names something else than signed platforms")
    need(all(type(number) is int and number > 0 for number in found.values()), "RUNS has an id that isn't one")
    return found


def handed(platform, number):
    """The signed file's hash."""
    run = read(f"{repository()}/actions/runs/{number}")
    need(run["path"].split("@")[0] == ".github/workflows/sign.yml" and run["event"] == "workflow_dispatch"
         and run["head_branch"] == "main" and run["head_repository"]["full_name"] == setting("GITHUB_REPOSITORY"),
         f"The run for {platform} isn't one that signs")
    need(run["status"] == "completed" and run["conclusion"] == "success", f"The run for {platform} didn't work")
    listed = read(f"{repository()}/actions/runs/{number}/artifacts?per_page=100")["artifacts"]
    mine = [one for one in listed if one["name"] == f"signed-{platform}" and not one["expired"]]
    need(len(mine) == 1 and mine[0]["size_in_bytes"] < BIGGEST, f"The run for {platform} handed nothing over")
    with ask("GET", f"{repository()}/actions/artifacts/{int(mine[0]['id'])}/zip") as answer:
        packed = zipfile.ZipFile(io.BytesIO(answer.read(BIGGEST * 2)))
    need(packed.namelist() == ["signed.json"] and packed.infolist()[0].file_size < BIGGEST,
         f"The run for {platform} handed something else over")
    told = json.loads(packed.read("signed.json"))
    need(told["version"] == version() and told["platform"] == platform, f"The run for {platform} signed another version")
    need(HASH.fullmatch(told["sha256"]), f"The hash for {platform} isn't one")
    return told["sha256"]


def signed_hashes():
    return {signed()[platform]: handed(platform, number) for platform, number in runs().items()}
