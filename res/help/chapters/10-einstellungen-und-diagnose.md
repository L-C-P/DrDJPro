# Einstellungen, Hilfe und Fehlerdiagnose

## Decks und Bibliothek anpassen

Öffne Einstellungen → Alle Einstellungen…. Über die Reiter Decks, Audio, Mixer, Library & Ansicht, Controller und KI erreichst du die einzelnen Bereiche. Mit Esc oder Zurück zu den Decks gelangst du zur Arbeitsfläche.

- Decks. Bei verbundenem MC4000 kannst du unter Ansicht zwischen Training und Virtuelle Decks wechseln. Für das Quantisierungsraster lädst du zuerst einen Titel und aktivierst QUANTIZE rechts in der Kopfzeile. Wähle die Rasterweite für A oder B. Bei aktivem Beatgrid lässt Cues einrasten neu gesetzte Cues auf dem Raster landen. Cue am Raster starten steuert den Zeitpunkt des Cue-Sprungs. Loops einrasten richtet Auto-Loops am Raster aus.
- Library & Ansicht. Wähle Classic oder Modern als Layout. Über die Kontrollkästchen blendest du die gewünschten Tabellenspalten ein. Show key and energy on covers zeigt Tonart und Energie direkt auf den Covern an, wenn die Daten vorliegen. REMOTE öffnet das separate Anzeigefenster.

## Handbuch, Tastenkürzel und Versionsnummer

Mit F1 oder Hilfe → Handbuch öffnen liest du das mitgelieferte Handbuch offline. Hilfe → Tastenkürzel anzeigen öffnet die Liste der Menübefehle nach Menü gruppiert. Unter Windows und Linux erreichst du die Liste mit Strg+F1, auf dem Mac mit Befehl+F1. Die Kürzel stehen auch direkt neben den Menüeinträgen.

Unter Windows importierst du mit Strg+O Musikdateien. Um einen Titel aus der Bibliothek zu laden, markiere ihn und drücke Umschalt+← für Deck A oder Umschalt+→ für Deck B. Das Zieldeck muss pausiert sein. Hilfe → Über DrDJ Pro zeigt dir die installierte Version, etwa für eine Fehlermeldung.

## Webbrowser unter Windows

Über Ansicht → Webbrowser öffnen kannst du während der Vorbereitung auf Webseiten recherchieren. Dazu benötigt Windows WebView2 ab Version 102. Gib eine HTTPS-Adresse ein und bestätige mit GO oder der Eingabetaste. BACK und NEXT führen durch den Verlauf, RELOAD aktualisiert die Seite, HOME öffnet wieder die Beatport-Startseite und CLOSE schließt das Fenster.

Webseitenton wird außerhalb des DJ-Mixers wiedergegeben. Ein Login auf einer Musikseite lädt keine Tracks in die Decks. Verwende für Deck A und B lokale Audiodateien.

## Wenn ein Deck läuft, aber nichts zu hören ist

1. Prüfe, ob die Zeitanzeige läuft. Hebe den Kanalfader des Decks an und stelle den Crossfader für die Prüfung in die Mitte. Prüfe am Gerät die Lautstärke.
2. Öffne Einstellungen → Audioausgang…. CURRENT zeigt das aktive Interface. Fehlt das gewünschte Gerät, schließe es an und drücke REFRESH.
3. Pausiere beide Decks, wähle das Gerät und klicke APPLY NOW. Prüfe, ob der Master-Ausgang zu den angeschlossenen Lautsprechern passt. SAVE FOR NEXT START speichert die Wahl für den nächsten Start.

## Fehlende Dateien und Speicherfehler

Steht bei einem Titel MISSING, schließe zuerst das Laufwerk mit der Musik an. Hast du die Datei verschoben, wirf sie gegebenenfalls mit EJECT aus einem Deck aus. Markiere den fehlenden Eintrag, wähle Bibliothek → Fehlende Datei suchen… und öffne dieselbe Musikdatei am neuen Ort. Dadurch bleiben Crates, Hot Cues und gespeicherte Loops dem Titel zugeordnet.

