# Dr. DJ Pro – Einstellungen und Live-Oberfläche

## Ziel

Classic und Modern teilen sich die sechs Menüs **Datei**, **Bibliothek**, **Set**, **Ansicht**, **Einstellungen** und **Hilfe**. Rechts in der Kopfzeile zeigt der Schalter **Quantize** den aktiven Zustand an. Die Menüeinträge zeigen ihre Tastenkürzel. In der Trackliste lädt `Umschalt+←` den ausgewählten Track auf Deck A und `Umschalt+→` auf Deck B. Ein spielendes Zieldeck ist für das Laden gesperrt.

Über **Einstellungen** lässt sich der gewünschte Bereich direkt öffnen. Beim Öffnen und Schließen läuft die Wiedergabe weiter.

| Ziel | Inhalte und Einstieg |
| --- | --- |
| Decks | Deckansicht, Quantisierungsraster, Einrasten neuer Cues und Auto-Loops sowie Cue-Auslösung am Raster pro Deck. Sync bleibt als Live-Aktion am Deck. |
| Audio | Gerät, Ausgangspaar, Profil und vorhandene Aktionen zum Speichern oder Anwenden |
| Mixer | Vorhörkonfiguration. Der Direktzugriff auf das Vorhören bleibt in der Live-Ansicht. |
| Library & Ansicht | Layout, Spalten einschließlich Cover und Remote-Display |
| Controller | MIDI-Verbindung, USB-Finder, HID und bei aktiviertem Build DVS |
| Datei | Musikdateien und Ordner importieren, iTunes-Mediathek öffnen |
| Bibliothek | Crates, Analyse, Vorbereitungsliste und Laden eines Tracks |
| Set | Setplanung, Reihenfolge, Timeline und portable Sets |
| Ansicht | Layout, Deckplätze, externes Display und Webbrowser unter Windows |
| Hilfe | Handbuch, Tastenkürzel, Fehlerberichte und Informationen zur App |
| Live | Transport, FX, Sampler, EQ, Vorhören und globales Quantize bleiben erreichbar. Eine verlorene MIDI-Verbindung erhält eine kontextbezogene Wiederverbindung. |

## Ablauf und Abnahme

| Schritt | Stand | Nachweis oder Abnahmekriterium |
| --- | --- | --- |
| 1. Funktionen zuordnen | Erledigt | Die Tabelle oben zeigt den neuen Einstieg für jede verschobene Funktion. |
| 2. Navigation und Bedienelemente verbinden | Erledigt | [Einstellungsseite](../ui/settings.slint), [Hauptfenster](../ui/app.slint) und [Library](../ui/library.slint) verwenden die vorhandenen Aktionen. |
| 3. Bedienwege absichern | Automatisiert geprüft | Die [Layouttests](../tests/ui_layout.rs) decken beide Ansichten ab. Bei 850 Pixeln Fensterbreite wechseln sie durch alle fünf Reiter, ändern das Loop-Rasterverhalten, schließen per Escape und prüfen Deckzustand und Trackauswahl. Hot-Cue-Tasten und Dateiablage sind im Setup gesperrt. |
| 4. Unabhängiges Review | Erledigt | GPT-6.1 Sol mit mittlerem Denkaufwand hat die Änderung geprüft. Auf seinen Hinweis erhielt der aktive Reiter eine Beschreibung für Screenreader. Das Nachreview hat die Beschreibung, die Deck-Bedienelemente und den Regressionstest geprüft und freigegeben. |
| 5. Übernahme nach main | Über Pull Request | Den aktuellen Prüf- und Merge-Stand zeigt der [Pull Request für die Einstellungen](https://github.com/yovannyr/DRDJPro-Rust/pulls?q=is%3Apr+head%3Acodex%2Forganized-settings). |
| 6. Abnahme auf dem DJ-Rechner | Offen | In Classic und Modern die Lesbarkeit auf dem eigenen Bildschirm und die Bedienung per Tastatur prüfen. Während eines laufenden Tracks das Setup öffnen und schließen, über Kopfhörer vorhören und eine getrennte Controller-Verbindung wiederherstellen. |

Bei der lokalen Prüfung unter Windows bestanden 44 ausgewählte Tests mit aktiviertem `ml-import`. Davon entfielen 18 auf Bibliotheksmodule einschließlich USB-Finder, 12 auf Controller und Dateiablage, acht auf moderne Wellenformen und sechs auf die Oberflächennavigation. Formatierung und Clippy mit Warnungen als Fehler bestanden ebenfalls.

Als Vorbild dient die [Gruppierung im Setup von Serato DJ Pro](https://support.serato.com/hc/en-us/articles/234992348-Setup-screen).
