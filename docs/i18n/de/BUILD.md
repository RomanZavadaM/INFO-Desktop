# INFO Desktop — Build und Plattformen

Aktuelle stabile Version: **0.1.10**.

Ziele: Windows 10/11 x64, macOS arm64 und x86_64, Linux x64.

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api` bleibt auf derselben Minor-Version wie das Crate `tauri` (`~2.12`). Die Konsole baut ohne Tauri:

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
