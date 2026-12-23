# INFO Desktop — 빌드와 플랫폼

현재 안정 버전: **0.1.10**.

대상: Windows 10/11 x64, macOS arm64 및 x86_64, Linux x64.

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api`는 `tauri` 크레이트와 같은 마이너 버전(`~2.12`)을 유지합니다. 콘솔은 Tauri 없이 빌드됩니다:

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