Meldet die Bibliothek einen Speicherfehler, prüfe den freien Speicherplatz und die Schreibrechte im Bibliotheksordner. Klicke auf Retry save, sobald der Ordner wieder beschreibbar ist, und lies die Statusmeldung. Bei session only können die Änderungen beim Beenden verloren gehen. Meldet der Start SQLite library recovered from backup, hat die App eine verfügbare Sicherung geladen. Prüfe die zuletzt bearbeiteten Crates und Cues.

## Vor einem Update die Bibliothek sichern

1. Beende die App regulär und kopiere den gesamten Bibliotheksordner an einen anderen Speicherort, einschließlich der Datenbank library.sqlite3 und ihrer Begleitdateien. Sichere die Musikordner separat. Die Bibliothek verweist auf die Originaldateien.
2. Unter Windows findest du den Standardordner im Explorer über %LOCALAPPDATA%\DrDJPro. Auf dem Mac lautet er ~/Library/Application Support/DrDJPro, unter Linux normalerweise ~/.local/share/DrDJPro. Hast du einen eigenen Speicherort konfiguriert, sichere diesen.
3. Wähle in den Veröffentlichungen des Projekts das Paket für dein System. Öffne unter Windows die MSI-Datei, ersetze auf dem Mac die App in Programme oder installiere unter Ubuntu das neue DEB-Paket. Starte die App und lade einen bekannten Titel. An seinen Cues und seinem Crate-Eintrag kannst du prüfen, ob deine Vorbereitung erhalten blieb.

## Absturzberichte prüfen und teilen

Öffne Hilfe → Fehlerberichte… und wähle den Bericht mit der passenden Uhrzeit. Die Detailansicht zeigt unter anderem die App-Version und den bereinigten Aufrufstapel. Mit REFRESH aktualisierst du die Liste. CLOSE lässt eine ausstehende Entscheidung offen.

- KEEP LOCAL behält den Bericht auf deinem Rechner und stoppt weitere Sendeversuche. DELETE LOCAL löscht den ausgewählten Bericht und das zugehörige Speicherabbild auf diesem Rechner.
- Für die Freigabe trägst du die Adresse eines kompatiblen Empfängers unter HTTPS destination ein und klickst SAVE SETTINGS. SEND TEXT sendet den bereinigten Text des ausgewählten Berichts. Speicherabbilder bleiben lokal. Server confirmed bestätigt den Empfang.
- Nach einer Verbindungsunterbrechung versucht PROCESS QUEUE, bereits freigegebene Berichte erneut zuzustellen. Mit Automatically send pending and future text crash reports und SAVE SETTINGS erlaubst du auch das automatische Teilen ausstehender und künftiger Textberichte. Bereits eingereihte Berichte behalten ihre Freigabe, wenn du diese Option ausschaltest.

Wenn du einen Fehler selbst meldest, nenne die Version aus Hilfe → Über DrDJ Pro, Betriebssystem, Audio- oder Controller-Modell und die Schritte bis zum Fehler. Beschreibe, was du hören oder sehen wolltest und was tatsächlich passiert ist.

## Audioprobe und Start per Kommandozeile

Für eine schnelle Hörprobe kannst du eine Datei direkt über den Standard-Audioausgang abspielen. Öffne unter Windows PowerShell im Installationsordner, ersetze den Beispielpfad durch deine Datei und führe den folgenden Befehl aus.

& ".\Dr. DJ Pro.exe" --play "D:\Musik\Titel A.wav"

- Mit --analyze und einem Dateipfad prüfst du ohne Wiedergabe, ob der Titel lesbar ist. Die Ausgabe nennt Abtastrate, Kanäle, Dauer sowie Spitzen- und Effektivpegel. Hänge in PowerShell bei Bedarf | Out-Host an, um die Messwerte im Terminal zu sehen.
- Mit --mix und zwei Dateipfaden spielst du beide Titel gleichzeitig über den Standard-Audioausgang ab. Setze jeden Pfad mit Leerzeichen in eigene Anführungszeichen.
- Mit --gui öffnest du die Bedienoberfläche. Gibst du danach genau zwei Dateipfade an, lädt die App den ersten Titel auf A und den zweiten auf B. Mit --demo kannst du die simulierte Oberfläche ohne echte Audioausgabe ausprobieren.
