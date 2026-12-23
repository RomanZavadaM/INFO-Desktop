# Modo consola de INFO Desktop: manual

Estado: versión estable 0.1.10. Dos modos: a través de la ventana abierta y autónomo.

## Qué es

`info-desktop-cli` muestra la cola, explica rutas, crea, edita y publica materiales, trabaja con ajustes XLSX y temas. La clave sale del mismo almacén seguro y nunca se imprime.

## Modos

- **A través de la ventana:** marque «Permitir que la consola trabaje a través de esta ventana». Acceso local (127.0.0.1) con contraseña de un solo uso; la clave no se transmite.
- **Autónomo:** usa el perfil de conexión escrito por la ventana (sin claves) y la clave del almacén del sistema.
- `--mode auto` (por defecto), `--mode app`, `--mode alone`; `--profile` sin `--mode` significa autónomo.

## Primer uso

1. Conéctese en la ventana de la aplicación (con nuestro servidor la VPN debe estar activa).
2. La ventana escribe el perfil; a mano: `profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`.
3. Compruebe: `info-desktop-cli status`.

## Órdenes

Ejecute `info-desktop-cli` sin argumentos para ver la ayuda completa.

| Tarea | Orden |
|---|---|
| Lista de canales | `channels` |
| Informe de diagnóstico del servidor (solo lectura) | `diagnostics` |
| Estado de otras plataformas (solo lectura; si el servidor lo ofrece) | `outputs` |
| Texto del material para otra plataforma | `outputs render <id>` |
| Publicación adicional en otra plataforma | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| Filas publicadas de un canal (solo lectura) | `published --channel CODE [--hours N]` |
| Vigencia de la clave | `key status`, `key renew` |
| Cola | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| Material con fuentes | `queue show ID` |
| Por qué está en este canal | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| Crear material | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| Editar material | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| Omitir, aplazar, publicar | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| Ajustes XLSX | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| Temas y palabras | `themes list`, `themes test ...`, `themes save ...` |

## Vigencia de la clave del dispositivo

La clave vale 30 días desde el registro o la última renovación. `key status` muestra la fecha y los días restantes; `key renew` renueva una clave aún válida. Desde 3 días antes del final cada orden que contacta con el servidor añade un aviso.

```
info-desktop-cli key status
info-desktop-cli key renew
```

Una clave caducada o revocada no se puede renovar (HTTP 401): cree un nuevo archivo de registro en el servidor e impórtelo en la ventana.

## Cambiar ajustes

`settings check`, luego `settings probe` y `settings probe-status`, luego `settings apply`. Sin `--yes` solo muestra lo que se aplicaría; se aplica exactamente el archivo comprobado. Revertir: `settings rollback --yes`. Publicar no pide confirmación.

## Códigos de salida

0 éxito, 1 error de la orden, 2 argumentos erróneos, 3 sin conexión o clave, 4 rechazo del servidor.

## Qué se ha verificado

Verificado en Windows con un servidor real: órdenes de lectura, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Sin verificar: `settings apply --yes`, `settings rollback --yes`, `themes save`, el aviso de 3 días, macOS, Linux.
