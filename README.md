# Shader Languages Support for OpenIDEA

English | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

GLSL, HLSL, WGSL and Metal language support plugin for [OpenIDEA](https://github.com/l0ng-ai/openidea).

## Features

- **File detection**: GLSL extensions such as `.glsl` / `.vert` / `.frag` / `.geom` / `.comp`, HLSL extensions such as `.hlsl` / `.hlsli` / `.fx`, `.wgsl` / `.wgslinc`, and Metal `.metal` / `.msl`
- **Syntax highlighting**: keywords, types, built-in functions, built-in variables, numbers, strings, comments, doc comments and preprocessor directives
- **Structure view and folding**: functions, structs, constants and variables; brace folding, multi-line comment folding and directive-line folding
- **Completion**: language keywords / types / built-in functions, local symbols in the current file, and shader live templates (such as `vmain`, `fmain`, `vsmain`, `psmain`, `vs_main`, `fs_main`, `cbuffer`)
- **Hover**: quick descriptions of keywords, types and built-in functions
- **Go to definition**: jump to symbols in the current file
- **Diagnostics**: unmatched or unclosed parentheses, unterminated block comments and strings
- **File templates**: GLSL vertex / fragment, HLSL vertex / pixel, WGSL shader module and Metal compute shader
- **File icons**: SVG icons for GLSL, HLSL, WGSL and Metal source files
- **Language servers**: a dedicated server per language with OpenIDEA's native switcher; `shader-language-server` can be installed from inside OpenIDEA and stays available as the fallback for GLSL, HLSL and WGSL

## Build and install

Requires a Rust toolchain with the `wasm32-wasip2` target installed.

```bash
# Install the plugin CLI (first time only)
cargo install --locked --git https://github.com/l0ng-ai/openidea ide-host --bin openidea-plugin

# Run unit tests on the native target
cargo test

# Build the WASM component and validate the plugin package
openidea-plugin build

# Link to the local IDE
openidea-plugin link
```

### One-click language server install

```powershell
./scripts/install-language-server.ps1
```

```bash
bash scripts/install-language-server.sh
```

The scripts download a prebuilt `shader-language-server` 2.0.0 binary from GitHub Releases and place it on `PATH`; no Rust toolchain is needed.

Inside OpenIDEA, run **Shader Languages: Install Language Server** from Search Everywhere. Pick your platform; on Windows the plugin downloads the matching prebuilt binary into its private directory, makes it runnable, and shows the absolute path. Set that path as the executable for `shader-language-server-glsl`, `shader-language-server-hlsl` and `shader-language-server-wgsl` under **Settings › Languages & Frameworks › Language Servers**, grant `process:shader-language-server`, and reload plugins. A notification offers **Retry install**, **Copy guide URL** and **Open guide** on failure.

On Linux, the plugin API can only write files owner-only (`0600`) and offers no way to set an executable bit, so an in-IDE download cannot be started. The command still fetches the binary and tells you where it is, but it reports **manual step needed** rather than claiming success. Move it and finish the setup:

```bash
install -m 755 "<path shown in the notification>" ~/.cargo/bin/shader-language-server
```

Then set `~/.cargo/bin/shader-language-server` as the executable in the same settings page. Using `scripts/install-language-server.sh` instead does the download, `chmod` and `--version` check in one step.

Reload the plugin in OpenIDEA under `Settings › Plugins`.

## Language servers and switching

Each language lists a dedicated server first and a `shader-language-server` fallback second:

| Language | Preferred server | Fallback |
| --- | --- | --- |
| GLSL | `glsl_analyzer` | `shader-language-server-glsl` |
| HLSL | `hlsl-lsp` | `shader-language-server-hlsl` |
| WGSL | `wgsl-analyzer` | `shader-language-server-wgsl` |
| Metal | `metal-analyzer` | `metal-lsp` |

The first installed server runs automatically. To choose explicitly, open **Settings › Languages & Frameworks › Language Servers**; each group has one picker with **Automatic**, a specific server, or **None**. Every server command needs its `process:` permission granted. Install hints in the language definitions link to the release pages for the preferred servers.

The GLSL fallback passes `--config '{"glsl":{"targetClient":"OpenGL450"}}'` to `shader-language-server`. Without it the server defaults to Vulkan semantics and reports `'non-opaque uniforms outside a block'` on ordinary uniforms such as those in the bundled `.vert` template. Switch `targetClient` to a Vulkan value in the server's startup arguments if you target Vulkan.

The whole directory can also be distributed as a plugin package; `dist/plugin.wasm` is produced by `openidea-plugin build`.

## Project structure

```text
ShaderLanguages/
├── plugin.toml              # plugin manifest
├── Cargo.toml               # Rust plugin crate
├── languages/               # language definitions for the four languages
├── src/
│   ├── lib.rs               # plugin entry point and provider registration
│   ├── lexer.rs             # shared lexer
│   ├── lang.rs              # keywords / types / built-ins / live templates
│   └── features.rs          # highlighting, structure, folding, completion and diagnostics
├── templates/               # file templates
└── scripts/                 # one-click language server installers
```

## Notes

The OpenIDEA plugin API is currently in preview. The plugin itself only uses the `syntax`, `providers`, `hover` and `diagnostics` exports. Language servers are external programs: OpenIDEA asks for a high-risk `process:` permission before starting one, and refusing it keeps all built-in providers working.
