# Protocole INFO Desktop

**Identifier:** `info-desktop-protocol/1`

Base path: `/api/info-desktop/v1`.

Read operations: handshake, status, channels, paginated queue, item detail and authenticated media preview.

Scoped write operations: save/edit, skip, defer, manual create and publish. Access is controlled server-side through scopes such as `item.write`, `item.create` and `publish.write`.

Queue data is a prepared editorial view; clicks must not trigger heavy routing/quality recomputation. Desktop never writes directly to the database.

Credentials are device secrets and must not be committed to Git or packaged into releases. Unknown fields are ignored; incompatible protocol identifiers are rejected.

- `GET /queue/{id}/why?channel=&scope=` - explique les décisions des canaux pour l'événement (scope `item.read`, lecture seule) : `channels` (code, mode, ok, raison) et `rules` (arbre de conditions XLSX du canal choisi)
- `GET /diagnostics` - rapport de diagnostic préparé par un service distinct du serveur (scope `queue.read`, lecture seule) ; sans rapport, `available=false`
- `GET /published?channel=&hours=&limit=&offset=` - lignes publiées de la file d'un canal sur les dernières heures (scope `queue.read`, lecture seule) : numéro de message Telegram, statut, heure, titre et texte ; pour rapprocher d'un export du canal

- Paramètres XLSX (scopes `settings.read`, `settings.write`) : `GET /settings/status`, `GET /settings/xlsx`, `POST /settings/xlsx/check`, `POST /settings/xlsx/apply`, `POST /settings/xlsx/rollback` - export, vérification sans application, application avec annulation en une étape ; même format et mêmes règles que le bot Telegram et `info menu`.

- Essai : `POST /settings/probe` (202), `GET /settings/probe` (état `none|queued|running|done|error` et texte du rapport). Thèmes : `GET /themes`, `POST /themes/test` `{words,text}`, `POST /themes/save` `{topic,words}` (l'état précédent est conservé pour l'annulation).

- `GET /outputs` - état des services qui publient sur d’autres plateformes (scope `queue.read`, lecture seule).
- `POST /outputs/render` `{item_id, draft_text?}` (scope `item.read`) - texte pour la plateforme à partir d’un élément : `{text, limit}` ; rien n’est enregistré.
- `POST /outputs/publish` `{platform, id, channel, text, item_id?, title?}` (scope `publish.write`) - place une publication dans la file du service de la plateforme : `{ok, state}` ; répéter le même `id` n’ajoute rien. Disponible seulement si le handshake contient `outputs.publish` ; l’état Telegram de l’élément ne change pas.
