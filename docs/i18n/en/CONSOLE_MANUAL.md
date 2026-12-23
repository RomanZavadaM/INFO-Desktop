# INFO Desktop console mode: manual

Status: stable version 0.1.10. Two modes: through the open window and standalone.

## What it is

`info-desktop-cli` shows the queue, explains routes, creates, edits and publishes items, works with XLSX settings and themes. The device key comes from the same secure store as the window's and is never printed.

## Modes

- **Through the open window:** tick «Let the console work through this window». The entry is local (127.0.0.1) with a one-time session password; the key is not passed.
- **Standalone:** uses the connection profile written by the window (no keys inside) and the key from the OS store.
- `--mode auto` (default), `--mode app`, `--mode alone`; an explicit `--profile` without `--mode` means standalone.

## First run

1. Connect in the application window (with our server the VPN must be on).
2. The window writes the profile; manually: `profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`.
3. Check: `info-desktop-cli status`.

## Commands

Run `info-desktop-cli` without arguments for the full help.

| Task | Command |
|---|---|
| List channels | `channels` |
| Server diagnostics report (read-only) | `diagnostics` |
| Status of other platforms (read-only; if the server provides it) | `outputs` |
| Text of an item for another platform | `outputs render <id>` |
| Additional publication to another platform | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| Published rows of a channel (read-only) | `published --channel CODE [--hours N]` |
| Device key lifetime | `key status`, `key renew` |
| Queue | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| Item with sources | `queue show ID` |
| Why it is in this channel | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| Create an item | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| Edit an item | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| Skip, defer, publish | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| XLSX settings | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| Themes and words | `themes list`, `themes test ...`, `themes save ...` |

## Device key lifetime

The key is valid for 30 days from registration or the last renewal. `key status` shows the date and days left; `key renew` renews a key that is still valid. From 3 days before the end every command that contacts the server adds a warning.

```
info-desktop-cli key status
info-desktop-cli key renew
```

An expired or revoked key cannot be renewed (HTTP 401): create a new registration file on the server and import it in the window.

## Changing settings

`settings check`, then `settings probe` and `settings probe-status`, then `settings apply`. Without `--yes` the command only shows what would be applied; exactly the checked file is applied. Rollback: `settings rollback --yes`. Publishing needs no confirmation.

## Exit codes

0 success, 1 command error, 2 wrong arguments, 3 no connection or key, 4 server refused.

## What was verified

Verified on Windows against a live server: read commands, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Not verified: `settings apply --yes`, `settings rollback --yes`, `themes save`, the 3-day warning itself, macOS, Linux.
