# INFO Desktop — ビルドと対応環境

現在の安定版： **0.1.10**.

対応：Windows 10/11 x64、macOS arm64 と x86_64、Linux x64。

```bash
npm install
npm run check
npm run test:protocol
npm run build
npm run tauri build
```

`@tauri-apps/api` は `tauri` クレートと同じマイナー版（`~2.12`）に固定します。コンソールは Tauri なしでビルドできます：

```bash
cd src-tauri
cargo build --release -p info-desktop-cli
cargo test --workspace --lib
```
