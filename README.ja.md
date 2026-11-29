# OpenIDEA 向け Shader Languages サポート

[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 | [한국어](README.ko.md)

[OpenIDEA](https://github.com/l0ng-ai/openidea) に GLSL、HLSL、WGSL の言語サポートを提供するプラグインです。

## 機能

- **ファイル認識**：`.glsl` / `.vert` / `.frag` / `.geom` / `.comp` などの GLSL 拡張子、`.hlsl` / `.hlsli` / `.fx` などの HLSL 拡張子、`.wgsl` / `.wgslinc`
- **構文ハイライト**：キーワード、型、組み込み関数、組み込み変数、数値、文字列、コメント、ドキュメントコメント、プリプロセッサ指令
- **構造ビューと折りたたみ**：関数、構造体、定数、変数。波括弧、複数行コメント、ディレクティブ行の折りたたみ
- **コード補完**：言語のキーワード / 型 / 組み込み関数、現在のファイル内のローカルシンボル、シェーダーのライブテンプレート（`vmain`、`fmain`、`vsmain`、`psmain`、`vs_main`、`fs_main`、`cbuffer` など）
- **ホバー表示**：キーワード、型、組み込み関数の簡単な説明
- **定義へジャンプ**：現在のファイル内のシンボルへ移動
- **診断**：括弧の不一致、閉じられていない括弧、閉じられていないブロックコメントと文字列
- **ファイルテンプレート**：GLSL 頂点 / フラグメント、HLSL 頂点 / ピクセル、WGSL シェーダーモジュール
- **言語サーバー**：`glsl_analyzer`（GLSL）、`hlsl-lsp`（HLSL）、`wgsl-analyzer`（WGSL）の任意接続。起動には対応する `process:` 権限の許可が必要

## ビルドとインストール

Rust ツールチェーンと `wasm32-wasip2` ターゲットが必要です。

```bash
# プラグイン CLI をインストール（初回のみ）
cargo install --locked --git https://github.com/l0ng-ai/openidea ide-host --bin openidea-plugin

# ネイティブターゲットで単体テストを実行
cargo test

# WASM コンポーネントをビルドし、プラグインパッケージを検証
openidea-plugin build

# ローカル IDE にリンク
openidea-plugin link
```

OpenIDEA の `Settings › Plugins` でプラグインをリロードしてください。

ディレクトリ全体をプラグインパッケージとして配布することもできます。`dist/plugin.wasm` は `openidea-plugin build` で生成されます。

## プロジェクト構成

```text
ShaderLanguages/
├── plugin.toml              # プラグインマニフェスト
├── Cargo.toml               # Rust プラグイン crate
├── languages/               # 3 言語の definitions
├── src/
│   ├── lib.rs               # プラグインのエントリーポイントと provider 登録
│   ├── lexer.rs             # 共通字句解析器
│   ├── lang.rs              # キーワード / 型 / 組み込み関数 / ライブテンプレート
│   └── features.rs          # ハイライト、構造、折りたたみ、補完、診断
└── templates/               # ファイルテンプレート
```

## 注意

OpenIDEA のプラグイン API は現在 preview 段階です。プラグイン本体は `syntax`、`providers`、`hover`、`diagnostics` のエクスポートのみを使用します。言語サーバーは外部プログラムのため、起動前に高リスクの `process:` 権限が求められます。拒否しても組み込み機能はそのまま利用できます。
