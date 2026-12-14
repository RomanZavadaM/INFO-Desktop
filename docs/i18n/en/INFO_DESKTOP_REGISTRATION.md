# Device registration

`info-desktop-registration/1`

Install Desktop, import the registration file, activate the device, work. The file carries server, port, a one-time id and token, its expiry and the public INFO Desktop CA.

After enrollment the server returns `device_id` and `device_secret`; the secret is stored only in the OS secure store, the server keeps its hash.

The device key is valid for 30 days. `POST /api/info-desktop-registration/v1/rotate` returns a new key; the old one works for a short time (60 minutes). An expired or revoked key is rejected (401).
