# KI-Anbieter und Vorschläge

Über Einstellungen → Analyse-Einstellungen… kannst du dir zu einem markierten Titel einen Vorschlag geben lassen. Du wählst, welche der drei Funktionen du aktivierst, welches Modell antwortet und ob es Titel und Interpret erhalten darf.

## Anbieter auswählen und verbinden

Öffne Anbieter. Wähle den Zugang, den du verwenden möchtest.

- Lokaler Modellserver. Starte den Server auf deinem Rechner und klicke auf Lokale KI erkennen. Wähle einen Treffer, prüfe Basis-URL und Modell und klicke auf Speichern. Läuft dein Server auf einem anderen Port, trage die Adresse unter Neuer Anbieter von Hand ein.
- API-Schlüssel. Klicke auf Neuer Anbieter, wähle die Vorlage und trage Modell und Schlüssel ein. Für einen externen Dienst schaltest du Nur lokale KI aus und bestätigst die externe Adresse, falls das Formular danach fragt. Speichern und testen sendet eine kleine Anfrage. Dabei können Kosten beim Anbieter entstehen.
- ChatGPT-Abo. Wähle unter Neuer Anbieter die OpenAI-Vorlage und ChatGPT-Abo. Speichere den Anbieter und starte Continue with ChatGPT. Schließe die Freigabe im Systembrowser ab. Modelle abrufen zeigt die für diesen Zugang verfügbaren Modelle. Welche nutzbar sind, hängt von deinem Konto ab.

## Funktionen verstehen

- Assistent gibt dir einen kurzen Textvorschlag und kann Titel und Interpret über ein Lesewerkzeug abfragen. Wähle dafür ein Modell mit Chat und Tools.
- Erklärungen liefert einen Textvorschlag anhand derselben Metadaten. Dafür genügt ein Modell mit Chat. Welche Vorschläge du im Set ausprobierst, entscheidest du selbst.
- Embeddings wandelt Titel und Interpret in einen Zahlenvektor um. Mit einem für Embeddings eingerichteten Modell kannst du testen, wie viele Dimensionen es liefert. Die App zeigt dir diese Anzahl an.

## Vorschläge für den markierten Titel

1. Markiere einen Track in der Bibliothek.
2. Öffne Einstellungen → Analyse-Einstellungen… und wähle unter den Funktionen Assistent, Embeddings oder Erklärungen.
3. Wähle den Anbieter und das Modell. Bei einem Cloud-Anbieter zeigt die App die Datenklasse an und fragt nach deiner Freigabe für diese Zuordnung.
4. Klicke auf Zuordnen und anschließend auf Für gewählten Titel ausführen. Du erhältst einen Vorschlag zum ausgewählten Track oder die Dimension des erzeugten Vektors. Streaming-fähige Modelle können Text schon während der Antwort anzeigen.

Mit Abbrechen beendest du eine laufende Anfrage. Der lokale Library-Assistent, die Audioanalyse und die Wiedergabe funktionieren auch ohne Anbieter.

## Zugangsdaten verwalten und Fehler beheben

- Nur lokale KI beschränkt Anfragen auf den eigenen Computer. Ein Server im WLAN zählt als extern. Die automatische Suche prüft ausschließlich drei lokale Standardports.
- Freigabe widerrufen beendet die Cloud-Freigabe für die Zuordnung. Mit Zuordnung lösen deaktivierst du die Funktion.
- Der Sitzungszähler zeigt Anfragen und die vom Anbieter gemeldeten Tokens. Das optionale Tokenlimit dient als Hinweis. Die verbindlichen Tarifgrenzen und Kosten siehst du beim Anbieter.
- Ein eingegebener Schlüssel lässt sich ersetzen oder löschen. Beim Duplizieren eines Anbieters gibst du dessen Zugang separat ein. Entfernst du den Anbieter, löscht die App auch seine Zugangsdaten und Zuordnungen.
- Windows verwendet die Anmeldeinformationsverwaltung, macOS den Schlüsselbund und Linux den Secret Service für den Tresorschlüssel. Ist der Dienst gesperrt oder fehlt er, zeigt die KI-Seite den Sitzungsbetrieb an. Für dauerhafte Speicherung entsperrst du den Dienst, startest Dr. DJ Pro erneut und speicherst den Schlüssel.
- Konto trennen beendet die lokale ChatGPT-Sitzung und versucht den Widerruf bei OpenAI. Meldet die App einen ausstehenden Widerruf, kannst du die Freigabe in deinem Konto entfernen. Alle KI-Zugangsdaten entfernen löscht die lokalen Schlüssel und Kontodaten für sämtliche Anbieter.
- Lokaler Anbieter nicht erreichbar. Prüfe Server, Port und geladenes Modell. Markiere anschließend den gespeicherten Anbieter und klicke auf Verbindung testen.
- Authentifizierung fehlgeschlagen. Ersetze den Schlüssel oder melde das Konto erneut an.
- Modell nicht gefunden. Rufe die Modelle des Anbieters ab und speichere die passende Kennung.
- Keine Cloud-Freigabe. Prüfe den globalen Schalter und die Freigabe der einzelnen Funktion.
- Anbieter meldet ein Limit. Prüfe deine Nutzung beim ausgewählten Anbieter. Ein anderer Anbieter wird nur durch deine eigene Auswahl verwendet.
