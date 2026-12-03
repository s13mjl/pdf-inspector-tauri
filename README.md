# pdf-inspector-tauri

> 非官方的 [Firecrawl pdf-inspector](https://github.com/firecrawl/pdf-inspector) Tauri 桌面版。与 Firecrawl 官方无隶属关系；核心解析能力来自上游 MIT 项目。

把 pdf-inspector 的浏览器 WASM 引擎装进一个 Tauri v2 外壳：PDF 在本机解析成结构化 Markdown，文件不上传、不需要 API Key。界面是上游官网 demo 的中文版，并扩展了多文件队列。

[![Release](https://img.shields.io/github/v/release/s13mjl/pdf-inspector-tauri)](https://github.com/s13mjl/pdf-inspector-tauri/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## 它能做什么

- **本地 PDF 分类**：识别 `TextBased` / `Scanned` / `ImageBased` / `Mixed`，给出置信度与需要 OCR 的页码。
- **本地文本提取**：带坐标、字体、阅读顺序的多栏提取，输出标题、列表、表格、代码块、粗斜体与链接。
- **拖进去就用**：支持一次拖入 / 选择多个 PDF，单个文件上限 300 MB，队列切换查看结果。
- **复制结果**：可复制当前文档的 Markdown，或一键复制全部已完成结果。
- **完全本地**：Tauri 侧不暴露任何自定义 command；解析在页面 Web Worker 里调用 WASM 完成，PDF 字节不会离开设备。

## 界面与实现

```
tauri-app/
  frontend/                 静态前端（中文界面 + 本地 WASM demo）
    assets/pdf_inspector_wasm*  预编译 WASM 引擎（来自上游 v1.17.0）
  src-tauri/                Tauri v2 Rust 外壳（无自定义 command）
wasm/                       WASM 绑定源码，便于自行重编引擎
```

前端基于上游 `site/index.html` 汉化改造，WASM 产物来自上游 `wasm/` 在 `1.17.0` 的构建结果，因此本仓库不依赖 npm 构建步骤，拉取后即可编译桌面壳。

## 下载

到 [Releases](https://github.com/s13mjl/pdf-inspector-tauri/releases) 下载对应平台产物。

当前 `v1.17.0` 提供的是 **Windows x86_64 免安装 exe**（未签名）。`tauri.conf.json` 中 `bundle.active` 为 `false`，所以该版本不产出 MSI / NSIS 安装包；如需安装包，见下方构建说明。

## 从源码运行

前置条件：

- Rust 工具链（stable）
- Tauri v2 的系统依赖：Windows 需要 WebView2 Runtime 与 MSVC Build Tools；macOS 需要 Xcode CLT；Linux 需要 `webkit2gtk-4.1` 等，见 [Tauri 官方文档](https://v2.tauri.app/start/prerequisites/)
- 仅重编 WASM 时才需要 `wasm-pack` 与 `wasm32-unknown-unknown` target

运行桌面壳（直接使用已提交的 WASM 资源）：

```bash
# 开发运行
cargo run --manifest-path tauri-app/src-tauri/Cargo.toml

# 发布构建
cargo build --release --manifest-path tauri-app/src-tauri/Cargo.toml
# 产物：tauri-app/src-tauri/target/release/pdf-inspector-app.exe（Windows）
```

生成安装包（可选）：先把 `tauri-app/src-tauri/tauri.conf.json` 里的 `bundle.active` 改为 `true`，安装 Tauri CLI 后执行：

```bash
cargo install tauri-cli --version '^2' --locked
cd tauri-app
cargo tauri build
```

更多细节见 [docs/BUILDING.md](docs/BUILDING.md)。

## 重新编译 WASM 引擎

`wasm/` 下的绑定已改为依赖 crates.io 上发布的 `pdf-inspector = "1.17.0"`，因此可以脱离上游仓库单独构建：

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.0 --locked
wasm-pack build wasm --target web --release
```

把生成物覆盖到 `tauri-app/frontend/assets/` 对应的 `pdf_inspector_wasm*` 文件即可。注意 `--target web` 产物中的 JS 导入路径要与前端保持一致。

## 已知限制

- **不含 OCR**：扫描件 / 纯图片 PDF 只会被标记出来，需要另接 OCR 或视觉模型。
- **未签名**：Windows 首次运行可能触发 SmartScreen 提示。
- **字体联网**：页面通过 Google Fonts 加载 Geist 字体，离线时自动回退到系统字体，不影响解析功能。
- **WASM 单线程**：大文件解析在 Worker 中进行，界面不会卡死，但单个文档仍是串行处理。
- **演示页内容**：首页保留了上游项目的介绍与基准数据，这些数据属于 Firecrawl，详见其仓库；本仓库仅提供桌面壳与本地 demo。

## 版本对应

| 本仓库 | 上游 pdf-inspector | Tauri |
| --- | --- | --- |
| v1.17.0 | v1.17.0 | 2.x |

## License

MIT。核心代码版权归 Firecrawl（见 [LICENSE](LICENSE)）；本仓库的桌面壳与汉化改动同样以 MIT 提供。上游项目：<https://github.com/firecrawl/pdf-inspector>
