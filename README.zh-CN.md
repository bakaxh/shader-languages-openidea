# Shader Languages Support for OpenIDEA

[English](README.md) | 简体中文 | [日本語](README.ja.md) | [한국어](README.ko.md)

为 [OpenIDEA](https://github.com/l0ng-ai/openidea) 提供 GLSL、HLSL、WGSL 和 Metal 语言支持的插件。

## 功能

- **文件识别**：`.glsl` / `.vert` / `.frag` / `.geom` / `.comp` 等 GLSL 扩展名，`.hlsl` / `.hlsli` / `.fx` 等 HLSL 扩展名，`.wgsl` / `.wgslinc`，Metal `.metal` / `.msl`
- **语法高亮**：关键字、类型、内置函数、内置变量、数字、字符串、注释、文档注释、预处理指令
- **结构视图与折叠**：函数、结构体、常量、变量；花括号折叠、多行注释折叠、指令行折叠
- **代码补全**：语言关键字/类型/内置函数、当前文件的局部符号，以及着色器实时模板（如 `vmain`、`fmain`、`vsmain`、`psmain`、`vs_main`、`fs_main`、`cbuffer`）
- **悬停提示**：关键字、类型、内置函数的快速说明
- **定义跳转**：当前文件内的符号跳转
- **诊断**：括号不匹配、未闭合括号、未闭合块注释和字符串
- **文件模板**：GLSL 顶点/片元、HLSL 顶点/像素、WGSL 着色器模块、Metal 计算着色器
- **文件图标**：GLSL、HLSL、WGSL、Metal 源文件使用对应的 SVG 图标
- **语言服务器**：每种语言都有专用服务器和 OpenIDEA 原生切换器；`shader-language-server` 可在 IDE 内安装，作为 GLSL/HLSL/WGSL 的备选服务器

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

### 一键安装语言服务器

```powershell
./scripts/install-language-server.ps1
```

```bash
bash scripts/install-language-server.sh
```

脚本会从 GitHub Releases 下载 `shader-language-server` 2.0.0 预编译二进制并放到 `PATH` 中，无需 Rust 工具链。

在 OpenIDEA 内可通过 Search Everywhere 执行 **Shader Languages: Install Language Server**。选择平台后，Windows 上插件会下载对应预编译二进制到私有目录、使其可运行并显示绝对路径；请将该路径填入 **Settings › Languages & Frameworks › Language Servers** 中 `shader-language-server-glsl`、`-hlsl`、`-wgsl` 三项的可执行文件项，批准 `process:shader-language-server` 权限并重载插件。失败时通知栏提供 **重试安装**、**复制说明链接**、**打开说明** 三个按钮。

在 Linux 上，插件 API 只能以仅所有者可读写（`0600`）的方式写文件，且无法设置可执行位，因此在 IDE 内下载的二进制无法直接启动。命令仍会下载该二进制并告知其位置，但状态显示为 **需要手动步骤**，而不是报告安装成功。请移动它并完成配置：

```bash
install -m 755 "<通知中显示的路径>" ~/.cargo/bin/shader-language-server
```

随后在同一设置页将 `~/.cargo/bin/shader-language-server` 设为可执行文件。若改用 `scripts/install-language-server.sh`，则会一步完成下载、`chmod` 与 `--version` 校验。

在 OpenIDEA 的 `Settings › Plugins` 中重载插件。

## 语言服务器与切换

每种语言优先使用专用服务器，未安装时回退到 `shader-language-server`：

| 语言 | 首选服务器 | 备选 |
| --- | --- | --- |
| GLSL | `glsl_analyzer` | `shader-language-server-glsl` |
| HLSL | `hlsl-lsp` | `shader-language-server-hlsl` |
| WGSL | `wgsl-analyzer` | `shader-language-server-wgsl` |
| Metal | `metal-analyzer` | `metal-lsp` |

默认自动选择第一个可用的服务器。如需指定，打开 **Settings › Languages & Frameworks › Language Servers**，每个语言服务器组都有一个选择器：**Automatic**、具体服务器或 **None**。启动每个服务器都需要授予相应的 `process:` 权限，语言定义中的 `install-hint` 提供了首选服务器的下载地址。

GLSL 的备选服务器使用 `--config '{"glsl":{"targetClient":"OpenGL450"}}'`。不加此参数时 `shader-language-server` 默认按 Vulkan 规则检查，会在普通 uniform（包括内置 `.vert` 模板中的 uniform）上报告 `'non-opaque uniforms outside a block'`；面向 Vulkan 时可在启动参数中把 `targetClient` 改为 Vulkan 值。

也可以直接把整个目录作为插件包分发；`dist/plugin.wasm` 由 `openidea-plugin build` 生成。

## 项目结构

```text
ShaderLanguages/
├── plugin.toml              # 插件清单
├── Cargo.toml               # Rust 插件 crate
├── languages/               # 四种语言的 definitions
├── src/
│   ├── lib.rs               # 插件入口与 provider 注册
│   ├── lexer.rs             # 共享词法分析器
│   ├── lang.rs              # 关键字/类型/内置函数/实时模板
│   └── features.rs          # 高亮、结构、折叠、补全、诊断
├── templates/               # 文件模板
└── scripts/                 # 语言服务器一键安装脚本
```

## 说明

OpenIDEA 插件 API 目前处于 preview 阶段。插件本身仅使用 `syntax`、`providers`、`hover` 和 `diagnostics` 导出。语言服务器是外部程序，IDE 会在启动前请求高风险 `process:` 权限；拒绝授权后，内置功能仍可正常使用。
