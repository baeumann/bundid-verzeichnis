#!/usr/bin/env python3
"""Tests for the BundID directory.   python tests/test_bundid.py

Starts the real server (python nyx.py bundid.nyx) on a free port and talks to it over HTTP.
Set NYX_RUN to test another launcher, e.g. a compiled binary:  NYX_RUN="./dist/bundid-verzeichnis --no-tls" ...
(the port and the database arguments are appended)."""
import http.client, json, os, re, shlex, socket, subprocess, sys, tempfile, textwrap, time, unittest, urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "tools"))
import data_check

NYX_FILE = os.path.join(ROOT, "bundid.nyx")

# nyx.py is not kept in this repository: fetch it as nyx.lock says (unless a built program is tested)
if not os.environ.get("NYX_RUN") and not os.path.exists(os.path.join(ROOT, "nyx.py")):
    subprocess.run([sys.executable, os.path.join(ROOT, "get_nyx.py")], check=True)


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Server:
    def __init__(self):
        self.port = free_port()
        self.tmp = tempfile.mkdtemp(prefix="bundid-test-")
        launcher = os.environ.get("NYX_RUN")
        if launcher:
            cmd = shlex.split(launcher)
        else:
            cmd = [sys.executable, os.path.join(ROOT, "nyx.py"), NYX_FILE]
        cmd += ["--port", str(self.port), "--no-tls", "--db", os.path.join(self.tmp, "t.db")]
        self.proc = subprocess.Popen(cmd, cwd=self.tmp, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        self.stderr_text = ""
        deadline = time.time() + 40
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError("server exited: " + self.proc.stderr.read().decode("utf-8", "replace"))
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=0.5):
                    return
            except OSError:
                time.sleep(0.1)
        self.stop()
        raise RuntimeError("server did not start")

    def get(self, path, headers=None):
        conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=15)
        try:
            conn.request("GET", urllib.parse.quote(path, safe="/?&=%#@+,;~-_.!*'():"), headers=headers or {})
            r = conn.getresponse()
            body = r.read().decode("utf-8", "replace")
            return r.status, r.getheaders(), body
        finally:
            conn.close()

    def stop(self):
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(10)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        self.proc.stderr.close()


def header(headers, name):
    name = name.lower()
    return [v for k, v in headers if k.lower() == name]


def cookie_value(headers, name):
    for v in header(headers, "set-cookie"):
        if v.startswith(name + "="):
            return v.split(";", 1)[0].split("=", 1)[1]
    return None


def load_text_table():
    """The TEXT dict and the shared code are inside the .nyx; pull the dict out and evaluate only that."""
    with open(NYX_FILE, encoding="utf-8") as f:
        src = f.read()
    start = src.index("        TEXT = {")
    end = src.index("\n        }\n", start) + len("\n        }\n")
    ns = {}
    exec(textwrap.dedent(src[start:end]), ns)
    return src, ns["TEXT"]


PAGES = ["/", "/verzeichnis", "/start", "/land", "/land/HH", "/thema/family", "/thema/work", "/thema/education",
         "/thema/housing", "/thema/mobility", "/thema/documents", "/thema/business", "/entry/i-kfz", "/about", "/staedte", "/staedte/essen", "/staedte/bonn"]


