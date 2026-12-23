# INFO Desktop — Compilación y plataformas

Versión estable actual: **0.1.10**.

Plataformas: Windows 10/11 x64, macOS arm64 y x86_64, Linux x64.

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api` se mantiene en la misma versión menor que el paquete `tauri` (`~2.12`). La consola se compila sin Tauri:

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
