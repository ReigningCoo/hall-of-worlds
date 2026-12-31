"""The words of a release's page, from notes.md."""

import json
import os
import re

from names import HERE, VERSION, need, plain, signed, start

SHOWN = {"windows": "Windows", "linux": "Linux", "android": "Android", "mac": "macOS"}


def shown(title):
    """A title as plain words: nothing in it is a link, a picture, a name to
    tell or an issue of this repository. Only `code` stays as it is."""
    parts = re.split(r"(`[^`]+`)", title)
    for at in range(0, len(parts), 2):  # Those between are code
        words = re.sub(r"([\\`*_\[\]<>|~&])", r"\\\1", parts[at])
        parts[at] = re.sub(r"([@#](?=\w)|:(?=//))", "\\1\u200b", words)
    return "".join(parts)


def changes():
    """What the server says has changed, in CHANGES: {} if it can't tell."""
    said = json.loads(os.environ.get("CHANGES") or "{}")
    if said == {}:
        return ""
    need(isinstance(said, dict) and set(said) == {"since", "changes"}, "The list of changes can't be read")
    since, titles = said["since"], said["changes"]
    need(isinstance(since, str) and VERSION.fullmatch(since), "The changes are since no version")
    need(isinstance(titles, list) and len(titles) <= 100
         and all(isinstance(one, str) and 0 < len(one) <= 200 and one.isprintable() for one in titles),
         "A change isn't a line of words")
    lines = [f"- {shown(one)}" for one in titles] or ["Nothing in the game itself."]
    return "\n".join([f"## What's changed since {since}", "", *lines])


def notes(there, today):
    """`there`: the files being published. The others never come."""
    files = plain() | signed()
    lines = []
    for line in (HERE / "notes.md").read_text("utf-8").splitlines():
        line = line.replace("{start}", start()).replace("{date}", today)
        if not any(f"`{name}`" in line and name not in there for name in files.values()):
            lines.append(line)
    text = "\n".join(lines) + "\n"
    need("{missing}" in text, "notes.md has no place for what is missing")
    need(text.endswith("\n\n{changes}\n"), "notes.md has no place for the changes")
    missing = [f"**{name}**" for one, name in SHOWN.items() if files[one] not in there]
    said = f"Not ready in time for this version: {', '.join(missing)}.\n\n" if missing else ""
    text = text.replace("{missing}\n", said)
    # Last, as whatever is in a title is only words
    return (text.removesuffix("{changes}\n") + changes()).rstrip("\n") + "\n"