class DataTests(unittest.TestCase):
    def test_dataset_is_valid(self):
        self.assertEqual(data_check.check(data_check.load()), [])

    def test_embedded_copy_is_current(self):
        r = subprocess.run([sys.executable, os.path.join(ROOT, "tools", "embed_data.py"), "--check"],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_every_entry_cites_a_source_and_a_date(self):
        for s in data_check.load()["services"]:
            self.assertTrue(s["source"]["url"].startswith("https://"), s["id"])
            self.assertRegex(s["checked"], r"^\d{4}-\d{2}-\d{2}$")

    def test_text_table_is_complete_in_both_languages(self):
        src, text = load_text_table()
        for key, value in text.items():
            self.assertEqual(sorted(value), ["de", "en"], key)
            self.assertTrue(value["de"].strip() and value["en"].strip(), key)
            self.assertEqual(sorted(re.findall(r"\{(\w+)\}", value["de"])),
                             sorted(re.findall(r"\{(\w+)\}", value["en"])), "placeholders differ: " + key)

    def test_every_used_text_key_exists(self):
        src, text = load_text_table()
        used = set(re.findall(r"""\.translate\(\s*['"]([a-z_0-9]+)['"]""", src))
        self.assertGreater(len(used), 30)
        used = {k for k in used if not k.endswith("_")}   # keys built at run time, such as usage_<name>
        self.assertEqual(sorted(used - set(text)), [])
        for prefix in {k for k in re.findall(r"""\.translate\(\s*['"]([a-z_0-9]+_)['"]\s*\+""", src)}:
            self.assertTrue([k for k in text if k.startswith(prefix)], prefix)


class ServerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srv = Server()
        cls.data = data_check.load()

    @classmethod
    def tearDownClass(cls):
        cls.srv.stop()

    def get(self, path, headers=None):
        return self.srv.get(path, headers)

    # --- pages ---------------------------------------------------------------------------------------------------
    def test_pages_render_in_both_languages(self):
        for path in PAGES:
            for language in ("de", "en"):
                sep = "&" if "?" in path else "?"
                status, headers, body = self.get(f"{path}{sep}language={language}")
                self.assertEqual(status, 200, path)
                self.assertIn(f'<html lang="{language}"', body, path)
                self.assertEqual(header(headers, "content-language"), [language], path)
                self.assertNotIn("Traceback", body)

    def test_languages_differ(self):
        _, _, de = self.get("/?language=de")
        _, _, en = self.get("/?language=en")
        self.assertIn("Behördengänge", de)
        self.assertNotIn("Behördengänge", en)
        self.assertIn("Inoffiziell", de)
        self.assertIn("Unofficial", en)

    def test_language_choice_order(self):
        # Accept-Language is used when nothing else is set
        _, _, body = self.get("/", {"Accept-Language": "en-GB,en;q=0.9"})
        self.assertIn('<html lang="en"', body)
        _, _, body = self.get("/", {"Accept-Language": "fr"})
        self.assertIn('<html lang="de"', body)
        # a cookie beats the header
        _, _, body = self.get("/", {"Accept-Language": "en", "Cookie": "language=de"})
        self.assertIn('<html lang="de"', body)
        # the query beats the cookie, and sets a cookie
        status, headers, body = self.get("/?language=en", {"Cookie": "language=de"})
        self.assertIn('<html lang="en"', body)
        self.assertEqual(cookie_value(headers, "language"), "en")

    def test_unknown_things_are_404(self):
        for path in ["/nope", "/entry/does-not-exist", "/thema/nope", "/land/XX", "/en", "/api/services/nope"]:
            status, _, body = self.get(path)
            self.assertEqual(status, 404, path)
        status, headers, body = self.get("/api/services/nope")
        self.assertIn("json", header(headers, "content-type")[0])
        self.assertIn("error", json.loads(body))

    def test_health_and_robots(self):
        self.assertEqual(self.get("/health")[0], 200)
        status, _, body = self.get("/robots.txt")
        self.assertEqual(status, 200)
        self.assertIn("User-agent", body)

    def test_every_entry_has_a_detail_page_with_its_source(self):
        for s in self.data["services"]:
            status, _, body = self.get("/entry/" + s["id"] + "?language=en")
            self.assertEqual(status, 200, s["id"])
            self.assertIn(urllib.parse.quote(s["url"], safe=":/?&=%#@+,;~-_.!*'()"), body.replace("&amp;", "&"), s["id"])
            self.assertIn("2026", body)

    def test_every_state_page(self):
        for code in self.data["regions"]:
            if code == "DE":
                continue
            self.assertEqual(self.get("/land/" + code)[0], 200, code)

    # --- search and filters --------------------------------------------------------------------------------------
    def ids(self, query):
        status, _, body = self.get("/api/services?" + query)
        self.assertEqual(status, 200, query)
        return [s["id"] for s in json.loads(body)["services"]]

    def test_api_lists_everything_by_default(self):
        self.assertEqual(sorted(self.ids("")), sorted(s["id"] for s in self.data["services"]))

    def test_api_filters(self):
        services = self.data["services"]
        self.assertEqual(sorted(self.ids("level=federal")), sorted(s["id"] for s in services if s["level"] == "federal"))
        self.assertEqual(sorted(self.ids("category=family")), sorted(s["id"] for s in services if s["category"] == "family"))
        self.assertEqual(sorted(self.ids("usage=mailbox")), sorted(s["id"] for s in services if s["usage"] == "mailbox"))
        hh = self.ids("region=HH&level=state")
        self.assertTrue(hh)
        for s in services:
            if s["id"] in hh:
                self.assertEqual(s["region"], "HH")
                self.assertEqual(s["level"], "state")

    def test_search_finds_both_languages(self):
        self.assertIn("elterngeld", self.ids("search=elterngeld"))
        self.assertIn("elterngeld", self.ids("search=parental"))
        self.assertIn("bafoeg-digital", self.ids("search=bafög"))
        self.assertEqual(self.ids("search=zzzzqqqqxxxx"), [])
        # several words must all match
        both = self.ids("search=wohngeld+hamburg")
        self.assertTrue(both)
        self.assertLessEqual(len(both), len(self.ids("search=wohngeld")))

    def test_search_page_shows_results_and_empty_state(self):
        _, _, body = self.get("/verzeichnis?search=wohngeld&language=de")
        self.assertIn("Wohngeld", body)
        status, _, body = self.get("/verzeichnis?search=zzzzqqqqxxxx&language=de")
        self.assertEqual(status, 200)
        self.assertIn("Keine Einträge gefunden", body)
        self.assertIn("0 von", body)

    def test_paging_is_safe(self):
        for page in ("1", "2", "0", "-3", "abc", "99999"):
            self.assertEqual(self.get("/verzeichnis?page=" + page)[0], 200, page)

    def test_api_meta_and_lifeevents(self):
        meta = json.loads(self.get("/api/meta")[2])
        self.assertEqual(meta["version"], self.data["version"])
        events = json.loads(self.get("/api/lifeevents")[2])
        listed = events["lifeevents"] if isinstance(events, dict) else events
        self.assertEqual(len(listed), len(self.data["lifeevents"]))
        status, headers, _ = self.get("/api/services")
        self.assertEqual(header(headers, "access-control-allow-origin"), ["*"])

    def test_life_events_reference_existing_services(self):
        known = {s["id"] for s in self.data["services"]}
        for event in self.data["lifeevents"]:
            self.assertTrue(set(event["services"]) <= known, event["id"])
            status, _, body = self.get("/thema/" + event["id"])
            self.assertEqual(status, 200)

    # --- region cookie -------------------------------------------------------------------------------------------
    def test_region_picker_and_cookie(self):
        status, headers, body = self.get("/thema/housing?land=HH&language=en")
        self.assertEqual(status, 200)
        self.assertEqual(cookie_value(headers, "land"), "HH")
        self.assertIn("Hamburg", body)
        # the cookie keeps the choice on another page
        _, _, body2 = self.get("/thema/housing?language=en", {"Cookie": "land=HH"})
        self.assertIn("Hamburg", body2)
        # '-' clears it
        _, headers, _ = self.get("/thema/housing?land=-", {"Cookie": "land=HH"})
        self.assertIn(cookie_value(headers, "land"), ("", None))
        # garbage is ignored
        status, headers, _ = self.get("/thema/housing?land=%3Cscript%3E")
        self.assertEqual(status, 200)
        self.assertNotIn("script", (cookie_value(headers, "land") or ""))

    # --- security ------------------------------------------------------------------------------------------------
    def test_user_input_is_escaped(self):
        evil = '"><script>alert(1)</script>'
        for path in ("/verzeichnis?search=", "/verzeichnis?category=", "/verzeichnis?region=", "/thema/family?land="):
            status, _, body = self.get(path + urllib.parse.quote(evil))
            self.assertIn(status, (200, 404), path)
            self.assertNotIn("<script>alert(1)", body, path)

    def test_security_headers(self):
        for path in ("/", "/entry/i-kfz", "/start", "/nope"):
            _, headers, _ = self.get(path)
            csp = header(headers, "content-security-policy")
            self.assertTrue(csp, path)
            self.assertIn("default-src 'none'", csp[0])
            self.assertIn("frame-ancestors 'none'", csp[0])
            self.assertEqual(header(headers, "referrer-policy"), ["no-referrer"], path)
            self.assertEqual(header(headers, "x-content-type-options"), ["nosniff"], path)

    def test_no_inline_script_or_style(self):
        for path in PAGES:
            _, _, body = self.get(path)
            self.assertNotRegex(body, r"<script(?![^>]*\bsrc=)", path)
            self.assertNotRegex(body, r"\sstyle=", path)
            self.assertNotRegex(body, r"\son(click|load|error)=", path)

    def test_external_links_are_safe(self):
        link = re.compile(r"<a\b[^>]*>", re.I)
        for path in PAGES + ["/thema/housing?land=HH"]:
            _, _, body = self.get(path)
            for tag in link.findall(body):
                m = re.search(r'href="(https?://[^"]+)"', tag)
                if m:
                    self.assertIn("noopener", tag, (path, tag))
                    self.assertIn("noreferrer", tag, (path, tag))
                    self.assertTrue(m.group(1).startswith("https://"), (path, tag))

    def test_pages_make_no_third_party_requests(self):
        for path in PAGES:
            _, _, body = self.get(path)
            # links are fine; nothing may be loaded automatically from another host
            self.assertNotRegex(body, r"<(img|script|iframe|link|source|video|audio)\b[^>]*(src|href)=\"https?://", path)

    # --- honesty -------------------------------------------------------------------------------------------------
    def test_pages_stay_honest_about_scope(self):
        _, _, about = self.get("/about?language=en")
        self.assertIn("1,600", about.replace("\u202f", ",").replace("1.600", "1,600"))
        self.assertIn("verwaltung.bund.de", about)
        _, _, home = self.get("/?language=en")
        self.assertIn("Unofficial", home)

    def test_secondary_entries_are_marked(self):
        secondary = [s for s in self.data["services"] if s["confidence"] == "secondary"]
        self.assertTrue(secondary)
        _, _, body = self.get("/entry/" + secondary[0]["id"] + "?language=en")
        self.assertRegex(body.lower(), r"secondary|not (yet )?confirmed|unconfirmed|not directly")

    # --- city ratings --------------------------------------------------------------------------------------------
    def expected_ratings(self):
        block = self.data["city_ratings"]
        rows = []
        for city in block["cities"]:
            states = [item["status"] for item in city["items"].values()]
            done = sum(1 for state in states if state != "unchecked")
            verified = states.count("verified")
            rows.append((city["id"], verified, done, round(100 * verified / done) if done >= block["min_checks"] else None))
        return rows

    def test_city_api_matches_the_rules(self):
        body = json.loads(self.get("/api/cities")[2])
        by_id = {c["id"]: c for c in body["cities"]}
        self.assertEqual(sorted(by_id), sorted(c["id"] for c in self.data["city_ratings"]["cities"]))
        for city_id, verified, done, score in self.expected_ratings():
            city = by_id[city_id]
            self.assertEqual((city["confirmed"], city["checks_completed"], city["score"]), (verified, done, score), city_id)
            self.assertEqual(city["band"] == "none", score is None)
        ranked = [c for c in body["cities"] if c["score"] is not None]
        self.assertEqual([c["rank"] for c in ranked], list(range(1, len(ranked) + 1)))
        self.assertEqual([c["score"] for c in ranked], sorted((c["score"] for c in ranked), reverse=True))
        self.assertTrue(all(c["rank"] is None for c in body["cities"] if c["score"] is None))

    def test_unrated_cities_get_no_number(self):
        _, _, body = self.get("/staedte?language=en")
        unrated = [row for row in self.expected_ratings() if row[3] is None]
        self.assertTrue(unrated)
        _, _, detail = self.get("/staedte/" + unrated[0][0] + "?language=en")
        self.assertIn("Too few checks", detail)
        self.assertNotIn("<meter", detail)

    def test_every_confirmed_item_links_its_evidence(self):
        for city in self.data["city_ratings"]["cities"]:
            _, _, body = self.get("/staedte/" + city["id"] + "?language=en")
            body = body.replace("&amp;", "&")
            for key, item in city["items"].items():
                if item["status"] in ("verified", "online"):
                    self.assertIn('href="%s"' % item["url"], body, (city["id"], key))
            self.assertIn("not a credit score", body)

    def test_the_header_is_the_same_on_every_page(self):
        def header_of(path):
            body = self.get(path + ("&" if "?" in path else "?") + "language=en")[2]
            part = re.search(r'<header class="top".*?</header>', body, re.S).group(0)
            part = re.sub(r'\s*class="(on)?"', "", part)                    # the active item is the one thing that may differ
            return re.sub(r'href="[^"]*language=[^"]*"', 'href="LANGUAGE"', part)   # the language links point at the current page
        base = header_of("/")
        for path in PAGES:
            self.assertEqual(header_of(path), base, path)

    def test_active_nav_item_does_not_change_the_layout(self):
        css = self.get(re.search(r'href="(/assets/app\.css[^"]*)"', self.get("/")[2]).group(1))[2]
        active = re.search(r"\.top nav a\.on \{([^}]*)\}", css).group(1)
        self.assertNotIn("font-weight", active)       # a bolder active item is wider and moves its neighbours
        self.assertNotIn("padding", active)
        self.assertIn("scrollbar-gutter: stable", css)

    def test_stylesheet_is_cached_for_a_year(self):
        _, _, body = self.get("/verzeichnis")
        link = re.search(r'<link rel="stylesheet" href="(/assets/app\.css\?v=[0-9a-f]{10})">', body)
        self.assertTrue(link, "the stylesheet link must name its version")
        status, headers, css = self.get(link.group(1))
        self.assertEqual(status, 200)
        self.assertIn("immutable", header(headers, "cache-control")[0])
        self.assertIn("content-visibility", css)

    def test_pages_are_prefetched_on_hover_without_javascript(self):
        _, headers, _ = self.get("/")
        self.assertEqual(header(headers, "speculation-rules"), ['"/assets/speculation.json"'])
        status, headers, body = self.get("/assets/speculation.json")
        self.assertEqual(status, 200)
        self.assertEqual(header(headers, "content-type"), ["application/speculationrules+json"])
        rules = json.loads(body)["prefetch"][0]
        self.assertEqual(rules["eagerness"], "moderate")
        # links that carry a query (language switch, state picker) change a cookie: they must never be prefetched
        self.assertIn("[href*='?']", json.dumps(rules))

    def test_pages_are_fast_enough(self):
        self.get("/")
        started = time.perf_counter()
        for _ in range(50):
            self.get("/verzeichnis?search=wohngeld")
        per_page = (time.perf_counter() - started) / 50
        self.assertLess(per_page, 0.25, "%.1f ms per page" % (per_page * 1000))


if __name__ == "__main__":
    unittest.main(verbosity=2)
