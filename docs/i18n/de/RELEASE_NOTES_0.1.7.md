# INFO Desktop v0.1.7

Neu in 0.1.7: Warnung und Erneuerung des Geräteschlüssels in der Konsole (`key status`, `key renew`), nur lesend `diagnostics` und `published`.

Der Schlüssel gilt 30 Tage ab Registrierung oder letzter Erneuerung. `key status` zeigt Datum und verbleibende Tage; `key renew` erneuert einen noch gültigen Schlüssel. Ab 3 Tagen vor Ablauf warnt jeder Befehl, der den Server anspricht.

Ein abgelaufener oder widerrufener Schlüssel lässt sich nicht erneuern (HTTP 401): neue Registrierungsdatei auf dem Server erstellen und im Fenster importieren.

Unter Windows mit echtem Server geprüft: Lesebefehle, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Nicht geprüft: `settings apply --yes`, `settings rollback --yes`, `themes save`, die 3-Tage-Warnung selbst, macOS, Linux.
