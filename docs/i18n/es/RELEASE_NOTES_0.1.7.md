# INFO Desktop v0.1.7

Novedades en 0.1.7: aviso y renovación de la clave desde la consola (`key status`, `key renew`), y `diagnostics` y `published` de solo lectura.

La clave vale 30 días desde el registro o la última renovación. `key status` muestra la fecha y los días restantes; `key renew` renueva una clave aún válida. Desde 3 días antes del final cada orden que contacta con el servidor añade un aviso.

Una clave caducada o revocada no se puede renovar (HTTP 401): cree un nuevo archivo de registro en el servidor e impórtelo en la ventana.

Verificado en Windows con un servidor real: órdenes de lectura, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Sin verificar: `settings apply --yes`, `settings rollback --yes`, `themes save`, el aviso de 3 días, macOS, Linux.
