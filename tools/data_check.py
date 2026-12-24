#!/usr/bin/env python3
"""Checks data/services.json.  Used by tools/embed_data.py and by the tests.

    python tools/data_check.py          prints the problems (exit code 1) or "ok"
"""
import datetime, json, os, re, sys
from urllib.parse import urlsplit

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA_FILE = os.path.join(ROOT, "data", "services.json")

USAGES = {"login", "mailbox"}
CONFIDENCE = {"official", "secondary"}
HUES = {"orange", "blue", "violet", "green", "red", "teal", "slate"}
TRIPLE = "'" * 3
REQUIRED = ("id", "name", "operator", "desc", "category", "level", "region", "url", "usage", "confidence", "source", "checked")


def load(path=DATA_FILE):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def web_address(value):
    parts = urlsplit(value)
    return parts.scheme == "https" and bool(parts.netloc) and " " not in value


def check(data):
    """Returns a list of problems (empty = fine)."""
    problems, seen = [], set()

    def need_both_languages(where, value):
        if not isinstance(value, dict) or set(value) != {"de", "en"} or not all(isinstance(v, str) and v.strip() for v in value.values()):
            problems.append("%s: needs non-empty de and en text" % where)

    for key in ("categories", "levels", "regions"):
        for code, label in data.get(key, {}).items():
            need_both_languages("%s.%s" % (key, code), label)

    for entry in data.get("services", []):
        name = entry.get("id", "?")
        for field in REQUIRED:
            if field not in entry:
                problems.append("%s: missing %s" % (name, field))
        if problems and any(p.startswith(name + ": missing") for p in problems):
            continue

        if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", name):
            problems.append("%s: id must be lower case letters, digits and hyphens" % name)
        if name in seen:
            problems.append("%s: id used twice" % name)
        seen.add(name)

        need_both_languages(name + ".name", entry["name"])
        need_both_languages(name + ".desc", entry["desc"])
        if "note" in entry:
            need_both_languages(name + ".note", entry["note"])

        if entry["category"] not in data["categories"]:
            problems.append("%s: unknown category %s" % (name, entry["category"]))
        if entry["level"] not in data["levels"]:
            problems.append("%s: unknown level %s" % (name, entry["level"]))
        if entry["region"] not in data["regions"]:
            problems.append("%s: unknown region %s" % (name, entry["region"]))
        if entry["level"] == "federal" and entry["region"] != "DE":
            problems.append("%s: federal entries use region DE" % name)
        if entry["level"] != "federal" and entry["region"] == "DE":
            problems.append("%s: state and municipal entries need a state code" % name)
        if entry["usage"] not in USAGES:
            problems.append("%s: usage must be one of %s" % (name, sorted(USAGES)))
        if entry["confidence"] not in CONFIDENCE:
            problems.append("%s: confidence must be one of %s" % (name, sorted(CONFIDENCE)))

        if not web_address(entry["url"]):
            problems.append("%s: url must be a https address" % name)
        source = entry["source"]
        if not isinstance(source, dict) or not web_address(source.get("url", "")) or not source.get("label"):
            problems.append("%s: source needs an https url and a label" % name)

        try:
            datetime.date.fromisoformat(entry["checked"])
        except ValueError:
            problems.append("%s: checked must be a date like 2026-12-23" % name)

        # The data is placed inside the .nyx file as text: these characters would confuse its reader.
        text = json.dumps(entry, ensure_ascii=False)
        if "<" in text or ">" in text or "'''" in text:
            problems.append("%s: the characters < and > and a triple quote are not allowed in the text" % name)

    for entry in data.get("not_included", []):
        need_both_languages("not_included: " + str(entry.get("name")), entry.get("name"))
        need_both_languages("not_included: " + str(entry.get("name")), entry.get("reason"))
    for entry in data.get("not_researched", []):
        need_both_languages("not_researched: " + str(entry), entry)

    for entry in data.get("not_included", []):
        if "region" in entry and entry["region"] not in data["regions"]:
            problems.append("not_included %s: unknown region" % entry["name"]["de"])
        if "url" in entry and not web_address(entry["url"]):
            problems.append("not_included %s: url must be a https address" % entry["name"]["de"])

    ids = {entry["id"] for entry in data.get("services", [])}
    for service_id in data.get("featured", []):
        if service_id not in ids:
            problems.append("featured: unknown service %s" % service_id)

    event_ids = set()
    for event in data.get("lifeevents", []):
        name = "lifeevent " + str(event.get("id"))
        if event.get("id") in event_ids:
            problems.append(name + ": id used twice")
        event_ids.add(event.get("id"))
        if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", str(event.get("id"))):
            problems.append(name + ": id must be lower case letters, digits and hyphens")
        if event.get("hue") not in HUES:
            problems.append(name + ": hue must be one of %s" % sorted(HUES))
        if not event.get("icon"):
            problems.append(name + ": needs an icon")
        for field in ("title", "lead"):
            need_both_languages(name + "." + field, event.get(field))
        if not event.get("services"):
            problems.append(name + ": needs services")
        for service_id in event.get("services", []):
            if service_id not in ids:
                problems.append("%s: unknown service %s" % (name, service_id))
        for tip in event.get("tips", []):
            need_both_languages(name + ".tip", {"de": tip.get("de"), "en": tip.get("en")})
            if not web_address(tip.get("source", "")):
                problems.append(name + ": every tip needs an https source")
        text = json.dumps(event, ensure_ascii=False)
        if "<" in text or ">" in text or TRIPLE in text:
            problems.append(name + ": the characters < and > and a triple quote are not allowed")

    if not data.get("services"):
        problems.append("no services")
    return problems


if __name__ == "__main__":
    problems = check(load())
    print("\n".join(problems) if problems else "ok")
    sys.exit(1 if problems else 0)
