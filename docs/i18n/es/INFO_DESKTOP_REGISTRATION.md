# Registro del dispositivo

`info-desktop-registration/1`

Instale Desktop, importe el archivo de registro, active el dispositivo y trabaje. El archivo contiene servidor, puerto, identificador y token de un solo uso, su caducidad y la CA pública.

Tras el alta el servidor devuelve `device_id` y `device_secret`; el secreto solo está en el almacén seguro y el servidor guarda su resumen.

La clave vale 30 días. `POST /api/info-desktop-registration/v1/rotate` devuelve una nueva; la anterior sirve un rato (60 minutos). Una clave caducada o revocada se rechaza (401).
