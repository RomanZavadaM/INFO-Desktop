# INFO Desktop — Manual de usuario

Versión estable actual: **0.1.10**. [Descargar](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.10)

## Dos cosas distintas

- **Las acciones manuales** (guardar, omitir, aplazar, crear, publicar) van directamente al servidor y no se escriben en XLSX.
- **Los ajustes XLSX y los temas** cambian las reglas automáticas de los canales en producción.

## Conexión

1. Instale INFO Desktop y elija el idioma.
2. Importe el archivo de registro entregado por el administrador.
3. El dispositivo se activa una vez; la clave queda en el almacén seguro del sistema.
4. Pulse **Conectar**.

## Vigencia de la clave del dispositivo

La clave vale 30 días. La ventana la renueva al conectar cuando quedan 7 días o menos, así que abra la aplicación al menos cada tres semanas. Si aparece «HTTP 401», ha caducado: importe un nuevo archivo de registro. La consola avisa 3 días antes.

## Trabajo con la cola

- a la izquierda los canales, en el centro la cola editorial, a la derecha el material con fuentes, traducciones y multimedia;
- edite título, texto y canal y pulse **Guardar**, o guarde y pase al siguiente;
- **Omitir**, **+1 hora**, **Crear** y **Publicar** solo si el servidor concede el permiso.

El editor muestra el texto con formato; B, I, U, cita y enlace actúan sobre la selección, «Código HTML» abre el código. Al pegar entra texto sin formato.

## Primera configuración

El botón «Primera configuración» funciona sin servidor y crea `info-first-setup.xlsx` en su equipo; no se envía nada. Copie el archivo al servidor, cárguelo con la opción 1 de `info menu` y después bórrelo: contiene datos de acceso.

## Publicación en otra plataforma

Debajo del editor hay pestañas de plataformas. La pestaña de una plataforma (por ejemplo WhatsApp) tiene su propio texto: se toma del editor y después se edita aparte. Elija un canal y pulse «Publicar»: es una publicación **adicional** y el estado del material en Telegram no cambia. Hágalo antes de publicar en Telegram, porque el material publicado sale de la cola.

## Ajustes del servidor (XLSX)

En «Ajustes»: descargue el archivo actual, edite una copia, compruébela, ejecute la prueba «qué cambia», aplique tras confirmar; «Revertir» vuelve al estado anterior. Requiere `settings.read` y `settings.write`.

«Temas»: elija un tema, edite palabras (`palabra*` — inicio de palabra, `palabra!` — esta forma exacta), compruebe con un titular y guarde.

Ajustes y temas cambian canales **en producción**. Revertir no borra lo publicado; haga siempre la prueba antes.

## Otras plataformas

Si el servidor también publica en otras plataformas, arriba aparece el botón **«Otras plataformas»**. Para cada canal muestra la última publicación, la cantidad en las últimas 24 horas, la cola y si la publicación está detenida o la última ejecución falló. Solo consulta: desde aquí no se publica nada. Consola: `outputs`.

## Modo consola

`info-desktop-cli` hace lo mismo que la ventana, a través de ella o de forma autónoma. Manual: [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Seguridad

No entregue a terceros el archivo de registro ni la clave. La clave solo está en el almacén seguro del sistema.

## Acerca de
El botón pequeño ⓘ junto al selector de idioma: versión, descripción breve, ayuda y licencia.
