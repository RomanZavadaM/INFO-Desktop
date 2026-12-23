# INFO Desktop Konsolenmodus: Anleitung

Stand: stabile Version 0.1.10. Zwei Modi: über das offene Fenster und eigenständig.

## Was es ist

`info-desktop-cli` zeigt die Warteschlange, erklärt Routen, erstellt, bearbeitet und veröffentlicht Beiträge, arbeitet mit XLSX-Einstellungen und Themen. Der Geräteschlüssel stammt aus demselben sicheren Speicher und wird nie ausgegeben.

## Modi

- **Über das offene Fenster:** «Konsole darf über dieses Fenster arbeiten» ankreuzen. Zugang nur lokal (127.0.0.1) mit Einmalpasswort; der Schlüssel wird nicht übergeben.
- **Eigenständig:** nutzt das vom Fenster geschriebene Verbindungsprofil (ohne Schlüssel) und den Schlüssel aus dem Systemspeicher.
- `--mode auto` (Standard), `--mode app`, `--mode alone`; `--profile` ohne `--mode` bedeutet eigenständig.

## Erster Start

1. Im Anwendungsfenster verbinden (für unseren Server muss das VPN an sein).
2. Das Profil schreibt das Fenster; manuell: `profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`.
3. Prüfen: `info-desktop-cli status`.

## Befehle

`info-desktop-cli` ohne Argumente zeigt die vollständige Hilfe.

| Aufgabe | Befehl |
|---|---|
| Kanäle auflisten | `channels` |
| Diagnosebericht des Servers (nur Lesen) | `diagnostics` |
| Status weiterer Plattformen (nur Lesen; wenn der Server ihn liefert) | `outputs` |
| Text eines Materials für eine weitere Plattform | `outputs render <id>` |
| Zusätzliche Veröffentlichung auf einer weiteren Plattform | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| Veröffentlichte Zeilen eines Kanals (nur Lesen) | `published --channel CODE [--hours N]` |
| Gültigkeit des Schlüssels | `key status`, `key renew` |
| Warteschlange | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| Beitrag mit Quellen | `queue show ID` |
| Warum in diesem Kanal | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| Beitrag erstellen | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| Beitrag ändern | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| Überspringen, verschieben, veröffentlichen | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| XLSX-Einstellungen | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| Themen und Wörter | `themes list`, `themes test ...`, `themes save ...` |

## Gültigkeit des Geräteschlüssels

Der Schlüssel gilt 30 Tage ab Registrierung oder letzter Erneuerung. `key status` zeigt Datum und verbleibende Tage; `key renew` erneuert einen noch gültigen Schlüssel. Ab 3 Tagen vor Ablauf warnt jeder Befehl, der den Server anspricht.

```
info-desktop-cli key status
info-desktop-cli key renew
```

Ein abgelaufener oder widerrufener Schlüssel lässt sich nicht erneuern (HTTP 401): neue Registrierungsdatei auf dem Server erstellen und im Fenster importieren.

## Einstellungen ändern

`settings check`, dann `settings probe` und `settings probe-status`, dann `settings apply`. Ohne `--yes` wird nur angezeigt; angewendet wird genau die geprüfte Datei. Zurücksetzen: `settings rollback --yes`. Veröffentlichen braucht keine Bestätigung.

## Exit-Codes

0 Erfolg, 1 Befehlsfehler, 2 falsche Argumente, 3 keine Verbindung oder kein Schlüssel, 4 Server lehnt ab.

## Was geprüft wurde

Unter Windows mit echtem Server geprüft: Lesebefehle, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Nicht geprüft: `settings apply --yes`, `settings rollback --yes`, `themes save`, die 3-Tage-Warnung selbst, macOS, Linux.
