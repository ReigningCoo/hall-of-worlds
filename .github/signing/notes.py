"""The words of a release's page, from notes.md."""

from names import HERE, need, plain, signed, version

SHOWN = {"windows": "Windows", "linux": "Linux", "android": "Android", "mac": "macOS"}


def notes(there, today):
    """`there`: the files being published. The others never come."""
    files = plain() | signed()
    lines = []
    for line in (HERE / "notes.md").read_text("utf-8").splitlines():
        line = line.replace("{version}", version()).replace("{date}", today)
        if not any(f"`{name}`" in line and name not in there for name in files.values()):
            lines.append(line)
    text = "\n".join(lines) + "\n"
    need("{missing}" in text, "notes.md has no place for what is missing")
    missing = [f"**{shown}**" for one, shown in SHOWN.items() if files[one] not in there]
    said = f"Not ready in time for this version: {', '.join(missing)}.\n\n" if missing else ""
    return text.replace("{missing}\n", said)
