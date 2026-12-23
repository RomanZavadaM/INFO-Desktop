# INFO Desktop — System overview

INFO Desktop is a separate editorial workstation for INFO-compatible servers. The client owns the interface, localization, previews and permitted actions; the server owns data, permissions, routing, publication and audit. Desktop is **not a second server**.

Transport: `info-desktop-protocol/1`, TLS with a private CA, authenticated GET and scoped POST, device key in the OS secure store. The INFO gateway is VPN-only.

The console and the window share the `src-tauri/core` crate. The key expiry date (without the key) is kept in `key.json`; renewal goes through the shared transport.

Other platforms (currently WhatsApp) are served by a separate service on the server, not by the application. Desktop shows its state and, when the server allows it, hands it an **additional** post; it stores no platform keys or sessions.
