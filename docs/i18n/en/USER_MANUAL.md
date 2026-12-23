# INFO Desktop — User manual

Current stable version: **0.1.10**. [Download](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.10)

## Two different things

- **Manual editor actions** (save, skip, defer, create, publish) go straight to the server and are not written to XLSX.
- **XLSX settings and topics** change the automatic rules of the live channels.

## Connecting

1. Install INFO Desktop and select the interface language.
2. Import the registration file issued by the administrator.
3. The device is activated once; its key is stored in the operating system secure store.
4. Press **Connect**.

## Device key lifetime

The key is valid for 30 days. The window renews it by itself on connect when 7 days or less remain, so open the application at least once every three weeks. If you see «HTTP 401», the key has expired: import a new registration file. The console warns 3 days ahead.

## Working with the queue

- left: channels; middle: editorial queue; right: the selected item with sources, translations and cached media;
- edit title, text and channel, then **Save**, or save and go to the next item;
- **Skip**, **+1 hour**, **Create** and **Publish** are available only when the server grants the permission.

The editor shows formatted text; B, I, U, quote and link act on the selection, «HTML code» opens the source. Pasting is plain text.

## First setup

The «First setup» button works without a server and creates `info-first-setup.xlsx` on your computer; nothing is sent. Put the file on the server, load it with item 1 of `info menu`, then delete it: it contains access values.

## Publishing to another platform

Below the editor there are platform tabs. A platform tab (for example WhatsApp) has its own text: it is taken from the editor and then edited separately. Choose a channel and press “Publish”: this is an **additional** publication and the Telegram state of the item does not change. Do it before publishing to Telegram, because a published item leaves the queue.

## Server settings (XLSX)

In «Settings»: download the current file, edit a copy, check it, run the «what changes» probe, apply after confirmation; «Roll back» returns the previous state. Requires `settings.read` and `settings.write`.

«Topics»: choose a topic, edit words (`word*` — beginning of a word, `word!` — exactly this form), check on a sample headline and save.

Settings and topics change **live** channels. Rollback does not remove published posts; always run the probe first.

## Other platforms

If the server also publishes to other platforms, an **“Other platforms”** button appears at the top. For each channel it shows the last post, the number in the last 24 hours, the queue, and whether publishing is stopped or the last run failed. View only: nothing is published from here. Console: `outputs`.

## Console mode

`info-desktop-cli` does what the window does, through the open window or standalone. Full manual: [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Security

Never pass the registration file or the device key to others. The key is kept only in the OS secure store.

## About
The small ⓘ button next to the language selector: version, short description, help and license.
