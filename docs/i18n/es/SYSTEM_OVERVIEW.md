# INFO Desktop — Descripción del sistema

INFO Desktop es un puesto de redacción independiente para servidores compatibles con INFO. El cliente se ocupa de la interfaz, el idioma, las vistas previas y las acciones permitidas; el servidor, de datos, permisos, rutas, publicación y auditoría. Desktop **no es un segundo servidor**.

Transporte: `info-desktop-protocol/1`, TLS con CA privada, GET autenticados y POST con permisos, clave en el almacén seguro. La pasarela INFO solo es accesible por VPN.

Consola y ventana comparten el paquete `src-tauri/core`. La fecha de caducidad (sin la clave) se guarda en `key.json`; la renovación usa el transporte común.

Las otras plataformas (ahora WhatsApp) las atiende un servicio separado en el servidor, no la aplicación. Desktop muestra su estado y, si el servidor lo permite, le entrega una publicación **adicional**; no guarda claves ni sesiones de las plataformas.
