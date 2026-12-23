# INFO Desktop — Build and platforms

Current stable version: **0.1.10**.

Targets: Windows 10/11 x64, macOS arm64 and x86_64, Linux x64.

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api` stays on the same minor version as the `tauri` crate (`~2.12`). The console builds without Tauri:

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
