# INFO Desktop — Benutzerhandbuch

Aktuelle stabile Version: **0.1.10**. [Herunterladen](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.10)

## Zwei verschiedene Dinge

- **Manuelle Aktionen** (speichern, überspringen, verschieben, erstellen, veröffentlichen) gehen direkt an den Server und werden nicht in XLSX geschrieben.
- **XLSX-Einstellungen und Themen** ändern die automatischen Regeln der Live-Kanäle.

## Verbinden

1. INFO Desktop installieren und die Oberflächensprache wählen.
2. Die vom Administrator ausgestellte Registrierungsdatei importieren.
3. Das Gerät wird einmal aktiviert; der Schlüssel liegt im sicheren Speicher des Betriebssystems.
4. **Verbinden** drücken.

## Gültigkeit des Geräteschlüssels

Der Schlüssel gilt 30 Tage. Das Fenster erneuert ihn beim Verbinden selbst, wenn höchstens 7 Tage bleiben; öffnen Sie die Anwendung daher mindestens alle drei Wochen. Bei «HTTP 401» ist er abgelaufen: neue Registrierungsdatei importieren. Die Konsole warnt 3 Tage vorher.

## Arbeit mit der Warteschlange

- links Kanäle, in der Mitte die Redaktionswarteschlange, rechts der Beitrag mit Quellen, Übersetzungen und Medien;
- Titel, Text und Kanal ändern, dann **Speichern** oder speichern und zum nächsten;
- **Überspringen**, **+1 Stunde**, **Erstellen** und **Veröffentlichen** nur mit Berechtigung des Servers.

Der Editor zeigt formatierten Text; B, I, U, Zitat und Link wirken auf die Auswahl, «HTML-Code» öffnet den Quelltext. Einfügen erfolgt als reiner Text.

## Ersteinrichtung

Die Schaltfläche «Ersteinrichtung» funktioniert ohne Server und erzeugt `info-first-setup.xlsx` auf Ihrem Rechner; nichts wird gesendet. Datei auf den Server legen, mit Punkt 1 von `info menu` laden und danach löschen: sie enthält Zugangswerte.

## Veröffentlichung auf einer weiteren Plattform

Unter dem Editor befinden sich Plattform-Tabs. Ein Plattform-Tab (z. B. WhatsApp) hat einen eigenen Text: Er wird aus dem Editor übernommen und dann getrennt bearbeitet. Wählen Sie einen Kanal und drücken Sie «Veröffentlichen»: Dies ist eine **zusätzliche** Veröffentlichung, der Telegram-Status bleibt unverändert. Tun Sie das vor der Telegram-Veröffentlichung, denn veröffentlichtes Material verlässt die Warteschlange.

## Servereinstellungen (XLSX)

Unter «Einstellungen»: aktuelle Datei laden, Kopie bearbeiten, prüfen, Probe «was ändert sich» ausführen, nach Bestätigung anwenden; «Zurücksetzen» stellt den vorherigen Stand her. Erfordert `settings.read` und `settings.write`.

«Themen»: Thema wählen, Wörter bearbeiten (`wort*` — Wortanfang, `wort!` — genau diese Form), an einer Beispielüberschrift prüfen und speichern.

Einstellungen und Themen ändern **Live**-Kanäle. Das Zurücksetzen entfernt veröffentlichte Beiträge nicht; immer zuerst die Probe ausführen.

## Weitere Plattformen

Wenn der Server auch auf anderen Plattformen veröffentlicht, erscheint oben die Schaltfläche **«Weitere Plattformen»**. Pro Kanal sieht man den letzten Beitrag, die Anzahl der letzten 24 Stunden, die Warteschlange sowie einen Stopp oder Fehler des letzten Laufs. Nur Ansicht: von hier aus wird nichts veröffentlicht. Konsole: `outputs`.

## Konsolenmodus

`info-desktop-cli` tut dasselbe wie das Fenster, über das offene Fenster oder eigenständig. Anleitung: [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Sicherheit

Registrierungsdatei und Geräteschlüssel nie weitergeben. Der Schlüssel liegt nur im sicheren Speicher des Systems.

## Über das Programm
Die kleine Schaltfläche ⓘ neben der Sprachwahl: Version, Kurzbeschreibung, Hilfe und Lizenz.
