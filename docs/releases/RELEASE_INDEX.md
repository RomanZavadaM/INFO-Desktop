# INFO Desktop — індекс релізів

## Поточний stable — 23.12.2026
**[v0.1.10](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.10)** — на вкладках інших платформ сховано кнопку публікації в Telegram, а «Про програму» стало маленькою кнопкою збоку. Примітки: `RELEASE_NOTES_0.1.10.md`.

## Попередній stable — 23.12.2026
**[v0.1.9](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.9)** — вкладки платформ із додатковою публікацією, вікно «Про програму». Примітки: `RELEASE_NOTES_0.1.9.md`.

## Раніше — v0.1.8, 23.12.2026
**[v0.1.8](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.8)** — панель «Інші платформи» й консольна команда `outputs` (лише читання). Примітки: `RELEASE_NOTES_0.1.8.md`.

## Раніше — v0.1.7, 14.12.2026
**[v0.1.7](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.7)** — строк ключа пристрою (`key status`, `key renew`, попередження за 3 дні), читання `diagnostics` і `published`. Примітки: `RELEASE_NOTES_0.1.7.md`.

## Раніше — v0.1.6, 16.11.2026
**[v0.1.6](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.6)** — опубліковано 16.11.2026, позначено «Latest», Release Actions **43863709274 — SUCCESS**. 12 пакетів і 4 файли SHA256. У складі: форма «Перше налаштування» (локально, без сервера). Примітки: `RELEASE_NOTES_0.1.6.md`. Не перевірено: відкриття створеного файла в Excel і завантаження його на сервері.

## Раніше — v0.1.5, 05.11.2026
**[v0.1.5](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.5)** — опубліковано 05.11.2026 (21:39 UTC), Release Actions **42112086751 — SUCCESS** (verify, Windows, Linux, macOS ARM64, macOS Intel, publish).
12 пакетів і 4 файли SHA256: Windows EXE/MSI, Linux AppImage/DEB, macOS ARM64 і Intel DMG та Portable ZIP, консоль `info-desktop-cli` для Windows (EXE), Linux і macOS (tar.gz).
Контрольну суму `INFO-Desktop-CLI_0.1.5_Windows_x64.exe` звірено зі скачаним файлом. У складі: швидший редакторський цикл і консольний режим (`docs/guides/CONSOLE_MANUAL.md`). Примітки: `docs/releases/RELEASE_NOTES_0.1.5.md`.

## Раніше — v0.1.4, 25.10.2026
**[v0.1.4](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.4)** — опубліковано 24.10.2026.  
Release Actions **40128755256 — SUCCESS**. 8 застосункових пакетів + 4 SHA256SUMS:
Windows EXE/MSI, Linux AppImage/DEB, macOS ARM64 DMG/Portable ZIP, macOS Intel x86_64 DMG/Portable ZIP.

У v0.1.4 входять візуальний редактор PR #12, приховування Windows-консолі PR #13 і timestamp у XLSX-експорті PR #15. Manual Windows WebView2 acceptance лишається окремою перевіркою і не вважається пройденим лише через green CI.

## 0.1.4-1 — pre-release
Тестовий pre-release 24.10.2026: [v0.1.4-1](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.4-1). Використовувався перед stable v0.1.4.

## 0.1.3 — попередній stable
[Release v0.1.3](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.3), 24.10.2026. Містив XLSX/теми/пробу, але ще не містив нового візуального редактора.

## 0.1.2
[Release v0.1.2](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.2), 22.10.2026.

## 0.1.1
[Release v0.1.1](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.1), 20.10.2026. Перший стабільний multiplatform Release з production-connected acceptance manual create.

Пов'язаний сервер INFO — окремий репозиторій. На 25.10.2026 останній підтверджений LIVE: `20261024-1653`. Публічний Telegram SEND у цих Desktop acceptance-тестах не виконувався.
