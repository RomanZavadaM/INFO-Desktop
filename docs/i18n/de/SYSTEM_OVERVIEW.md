# INFO Desktop — Systemüberblick

INFO Desktop ist ein eigener Redaktionsarbeitsplatz für INFO-kompatible Server. Der Client verantwortet Oberfläche, Lokalisierung, Vorschau und erlaubte Aktionen; der Server Daten, Rechte, Routing, Veröffentlichung und Audit. Desktop ist **kein zweiter Server**.

Transport: `info-desktop-protocol/1`, TLS mit privater CA, authentifizierte GET und berechtigte POST, Schlüssel im sicheren Systemspeicher. Das INFO-Gateway ist nur per VPN erreichbar.

Konsole und Fenster teilen das Paket `src-tauri/core`. Das Ablaufdatum (ohne Schlüssel) liegt in `key.json`; die Erneuerung läuft über den gemeinsamen Transport.

Andere Plattformen (derzeit WhatsApp) bedient ein eigener Dienst auf dem Server, nicht die Anwendung. Desktop zeigt seinen Zustand und übergibt ihm, wenn der Server es erlaubt, einen **zusätzlichen** Beitrag; Schlüssel oder Sitzungen der Plattformen speichert es nicht.
