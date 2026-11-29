# MIDI-Szenen und Begleitung

## Eine Szene anlegen und wieder öffnen
Mit dem Szeneneditor kannst du eine Melodie als MIDI-Noten festhalten und eine passende Bass- oder Akkordbegleitung ausprobieren. Öffne Set → Set planen… → MIDI scene editor, beginne mit New und gib der Szene einen Namen. Lege BPM, Taktart, Taktanzahl (Bars) und Tonart (Key) fest. Bestätige mit Confirm timing / key.
Wähle Save und einen Ordner. Die Szene wird unter ihrem Namen mit der Endung .drdjscene.json gespeichert. Zum Weiterarbeiten trägst du denselben Szenennamen ein, wählst Open und dann den Ordner. Undo nimmt den letzten Bearbeitungsschritt zurück.

## Noten bearbeiten und Sampler-Pads koppeln
Wähle im Reiter Events die Rolle Melody, Accompaniment oder eines der vier Pads. Mit Pitch und Velocity legst du Tonhöhe und Anschlagstärke fest. Start-Takt und Duration bestimmen Einsatz und Länge in MIDI-Ticks. Approved bestätigt die Note. Add legt sie an. Für Änderungen an einer vorhandenen Note markierst du die Zeile und klickst nach der Bearbeitung auf Update. Remove entfernt die gewählte Note.
Im Reiter Sampler-Groove wählst du die Pad-Spuren, die denselben Groove erhalten sollen. Stelle mit Intensity (%) die Stärke und mit Max shift (ms) die maximale zeitliche Verschiebung ein. Groove anwenden übernimmt beides. Über Sampler-Groove hören hörst du das Ergebnis am separaten Kopfhörerausgang.

## Eine Audiophrase in Melodienoten übertragen
1. Bestätige zuerst das Szenentempo. Markiere in der Bibliothek eine Aufnahme mit gut erkennbarer einstimmiger Melodie und öffne den Reiter Audio-Phrase. Wähle Original / isolated file oder einen vorbereiteten Bass- oder Gesangs-Stem.
2. Grenze die Passage mit Source start (s) und Duration (s) auf höchstens 60 Sekunden ein. Ausgewähltes Audio verknüpfen verknüpft den Ausschnitt mit der Szene. Original hören spielt ihn am Kopfhörer.
3. Ausgewählten Track transkribieren ermittelt Notenvorschläge und ersetzt damit die bisherigen Melodie-Ereignisse der Szene. Prüfe die Tonhöhen und Einsätze im Reiter Events. Setze bei passenden Noten Approved und übernimm es mit Update.
4. Vergleiche die bestätigten Noten über Noten hören mit der Originalpassage. Export melody MIDI schreibt die Melodie in den gewählten Ausgabeordner.

## Eine Bass- oder Akkordbegleitung erzeugen
Verwende eine viertaktige Szene mit bestätigter Dur- oder Molltonart, bestätigtem Tempo und bestätigten Melodienoten. Klicke im Reiter Accompaniment auf Bass- und Akkordvarianten generieren. Über Nur Original, Bass hören und Akkorde hören vergleichst du die Varianten mit der verknüpften Passage am Kopfhörer. Vorschau stoppen beendet das Vorhören. Bass verwenden oder Akkorde verwenden übernimmt die gewünschte Begleitung. Export accompaniment MIDI schreibt sie als MIDI-Datei.

## Noten auf eine andere Tonleiter übertragen
Wähle im Reiter Scale den Grundton und Dur oder Moll für die Ausgangs- und die Zieltonleiter. Klicke auf Noten zuordnen. Prüfe die vorgeschlagenen Änderungen. Bei einem chromatischen Ton oder einem Ton außerhalb des MIDI-Bereichs behält Original-Pitch beibehalten die bisherige Tonhöhe. Für eine eigene Entscheidung gibst du die gewünschte MIDI-Tonhöhe ein und bestätigst mit Use MIDI pitch.
Vergleiche Ausgangs- und Zielfassung mit Quelle hören und Ziel hören. Mapping anwenden übernimmt die geprüfte Zuordnung in die Szene. Mit Discard verwirfst du den Vorschlag.
