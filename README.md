# Shader Languages Support for OpenIDEA

English | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

GLSL, HLSL and WGSL language support plugin for [OpenIDEA](https://github.com/l0ng-ai/openidea).

## Features

- **File detection**: GLSL extensions such as `.glsl` / `.vert` / `.frag` / `.geom` / `.comp`, HLSL extensions such as `.hlsl` / `.hlsli` / `.fx`, and `.wgsl` / `.wgslinc`
- **Syntax highlighting**: keywords, types, built-in functions, built-in variables, numbers, strings, comments, doc comments and preprocessor directives
- **Structure view and folding**: functions, structs, constants and variables; brace folding, multi-line comment folding and directive-line folding
- **Completion**: language keywords / types / built-in functions, local symbols in the current file, and shader live templates (such as `vmain`, `fmain`, `vsmain`, `psmain`, `vs_main`, `fs_main`, `cbuffer`)
- **Hover**: quick descriptions of keywords, types and built-in functions
- **Go to definition**: jump to symbols in the current file
- **Diagnostics**: unmatched or unclosed parentheses, unterminated block comments and strings
- **File templates**: GLSL vertex / fragment, HLSL vertex / pixel and WGSL shader module
- **Language servers**: optional LSP integration via `glsl_analyzer` (GLSL), `hlsl-lsp` (HLSL) and `wgsl-analyzer` (WGSL); each needs its `process:` permission granted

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

Reload the plugin in OpenIDEA under `Settings › Plugins`.

The whole directory can also be distributed as a plugin package; `dist/plugin.wasm` is produced by `openidea-plugin build`.

## Project structure

```text
ShaderLanguages/
├── plugin.toml              # plugin manifest
├── Cargo.toml               # Rust plugin crate
├── languages/               # language definitions for the three languages
├── src/
│   ├── lib.rs               # plugin entry point and provider registration
│   ├── lexer.rs             # shared lexer
│   ├── lang.rs              # keywords / types / built-ins / live templates
│   └── features.rs          # highlighting, structure, folding, completion and diagnostics
└── templates/               # file templates
```

## Notes

The OpenIDEA plugin API is currently in preview. The plugin itself only uses the `syntax`, `providers`, `hover` and `diagnostics` exports. Language servers are external programs: OpenIDEA asks for a high-risk `process:` permission before starting one, and refusing it keeps all built-in providers working.
