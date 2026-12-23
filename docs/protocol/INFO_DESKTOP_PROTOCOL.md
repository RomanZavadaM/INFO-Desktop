# INFO Desktop Protocol

**Identifier:** `info-desktop-protocol/1`  
**Status:** accepted v1 surface for current INFO Desktop

Протокол є семантичним і не залежить від конкретної СУБД.

## Base path
`/api/info-desktop/v1`

## Read endpoints
- `GET /handshake`
- `GET /status`
- `GET /channels`
- `GET /diagnostics` - звіт діагностики, який готує сервер окремою службою (scope `queue.read`, лише читання); без звіту `available=false`
- `GET /outputs` - стан служб сервера, що публікують на інші платформи (scope `queue.read`, лише читання): `outputs[]` (`platform`, `generated_at`, `age_minutes`, `stopped`, `error`, `selection_at`, `channels[]`: `code`, `title`, `last_sent_at`, `sent_24h`, `queued`; `accepts_posts`, `posts[]`: `id`, `channel`, `state`, `error`, `at`) та `invalid`. Клієнт показує розділ лише коли `handshake` містить `outputs.read`. Назви платформ і каналів дає сервер.
- `GET /published?channel=&hours=&limit=&offset=` - опубліковані рядки черги каналу за останні години (scope `queue.read`, лише читання): номер повідомлення Telegram, стан, час, заголовок і текст допису; для звірки з експортом каналу
- `GET /queue`
- `GET /queue/{id}`
- `GET /queue/{id}/why?channel=&scope=` - пояснення рішення каналів для події (scope `item.read`, лише читання): `channels` (код, режим, ok, причина) і `rules` (дерево умов XLSX для вибраного каналу)
- authenticated media preview descriptors/routes

## Scoped write endpoints
Поточний клієнт може використовувати серверні операції:
- save/edit item;
- skip;
- defer;
- manual create;
- publish.

Сервер визначає доступ через scopes, зокрема `item.write`, `item.create`, `publish.write`. Клієнт не має права напряму змінювати БД.

## Додаткова публікація на інші платформи
Є лише коли `handshake` містить `outputs.publish` (хоч одна служба приймає дописи). Стан матеріалу для Telegram не змінюється.
- `POST /outputs/render` `{item_id, draft_text?}` (scope `item.read`) - текст для платформи з матеріалу: `{text, limit}`; нічого не зберігає;
- `POST /outputs/publish` `{platform, id, channel, text, item_id?, title?}` (scope `publish.write`) - ставить допис у чергу служби платформи: `{ok, state}`. `id` задає клієнт: повтор із тим самим номером нічого не дублює. Відмови 409: `unknown_platform`, `bad_id`, `platform_stopped`, `unknown_channel`, `text_empty_or_too_long`, `telegram_link`; 500 `queue_unavailable`. Підсумок видно в `GET /outputs`.

## Налаштування XLSX (scopes `settings.read`, `settings.write`)
- `GET /settings/status` - чи є перевірений файл цього пристрою і чи можна відкотити;
- `GET /settings/xlsx` - поточні налаштування: `{filename,size,base64}`;
- `POST /settings/xlsx/check` `{base64}` - перевірка файлу без застосування (помилка 400 `invalid_xlsx` з `detail`); файл запам'ятовується для цього пристрою;
- `POST /settings/xlsx/apply` - застосувати перевірений файл (409 `no_pending`, якщо файлу немає); попередній стан зберігається;
- `POST /settings/xlsx/rollback` - повернути стан перед останнім застосуванням (409 `no_rollback`).
Той самий формат, перевірки й відкат, що в боті та `info menu`.
- `POST /settings/probe` `{hours}` (202) - поставити пробу «що зміниться» для перевіреного файлу (409 `no_pending`/`busy`); виконує окрема служба сервера; `GET /settings/probe` - стан `none|queued|running|done|error` і текст звіту.

## Теми (ключові слова; scopes `settings.read`, `settings.write`)
- `GET /themes` - теми з їхніми словами (разом із «Гарячі слова» `hot` і «Регіон» `region`);
- `POST /themes/test` `{words,text}` - які слова збігаються з текстом (нічого не зберігає);
- `POST /themes/save` `{topic,words}` - замінити слова однієї теми (400 `invalid_words`); попередній стан зберігається для відкату в «Налаштуваннях».

## Handshake
Мінімально містить protocol id, instance/server name, server version, timezone, capabilities і languages. Клієнт відхиляє несумісний protocol id.

## Queue
Черга повертає **підготовлений редакційний стан**, а не запускає важкі routing/quality перерахунки на кожен клік. Підтримується bounded pagination і `next_cursor`.

## Item detail
Може містити title, draft_text, channel, state, bucket, quality metadata, eligible channels, provenance, source materials, translation state і media descriptors.

## Media
Сервер не відкриває локальні filesystem paths. Cached media подається через контрольований authenticated route. Desktop тримає preview у пам'яті.

## Authentication
Device credentials є секретами й не потрапляють у Git або release assets. Native client довіряє приватному INFO Desktop CA, отриманому через registration flow.

## Compatibility
Невідомі поля ігноруються; стабільні коди не перекладаються; display labels можуть локалізуватися.

## Audit
Write operations виконуються як серверні бізнес-операції та мають підлягати серверному audit.
