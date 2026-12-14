# INFO Desktop — Manual de usuario

1. Install INFO Desktop.
2. Select the interface language.
3. Import the administrator-provided registration file.
4. Activate the device once; the reusable secret is stored in the OS secure credential store.
5. Connect to the INFO server.
6. Select a channel and item from the editorial queue.
7. Review sources/media, edit title/text/channel and save.
8. Use skip/defer/create/publish only when the server grants the required scopes.

Manual create sends title, text, channel and optional source URL to the server and places the result into the normal editorial queue.

Desktop no accede directamente a SQLite, no usa SSH como protocolo de aplicación, guarda los secretos reutilizables solo en el almacén seguro del SO y usa permisos por scope.

La aceptación en producción del 20/10/2026 con INFO 20261020-2040 confirmó la creación manual de extremo a extremo. No se realizó ningún SEND público de Telegram.

## Ajustes del servidor (XLSX)
El botón «Ajustes» en la cabecera: «Descargar los ajustes actuales» guarda el XLSX; el archivo editado se elige con «Elegir archivo XLSX» - el servidor solo lo comprueba y muestra un resumen; «Aplicar el archivo comprobado» lo aplica tras la confirmación; «Revertir la última aplicación» devuelve el estado anterior. Requiere los scopes `settings.read` y `settings.write` (se otorgan en el registro). La prueba «qué cambia en 48 horas» aún se ejecuta en el servidor con `info xlsx try-pending`.

### Prueba y temas
«Prueba: qué cambia en 48 h» inicia un cálculo en el servidor (unos minutos) y muestra un informe por canal. Pestaña «Temas»: elija un tema, edite las palabras (`palabra*` - inicio de palabra, `palabra!` - exactamente esta forma), compruébelas con un titular de ejemplo y guárdelas; la reversión está en «Ajustes».

## Modo consola

El modo consola (`info-desktop-cli`) hace lo mismo que la ventana: cola, explicación de rutas, crear y editar elementos, publicar, ajustes XLSX y temas. Funciona a través de la ventana abierta (casilla «Permitir que la consola funcione a través de esta ventana») o de forma independiente. Manual completo: [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Vigencia de la clave del dispositivo

La clave vale 30 días. La ventana la renueva al conectar cuando quedan 7 días o menos. La consola avisa 3 días antes: `key status` muestra el tiempo restante, `key renew` renueva una clave aún válida. Si caducó (HTTP 401), importe un nuevo archivo de registro.
