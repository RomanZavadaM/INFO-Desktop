# Protocolo INFO Desktop

**Identifier:** `info-desktop-protocol/1`

Base path: `/api/info-desktop/v1`.

Read operations: handshake, status, channels, paginated queue, item detail and authenticated media preview.

Scoped write operations: save/edit, skip, defer, manual create and publish. Access is controlled server-side through scopes such as `item.write`, `item.create` and `publish.write`.

Queue data is a prepared editorial view; clicks must not trigger heavy routing/quality recomputation. Desktop never writes directly to the database.

Credentials are device secrets and must not be committed to Git or packaged into releases. Unknown fields are ignored; incompatible protocol identifiers are rejected.

- `GET /queue/{id}/why?channel=&scope=` - explica las decisiones de los canales para el evento (scope `item.read`, solo lectura): `channels` (código, modo, ok, motivo) y `rules` (árbol de condiciones XLSX del canal elegido)
- `GET /diagnostics` - informe de diagnóstico que prepara un servicio aparte del servidor (scope `queue.read`, solo lectura); sin informe, `available=false`
- `GET /published?channel=&hours=&limit=&offset=` - filas publicadas de la cola de un canal en las últimas horas (scope `queue.read`, solo lectura): número de mensaje de Telegram, estado, hora, título y texto; para conciliar con una exportación del canal

- Ajustes XLSX (scopes `settings.read`, `settings.write`): `GET /settings/status`, `GET /settings/xlsx`, `POST /settings/xlsx/check`, `POST /settings/xlsx/apply`, `POST /settings/xlsx/rollback` - exportar, comprobar sin aplicar, aplicar con reversión de un paso; mismo formato y reglas que el bot de Telegram y `info menu`.

- Prueba: `POST /settings/probe` (202), `GET /settings/probe` (estado `none|queued|running|done|error` y texto del informe). Temas: `GET /themes`, `POST /themes/test` `{words,text}`, `POST /themes/save` `{topic,words}` (el estado anterior se conserva para revertir).

- `GET /outputs` - estado de los servicios que publican en otras plataformas (scope `queue.read`, solo lectura).
- `POST /outputs/render` `{item_id, draft_text?}` (scope `item.read`) - texto para la plataforma a partir de un elemento: `{text, limit}`; no se guarda nada.
- `POST /outputs/publish` `{platform, id, channel, text, item_id?, title?}` (scope `publish.write`) - pone una publicación en la cola del servicio de la plataforma: `{ok, state}`; repetir el mismo `id` no añade nada. Solo disponible si el handshake contiene `outputs.publish`; el estado en Telegram del elemento no cambia.
