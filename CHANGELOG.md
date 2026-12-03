# Changelog

## v1.17.0

首个公开发布版本。

- 新增 Tauri v2 桌面壳，内嵌 pdf-inspector WASM 引擎 v1.17.0。
- 前端汉化上游官网 demo，并支持多 PDF 拖拽 / 选择、队列切换、复制单个或全部 Markdown 结果。
- 解析完全在本机 Web Worker 中完成，不暴露 Tauri 自定义 command，不上传文件。
- 提供 Windows x86_64 免安装 exe；安装包打包默认关闭。
