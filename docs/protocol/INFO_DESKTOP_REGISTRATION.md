# INFO Desktop Registration Protocol v1

**Identifier:** `info-desktop-registration/1`  
**Status:** deployed/accepted for current INFO Desktop

## Користувацький сценарій
```text
встановити INFO Desktop
→ імпортувати registration file
→ активувати пристрій
→ працювати
```

Користувачу не потрібно вручну встановлювати окремий сертифікат або вводити постійний секрет у UI.

## Registration file
Містить server, port, registration_id, одноразовий registration_token, expiry та public INFO Desktop CA certificate.

## Activation
1. Desktop читає файл.
2. Одноразовий token використовується для enrollment.
3. Сервер видає `device_id` + high-entropy `device_secret`.
4. `device_secret` зберігається тільки в OS secure credential store.
5. Одноразовий token видаляється локально.
6. Сервер зберігає hash reusable secret.

## Scopes
Поточна схема підтримує окремі права читання та редакторські scopes, включно з `queue.read`, `item.read`, `media.preview`, `item.write`, `item.create`, `publish.write`.

## Rotation / revoke
Ключ пристрою в INFO діє 30 днів. `POST /api/info-desktop-registration/v1/rotate` `{device_id, device_secret}` повертає новий ключ і `credential_expires_at`; старий діє ще коротко (зараз 60 хвилин). Прострочений або відкликаний ключ відхиляється (401), тоді потрібна нова реєстрація. Відкликання одного пристрою не впливає на інші. Докладніше: [строк і поновлення ключа](../architecture/CREDENTIAL_ROTATION.md).

## TLS trust
Registration містить публічний CA, а не production secret. Native client використовує цей CA тільки для INFO transport і не встановлює його глобально в ОС.

## Production boundary
Hostname/port/firewall/rate-limit не хардкодяться в публічному Desktop repo. Поточний gateway INFO лишається VPN-only.
