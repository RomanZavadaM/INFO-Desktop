# Geräteregistrierung

`info-desktop-registration/1`

Desktop installieren, Registrierungsdatei importieren, Gerät aktivieren, arbeiten. Die Datei enthält Server, Port, einmalige ID und Token, Ablauf und die öffentliche INFO-Desktop-CA.

Nach der Anmeldung liefert der Server `device_id` und `device_secret`; das Geheimnis liegt nur im sicheren Systemspeicher, der Server speichert den Hash.

Der Geräteschlüssel gilt 30 Tage. `POST /api/info-desktop-registration/v1/rotate` liefert einen neuen; der alte gilt noch kurz (60 Minuten). Abgelaufene oder widerrufene Schlüssel werden abgelehnt (401).
