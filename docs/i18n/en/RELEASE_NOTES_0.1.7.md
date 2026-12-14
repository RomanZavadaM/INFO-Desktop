# INFO Desktop v0.1.7

New in 0.1.7: device key warning and renewal from the console (`key status`, `key renew`), read-only `diagnostics` and `published`.

The key is valid for 30 days from registration or the last renewal. `key status` shows the date and days left; `key renew` renews a key that is still valid. From 3 days before the end every command that contacts the server adds a warning.

An expired or revoked key cannot be renewed (HTTP 401): create a new registration file on the server and import it in the window.

Verified on Windows against a live server: read commands, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Not verified: `settings apply --yes`, `settings rollback --yes`, `themes save`, the 3-day warning itself, macOS, Linux.
