#!/usr/bin/env python3
"""Copies data/services.json into bundid.nyx (between the two DATA marker lines).

The compiled program has no data folder, everything it knows lives inside the .nyx file, so run this after every change
of data/services.json:

    python tools/embed_data.py            writes bundid.nyx
    python tools/embed_data.py --check    only checks that bundid.nyx is up to date (exit code 1 if not)
"""
import json, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import data_check                                           # noqa: E402

APP_FILE = os.path.join(data_check.ROOT, "bundid.nyx")
BEGIN = "# --- DATA BEGIN (written by tools/embed_data.py, do not edit by hand) ---"
END = "# --- DATA END ---"


def block(data):
    """The Python lines for the .nyx file: one line per service so that changes show up well in a diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    parts = ['{"version":%s' % line(data["version"])]
    for key in ("categories", "levels", "regions"):
        parts.append('"%s":%s' % (key, line(data[key])))
    parts.append('"featured":%s' % line(data["featured"]))
    parts.append('"lifeevents":[\n' + ",\n".join(line(e) for e in data["lifeevents"]) + "\n]")
    rating = data["city_ratings"]
    parts.append('"city_ratings":{"min_checks":%s,"checklist":%s,"cities":[\n%s\n]}' % (
        line(rating["min_checks"]), line(rating["checklist"]), ",\n".join(line(c) for c in rating["cities"])))
    parts.append('"not_included":%s' % line(data["not_included"]))
    parts.append('"not_researched":%s' % line(data["not_researched"]))
    parts.append('"services":[\n' + ",\n".join(line(s) for s in data["services"]) + "\n]}")
    return "DATA = json.loads(r'''" + ",\n".join(parts) + "''')"


def embedded(text):
    """Finds the marked block.  The block is indented like the rest of <shared_code>; returns (match, indent)."""
    pattern = re.compile(r"^([ \t]*)" + re.escape(BEGIN) + r"\n(.*?)\n[ \t]*" + re.escape(END), re.S | re.M)
    found = pattern.search(text)
    if not found:
        raise SystemExit("bundid.nyx has no DATA BEGIN / DATA END lines")
    return found, found.group(1)


def indented(text, indent):
    return "\n".join(indent + line for line in text.split("\n"))


def main():
    data = data_check.load()
    problems = data_check.check(data)
    if problems:
        raise SystemExit("data/services.json has problems:\n" + "\n".join(problems))

    with open(APP_FILE, encoding="utf-8") as f:
        text = f.read()
    found, indent = embedded(text)
    wanted = indented(block(data), indent)

    if "--check" in sys.argv:
        if found.group(2) != wanted:
            raise SystemExit("bundid.nyx is out of date: run  python tools/embed_data.py")
        print("bundid.nyx is up to date (%d services)" % len(data["services"]))
        return

    new_text = text[:found.start()] + indent + BEGIN + "\n" + wanted + "\n" + indent + END + text[found.end():]
    if new_text != text:
        with open(APP_FILE, "w", encoding="utf-8", newline="\n") as f:
            f.write(new_text)
    print("%s: %d services embedded" % (os.path.basename(APP_FILE), len(data["services"])))


if __name__ == "__main__":
    main()
