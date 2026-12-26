// The texts of the site: (key, German, English).  Every key needs both languages and the same {placeholders}.
pub const TEXTS: &[(&str, &str, &str)] = &[
    (
        "site_name",
        r##"BundID-Verzeichnis"##,
        r##"BundID directory"##,
    ),
    ("unofficial", r##"Inoffiziell"##, r##"Unofficial"##),
    ("skip", r##"Zum Inhalt springen"##, r##"Skip to content"##),
    ("menu_home", r##"Start"##, r##"Home"##),
    ("menu_directory", r##"Verzeichnis"##, r##"Directory"##),
    ("menu_start", r##"BundID holen"##, r##"Get BundID"##),
    ("menu_states", r##"Länder"##, r##"States"##),
    ("menu_cities", r##"Städte"##, r##"Cities"##),
    (
        "title_cities",
        r##"Städte im Vergleich"##,
        r##"Cities compared"##,
    ),
    (
        "cities_lead",
        r##"Wie viele alltägliche Behördengänge lassen sich in einer Stadt online mit der BundID erledigen? Der Wert zeigt, was wir belegen konnten."##,
        r##"How many everyday errands can be done online with BundID in a city? The score shows what we were able to confirm."##,
    ),
    (
        "cities_caution_title",
        r##"So ist der Wert zu lesen"##,
        r##"How to read the score"##,
    ),
    (
        "cities_caution",
        r##"Der Wert ist kein amtliches Urteil und keine Schufa-Note. Er zählt nur, bei wie vielen von zehn Standard-Leistungen wir eine Online-Beantragung mit BundID-Anmeldung belegen konnten. Er sagt nichts über Qualität oder Tempo einer Verwaltung. Nicht belegt heißt nicht, dass es das Angebot nicht gibt: Viele Portale ließen sich nicht abrufen, und Dienste wechseln schnell."##,
        r##"The score is not an official verdict and not a credit score. It only counts for how many of ten standard services we could confirm an online application with BundID login. It says nothing about the quality or speed of an administration. Not confirmed does not mean the service does not exist: many portals could not be read, and services change quickly."##,
    ),
    (
        "cities_ranked",
        r##"Bewertete Städte"##,
        r##"Rated cities"##,
    ),
    (
        "cities_unrated",
        r##"Noch nicht bewertet"##,
        r##"Not rated yet"##,
    ),
    (
        "cities_unrated_note",
        r##"Für diese Städte konnten zu wenige Prüfungen abgeschlossen werden. Eine Zahl wäre unfair, weil sie vor allem zeigen würde, welche Seiten erreichbar waren."##,
        r##"Too few checks could be completed for these cities. A number would be unfair, because it would mostly show which pages were reachable."##,
    ),
    (
        "cities_how_title",
        r##"So wird gezählt"##,
        r##"How it is counted"##,
    ),
    (
        "cities_how",
        r##"Für jede Stadt prüfen wir dieselben zehn Leistungen. Wert = bestätigte Leistungen geteilt durch die Prüfungen, die wir abschließen konnten (mindestens {minimum}), in Prozent. Bestätigt heißt: eine Seite der Stadt zeigt die Online-Beantragung und nennt die BundID als Anmeldung, oder das Portal der Stadt nutzt ausdrücklich nur BundID. Nicht prüfbare Leistungen zählen weder dafür noch dagegen."##,
        r##"We check the same ten services for every city. Score = confirmed services divided by the checks we could complete (at least {minimum}), as a percentage. Confirmed means: a page of the city shows the online application and names BundID as the login, or the city portal explicitly uses BundID only. Services we could not check count neither for nor against."##,
    ),
    (
        "cities_checklist",
        r##"Die zehn Leistungen"##,
        r##"The ten services"##,
    ),
    ("band_broad", r##"Breit belegt"##, r##"Broadly confirmed"##),
    (
        "band_partial",
        r##"Teilweise belegt"##,
        r##"Partly confirmed"##,
    ),
    ("band_little", r##"Wenig belegt"##, r##"Little confirmed"##),
    (
        "band_none",
        r##"Zu wenige Prüfungen"##,
        r##"Too few checks"##,
    ),
    ("score_label", r##"Wert"##, r##"Score"##),
    ("rank_label", r##"Platz {number}"##, r##"Rank {number}"##),
    (
        "checks_done",
        r##"{verified} von {done} Prüfungen bestätigt"##,
        r##"{verified} of {done} checks confirmed"##,
    ),
    (
        "checks_few",
        r##"Nur {done} von {total} Prüfungen möglich, nötig sind {minimum}."##,
        r##"Only {done} of {total} checks were possible, {minimum} are needed."##,
    ),
    (
        "city_status_verified",
        r##"BundID bestätigt"##,
        r##"BundID confirmed"##,
    ),
    (
        "city_status_online",
        r##"Online, BundID nicht ausgewiesen"##,
        r##"Online, BundID not shown"##,
    ),
    (
        "city_status_notfound",
        r##"Nicht gefunden"##,
        r##"Not found"##,
    ),
    (
        "city_status_unchecked",
        r##"Nicht prüfbar"##,
        r##"Could not be checked"##,
    ),
    ("city_service", r##"Leistung"##, r##"Service"##),
    ("city_result", r##"Ergebnis"##, r##"Result"##),
    ("city_evidence", r##"Beleg"##, r##"Evidence"##),
    ("city_login_page", r##"Anmeldung"##, r##"Login"##),
    (
        "city_portal",
        r##"Serviceportal der Stadt"##,
        r##"The city's service portal"##,
    ),
    (
        "city_checked",
        r##"Geprüft am {date}"##,
        r##"Checked on {date}"##,
    ),
    ("city_all", r##"Alle Städte"##, r##"All cities"##),
    ("city_full_page", r##"Seite ansehen"##, r##"Open page"##),
    ("menu_about", r##"Methode"##, r##"Method"##),
    ("menu_api", r##"Daten (JSON)"##, r##"Data (JSON)"##),
    (
        "meta_description",
        r##"Behördengänge digital erledigen: Inoffizielles, belegtes Verzeichnis deutscher Online-Dienste mit BundID-Anmeldung, nach Lebenslage und Bundesland."##,
        r##"Handle government errands online: unofficial, source-linked directory of German online services with BundID login, by life situation and state."##,
    ),
    (
        "hero_title",
        r##"Behördengänge digital erledigen"##,
        r##"Handle government errands online"##,
    ),
    (
        "hero_lead",
        r##"Finden Sie Online-Dienste von Bund, Ländern und Städten, bei denen Sie sich mit der BundID anmelden können. Sortiert nach dem, was Sie erledigen wollen."##,
        r##"Find online services of the federal government, states and cities where you can log in with BundID. Sorted by what you want to get done."##,
    ),
    (
        "hero_search",
        r##"Wonach suchen Sie?"##,
        r##"What are you looking for?"##,
    ),
    (
        "hero_search_hint",
        r##"z. B. Kindergeld, BAföG, Wohngeld, Köln"##,
        r##"e.g. child benefit, BAföG, housing, Cologne"##,
    ),
    ("hero_button", r##"Suchen"##, r##"Search"##),
    ("popular", r##"Häufig gesucht:"##, r##"Often searched:"##),
    (
        "what_title",
        r##"Was möchten Sie erledigen?"##,
        r##"What do you want to get done?"##,
    ),
    (
        "tile_count",
        r##"{number} Dienste"##,
        r##"{number} services"##,
    ),
    (
        "tile_region_title",
        r##"Meine Stadt, mein Land"##,
        r##"My city, my state"##,
    ),
    (
        "tile_region_text",
        r##"Landesportale und Städte, bei denen die BundID funktioniert."##,
        r##"State portals and cities where BundID works."##,
    ),
    (
        "tile_region_count",
        r##"{number} Bundesländer"##,
        r##"{number} states"##,
    ),
    (
        "start_title",
        r##"Neu bei der BundID?"##,
        r##"New to BundID?"##,
    ),
    (
        "start_lead",
        r##"Die BundID ist Ihr digitaler Ausweis für Behörden-Websites. Mit einem Personalausweis mit Online-Funktion und einem NFC-Smartphone ist sie in wenigen Minuten angelegt."##,
        r##"BundID is your digital ID for government websites. With an ID card with online function and an NFC smartphone it takes a few minutes to set up."##,
    ),
    (
        "start_button",
        r##"So richten Sie die BundID ein"##,
        r##"How to set up BundID"##,
    ),
    (
        "featured_title",
        r##"Häufig genutzte Dienste"##,
        r##"Frequently used services"##,
    ),
    (
        "states_title",
        r##"Ihr Bundesland, Ihre Stadt"##,
        r##"Your state, your city"##,
    ),
    (
        "states_lead",
        r##"Landesportale und Städte, die die BundID akzeptieren."##,
        r##"State portals and cities that accept BundID."##,
    ),
    (
        "state_count",
        r##"{number} Einträge"##,
        r##"{number} entries"##,
    ),
    ("state_count_one", r##"1 Eintrag"##, r##"1 entry"##),
    (
        "state_count_none",
        r##"noch keine Einträge"##,
        r##"no entries yet"##,
    ),
    (
        "notice_title",
        r##"Nicht vollständig"##,
        r##"Not complete"##,
    ),
    (
        "notice",
        r##"Das Verzeichnis enthält {total} belegte Einträge. Das Bundesinnenministerium nannte 2024 über 1.600 angebundene Dienste und Portale und führt keine vollständige Liste. Lücken sind also zu erwarten."##,
        r##"The directory holds {total} sourced entries. In 2024 the Federal Ministry of the Interior named more than 1,600 connected services and portals and keeps no complete list. Expect gaps."##,
    ),
    (
        "notice_more",
        r##"Methode und Grenzen"##,
        r##"Method and limits"##,
    ),
    (
        "all_entries",
        r##"Alle Einträge ansehen"##,
        r##"See all entries"##,
    ),
    (
        "title_directory",
        r##"Verzeichnis aller Einträge"##,
        r##"Directory of all entries"##,
    ),
    (
        "dir_lead",
        r##"Suchen und filtern Sie alle Online-Dienste und Portale, bei denen die BundID-Anmeldung belegt ist."##,
        r##"Search and filter all online services and portals with a sourced BundID login."##,
    ),
    ("search", r##"Suche"##, r##"Search"##),
    ("category", r##"Bereich"##, r##"Area"##),
    ("level", r##"Ebene"##, r##"Level"##),
    ("region", r##"Land"##, r##"State"##),
    ("usage", r##"Art der Nutzung"##, r##"Kind of use"##),
    ("any", r##"Alle"##, r##"All"##),
    ("apply", r##"Filtern"##, r##"Filter"##),
    ("reset", r##"Zurücksetzen"##, r##"Reset"##),
    (
        "results",
        r##"{shown} von {total} Einträgen"##,
        r##"{shown} of {total} entries"##,
    ),
    (
        "results_page",
        r##"Seite {page} von {pages}"##,
        r##"Page {page} of {pages}"##,
    ),
    (
        "none",
        r##"Keine Einträge gefunden. Versuchen Sie weniger Filter oder einen anderen Suchbegriff."##,
        r##"No entries found. Try fewer filters or a different search term."##,
    ),
    ("previous", r##"Zurück"##, r##"Previous"##),
    ("next", r##"Weiter"##, r##"Next"##),
    (
        "usage_login",
        r##"Anmeldung mit BundID"##,
        r##"Login with BundID"##,
    ),
    (
        "usage_mailbox",
        r##"BundID-Postfach"##,
        r##"BundID mailbox"##,
    ),
    (
        "usage_login_long",
        r##"Sie können sich bei diesem Dienst mit der BundID anmelden."##,
        r##"You can log in to this service with BundID."##,
    ),
    (
        "usage_mailbox_long",
        r##"Die BundID dient hier der Zustellung in das Postfach, nicht der Anmeldung zum Antrag."##,
        r##"Here BundID is used for delivery to the mailbox, not for logging in to the application."##,
    ),
    ("official", r##"Amtliche Quelle"##, r##"Official source"##),
    ("secondary", r##"Sekundärquelle"##, r##"Secondary source"##),
    (
        "secondary_long",
        r##"Die Angabe stützt sich auf eine Zeitung oder ein Verzeichnis, nicht auf eine Behördenseite. Bitte vor der Nutzung prüfen."##,
        r##"The claim rests on a newspaper or directory, not on an official page. Please check before relying on it."##,
    ),
    (
        "official_long",
        r##"Die Angabe stützt sich auf eine Seite der Verwaltung oder des Bundes."##,
        r##"The claim rests on a page of the administration or the federal government."##,
    ),
    ("open_service", r##"Dienst öffnen"##, r##"Open service"##),
    ("details", r##"Details"##, r##"Details"##),
    ("source", r##"Quelle"##, r##"Source"##),
    ("checked", r##"Geprüft am"##, r##"Checked on"##),
    ("operator", r##"Betreiber"##, r##"Operator"##),
    ("note", r##"Hinweis"##, r##"Note"##),
    ("topics", r##"Themen"##, r##"Topics"##),
    (
        "back",
        r##"Zurück zum Verzeichnis"##,
        r##"Back to the directory"##,
    ),
    (
        "back_home",
        r##"Zur Startseite"##,
        r##"Back to the start page"##,
    ),
    (
        "external_hint",
        r##"Externe Links öffnen Seiten Dritter. Dieses Verzeichnis ist nicht für deren Inhalt verantwortlich."##,
        r##"External links open third-party sites. This directory is not responsible for their content."##,
    ),
    ("security_title", r##"Zur Sicherheit"##, r##"Staying safe"##),
    (
        "security",
        r##"Prüfen Sie vor der Eingabe von Zugangsdaten die Adresse in der Adresszeile. Die BundID-Anmeldung läuft auf id.bund.de. Dieses Verzeichnis fragt nie nach Zugangsdaten."##,
        r##"Check the address in the address bar before entering credentials. BundID login happens on id.bund.de. This directory never asks for credentials."##,
    ),
    (
        "steps_title",
        r##"So gehen Sie vor"##,
        r##"How to proceed"##,
    ),
    (
        "step1_title",
        r##"BundID bereithalten"##,
        r##"Have your BundID ready"##,
    ),
    (
        "step1_text",
        r##"Sie brauchen ein BundID-Konto. Noch keins? Die Anleitung zeigt, wie es geht."##,
        r##"You need a BundID account. Do not have one yet? The guide shows how."##,
    ),
    ("step2_title", r##"Dienst öffnen"##, r##"Open the service"##),
    (
        "step2_text",
        r##"Wählen Sie unten den passenden Dienst und klicken Sie auf „Dienst öffnen“."##,
        r##"Choose the matching service below and click “Open service”."##,
    ),
    (
        "step3_title",
        r##"Mit BundID anmelden"##,
        r##"Log in with BundID"##,
    ),
    (
        "step3_text",
        r##"Sie werden zur BundID weitergeleitet und danach zum Dienst zurück. Dort stellen Sie Ihren Antrag."##,
        r##"You are sent to BundID and then back to the service. There you submit your application."##,
    ),
    (
        "services_title",
        r##"Online erledigen"##,
        r##"Do it online"##,
    ),
    (
        "local_title",
        r##"In Ihrem Bundesland: {region}"##,
        r##"In your state: {region}"##,
    ),
    (
        "local_pick",
        r##"Wählen Sie Ihr Bundesland, dann zeigen wir die passenden Landesportale und Städte."##,
        r##"Choose your state and we show the matching state portals and cities."##,
    ),
    (
        "local_none",
        r##"Für dieses Bundesland liegt noch kein belegter Eintrag vor."##,
        r##"There is no sourced entry for this state yet."##,
    ),
    ("region_label", r##"Ihr Bundesland"##, r##"Your state"##),
    ("region_show", r##"Anzeigen"##, r##"Show"##),
    ("region_clear", r##"Keins gewählt"##, r##"None selected"##),
    ("tips_title", r##"Gut zu wissen"##, r##"Good to know"##),
    ("more_topics", r##"Weitere Themen"##, r##"More topics"##),
    (
        "in_directory",
        r##"Im Verzeichnis ansehen"##,
        r##"See in the directory"##,
    ),
    (
        "not_included_here",
        r##"Nicht aufgenommen"##,
        r##"Not included"##,
    ),
    ("title_states", r##"Bundesländer"##, r##"States"##),
    (
        "states_page_lead",
        r##"Wählen Sie Ihr Land, um dessen Portal und die Städte mit BundID-Anmeldung zu sehen."##,
        r##"Choose your state to see its portal and the cities with BundID login."##,
    ),
    (
        "land_federal",
        r##"Bundesweite Dienste gelten in jedem Land: {number} Einträge, zum Beispiel Familienkasse, BAföG oder Elterngeld."##,
        r##"Nationwide services apply in every state: {number} entries, for example Family Benefits Office, BAföG or parental allowance."##,
    ),
    (
        "land_federal_link",
        r##"Alle bundesweiten Dienste"##,
        r##"All nationwide services"##,
    ),
    (
        "land_entries",
        r##"Portale und Städte"##,
        r##"Portals and cities"##,
    ),
    ("title_start", r##"BundID einrichten"##, r##"Get a BundID"##),
    (
        "start_page_lead",
        r##"In fünf Schritten zum Konto. Am sichersten und am vielseitigsten ist die Registrierung mit dem Online-Ausweis."##,
        r##"Five steps to your account. Registering with the online ID card is the most secure and the most versatile."##,
    ),
    (
        "levels_title",
        r##"Ohne Online-Ausweis?"##,
        r##"No online ID card?"##,
    ),
    (
        "levels_lead",
        r##"Eine BundID lässt sich auch anders anlegen. Das Vertrauensniveau entscheidet, welche Dienste Sie nutzen können:"##,
        r##"You can also create a BundID in other ways. The trust level decides which services you can use:"##,
    ),
    ("level_high", r##"hoch"##, r##"high"##),
    ("level_substantial", r##"substanziell"##, r##"substantial"##),
    ("level_basic", r##"Basis"##, r##"basic"##),
    (
        "method_eid",
        r##"Online-Ausweis (und einzelne EU-Identitäten)"##,
        r##"Online ID card (and some EU identities)"##,
    ),
    (
        "method_elster",
        r##"ELSTER-Zertifikat und einzelne EU-Identitäten"##,
        r##"ELSTER certificate and some EU identities"##,
    ),
    (
        "method_password",
        r##"Benutzername und Passwort"##,
        r##"User name and password"##,
    ),
    (
        "levels_note",
        r##"Welches Niveau ein Dienst verlangt, entscheidet der Dienst. Die Hamburger Wohngeld-App verlangt zum Beispiel ein Konto mit Online-Ausweis."##,
        r##"Which level a service requires is up to the service. The Hamburg housing benefit app, for example, requires an account with the online ID card."##,
    ),
    (
        "levels_source",
        r##"Quelle zu den Niveaus"##,
        r##"Source for the levels"##,
    ),
    ("attack_title", r##"Sicher bleiben"##, r##"Stay safe"##),
    (
        "attack_text",
        r##"Medien berichteten über massenhafte Angriffe auf BundID-Konten. Wer sich mit dem Online-Ausweis anmeldet, ist besser geschützt als mit Benutzername und Passwort allein."##,
        r##"Media reported mass attacks on BundID accounts. Logging in with the online ID card protects better than a user name and password alone."##,
    ),
    (
        "attack_source",
        r##"Bericht auf web.de"##,
        r##"Report on web.de"##,
    ),
    (
        "go_directory",
        r##"Weiter zu den Diensten"##,
        r##"On to the services"##,
    ),
    (
        "open_bundid",
        r##"id.bund.de öffnen"##,
        r##"Open id.bund.de"##,
    ),
    (
        "footer_unofficial",
        r##"Inoffizielles Verzeichnis. Es wird nicht vom Bund, von einem Land oder einer Behörde betrieben und ist keine Rechtsberatung. Angaben ohne Gewähr."##,
        r##"Unofficial directory. It is not run by the federal government, a state or any authority and is not legal advice. No guarantee for the details."##,
    ),
    (
        "footer_cookies",
        r##"Keine Werbung, keine Tracker. Gespeichert werden nur zwei Cookies mit Ihrer Wahl von Sprache und Bundesland."##,
        r##"No ads, no trackers. Only two cookies are stored, with your choice of language and state."##,
    ),
    (
        "data_version",
        r##"Datenstand: {version}"##,
        r##"Data as of: {version}"##,
    ),
    (
        "not_found_title",
        r##"Seite nicht gefunden"##,
        r##"Page not found"##,
    ),
    (
        "not_found_text",
        r##"Diese Adresse gibt es nicht."##,
        r##"There is nothing at this address."##,
    ),
    (
        "entry_not_found",
        r##"Diesen Eintrag gibt es nicht."##,
        r##"This entry does not exist."##,
    ),
    (
        "about_title",
        r##"Methode und Grenzen"##,
        r##"Method and limits"##,
    ),
];

use crate::data::Lang;

/// A fixed text in both languages.
pub struct Pair(pub &'static str, pub &'static str);

impl Pair {
    pub fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::De => self.0,
            Lang::En => self.1,
        }
    }
}

pub struct StartStep {
    pub title: Pair,
    pub text: Pair,
    pub link: Option<(&'static str, &'static str)>,
}

/// The five steps on the "Get a BundID" page.
pub fn start_steps() -> &'static [StartStep] {
    const STEPS: &[StartStep] = &[
        StartStep {
            title: Pair("Ausweis prüfen", "Check your ID"),
            text: Pair(
                "Sie brauchen einen Personalausweis, eine eID-Karte oder einen elektronischen Aufenthaltstitel mit aktivierter Online-Ausweisfunktion und Ihre PIN.",
                "You need an ID card, an eID card or an electronic residence permit with the online ID function activated, and your PIN.",
            ),
            link: None,
        },
        StartStep {
            title: Pair("AusweisApp installieren", "Install the AusweisApp"),
            text: Pair(
                "Installieren Sie die kostenlose AusweisApp auf einem NFC-fähigen Smartphone. Sie liest den Ausweis sicher aus.",
                "Install the free AusweisApp on an NFC-capable smartphone. It reads your ID card securely.",
            ),
            link: Some(("https://www.ausweisapp.bund.de", "ausweisapp.bund.de")),
        },
        StartStep {
            title: Pair("Konto erstellen", "Create the account"),
            text: Pair(
                "Öffnen Sie id.bund.de, wählen Sie „Konto erstellen“ und die Registrierung mit dem Online-Ausweis.",
                "Open id.bund.de, choose “Create account” and registration with the online ID card.",
            ),
            link: Some(("https://id.bund.de", "id.bund.de")),
        },
        StartStep {
            title: Pair("Postfach kennen", "Know your mailbox"),
            text: Pair(
                "Ihre BundID hat ein Postfach. Behörden können Bescheide und Nachrichten dort zustellen.",
                "Your BundID has a mailbox. Authorities can deliver notices and messages there.",
            ),
            link: None,
        },
        StartStep {
            title: Pair("Dienst nutzen", "Use a service"),
            text: Pair(
                "Öffnen Sie einen Dienst aus dem Verzeichnis und wählen Sie die Anmeldung mit der BundID. Nach der Anmeldung geht es zum Antrag zurück.",
                "Open a service from the directory and choose login with BundID. After logging in you are taken back to the application.",
            ),
            link: None,
        },
    ];
    STEPS
}
