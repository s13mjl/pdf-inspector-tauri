# WASM 绑定（构建用）

这个目录保存 [pdf-inspector](https://github.com/firecrawl/pdf-inspector) 的 WASM 绑定源码，用于在本仓库内重新生成 `tauri-app/frontend/assets/pdf_inspector_wasm*`。

与上游版本的区别：上游 `wasm/Cargo.toml` 使用 `pdf-inspector = { path = ".." }`，指向同一个仓库中的 Rust 核心；这里改为依赖 crates.io 上发布的 `pdf-inspector = "1.17.0"`，因此本仓库可以独立构建，不必携带整个上游核心源码。

## 重新构建

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.0 --locked
wasm-pack build . --target web --release
```

将 `pkg/` 中的四个 `pdf_inspector_wasm*` 文件复制到 `tauri-app/frontend/assets/` 覆盖同名文件。

## 导出的接口

- `processPdf(bytes, options?)` — 分类 + 提取 + Markdown 转换
- `detectPdf(bytes, options?)` — 只分类
- `classifyPdf(bytes)` — 轻量分类结果
- `extractText(bytes)` — 纯文本
- `version()` — WASM 包版本

前端在 Web Worker 中调用 `processPdf`，使用 `{ profile: "fidelity" }` 选项。

## 说明

- 解析在本地进行，PDF 字节不会上传。
- 构建为单线程 WASM，不需要跨源隔离。
- 纯图片 / 扫描 PDF 只包含需要 OCR 的页码标记，不包含 OCR 引擎。
- 许可证沿用上游 MIT。
