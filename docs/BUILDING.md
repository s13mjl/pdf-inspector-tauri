# 构建说明

## 目录约定

- `tauri-app/frontend/`：纯静态前端，无需 npm。里面的 `pdf_inspector_wasm*` 是预编译产物，已提交进仓库。
- `tauri-app/src-tauri/`：Tauri v2 的 Rust 侧。`tauri.conf.json` 的 `frontendDist` 指向 `../frontend`。
- `wasm/`：WASM 绑定源码，仅在你希望重编解析引擎时才需要。

## 只构建桌面壳

```bash
cargo build --release --manifest-path tauri-app/src-tauri/Cargo.toml
```

Windows 产物位于 `tauri-app/src-tauri/target/release/pdf-inspector-app.exe`。该 exe 是 Tauri 外壳 + 内嵌前端，运行时仍依赖系统 WebView2（Windows 11 通常已内置）。

开发模式：

```bash
cargo run --manifest-path tauri-app/src-tauri/Cargo.toml
```

## 构建安装包

默认 `bundle.active = false`，只产出可执行文件。如需 MSI / NSIS：

1. 将 `tauri-app/src-tauri/tauri.conf.json` 中 `bundle.active` 改为 `true`。
2. 根据目标平台安装 Tauri 打包依赖（Windows 需要 WiX Toolset v3）。
3. 执行：

```bash
cargo install tauri-cli --version '^2' --locked
cd tauri-app
cargo tauri build
```

产物在 `tauri-app/src-tauri/target/release/bundle/`。

## 重编 WASM 引擎

`wasm/Cargo.toml` 依赖 crates.io 上的 `pdf-inspector 1.17.0`，不再依赖上游仓库的本地路径：

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.0 --locked
wasm-pack build wasm --target web --release
```

生成的 `wasm/pkg/` 里包含：

- `pdf_inspector_wasm.js`
- `pdf_inspector_wasm.d.ts`
- `pdf_inspector_wasm_bg.wasm`
- `pdf_inspector_wasm_bg.wasm.d.ts`

把它们复制到 `tauri-app/frontend/assets/` 覆盖同名文件，再重新构建桌面壳。

> 前端通过 `new URL("assets/pdf_inspector_wasm.js", window.location.href)` 加载模块，并在 Blob Worker 中 `import` 它。更换 wasm-pack 版本或 `--target` 时请确认生成的 JS 仍符合 ES module 用法。

## 常见问题

- **`cargo tauri` 找不到命令**：需要 `cargo install tauri-cli --version '^2' --locked`，且命令要在含 `src-tauri/` 的目录（即 `tauri-app/`）下执行。
- **Windows 启动报 WebView2 缺失**：安装 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。
- **打包时图标报错**：`tauri-app/src-tauri/icons/icon.ico` 已提供；换图标需同时满足 Tauri 对各平台尺寸/格式的要求。
