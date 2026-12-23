# INFO Desktop — Compilation et plateformes

Version stable actuelle : **0.1.10**.

Cibles : Windows 10/11 x64, macOS arm64 et x86_64, Linux x64.

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api` reste sur la même version mineure que le paquet `tauri` (`~2.12`). La console se compile sans Tauri :

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
