# Shader Languages Support for OpenIDEA

[English](README.md) | 简体中文 | [日本語](README.ja.md) | [한국어](README.ko.md)

为 [OpenIDEA](https://github.com/l0ng-ai/openidea) 提供 GLSL、HLSL 和 WGSL 语言支持的插件。

## 功能

- **文件识别**：`.glsl` / `.vert` / `.frag` / `.geom` / `.comp` 等 GLSL 扩展名，`.hlsl` / `.hlsli` / `.fx` 等 HLSL 扩展名，`.wgsl` / `.wgslinc`
- **语法高亮**：关键字、类型、内置函数、内置变量、数字、字符串、注释、文档注释、预处理指令
- **结构视图与折叠**：函数、结构体、常量、变量；花括号折叠、多行注释折叠、指令行折叠
- **代码补全**：语言关键字/类型/内置函数、当前文件的局部符号，以及着色器实时模板（如 `vmain`、`fmain`、`vsmain`、`psmain`、`vs_main`、`fs_main`、`cbuffer`）
- **悬停提示**：关键字、类型、内置函数的快速说明
- **定义跳转**：当前文件内的符号跳转
- **诊断**：括号不匹配、未闭合括号、未闭合块注释和字符串
- **文件模板**：GLSL 顶点/片元、HLSL 顶点/像素、WGSL 着色器模块
- **语言服务器**：可选接入 `glsl_analyzer`（GLSL）、`hlsl-lsp`（HLSL）、`wgsl-analyzer`（WGSL），需在 IDE 中批准对应的 `process:` 权限

## 构建与安装

需要 Rust 工具链，并添加 `wasm32-wasip2` target。

```bash
# 安装插件 CLI（首次）
cargo install --locked --git https://github.com/l0ng-ai/openidea ide-host --bin openidea-plugin

# 运行单元测试（原生目标）
cargo test

# 构建 WASM 组件并校验插件包
openidea-plugin build

# 链接到本地 IDE
openidea-plugin link
```

在 OpenIDEA 的 `Settings › Plugins` 中重载插件。

也可以直接把整个目录作为插件包分发；`dist/plugin.wasm` 由 `openidea-plugin build` 生成。

## 项目结构

```text
ShaderLanguages/
├── plugin.toml              # 插件清单
├── Cargo.toml               # Rust 插件 crate
├── languages/               # 三种语言的 definitions
├── src/
│   ├── lib.rs               # 插件入口与 provider 注册
│   ├── lexer.rs             # 共享词法分析器
│   ├── lang.rs              # 关键字/类型/内置函数/实时模板
│   └── features.rs          # 高亮、结构、折叠、补全、诊断
└── templates/               # 文件模板
```

## 说明

OpenIDEA 插件 API 目前处于 preview 阶段。插件本身仅使用 `syntax`、`providers`、`hover` 和 `diagnostics` 导出。语言服务器是外部程序，IDE 会在启动前请求高风险 `process:` 权限；拒绝授权后，内置功能仍可正常使用。
