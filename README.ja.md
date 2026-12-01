# OpenIDEA 向け Shader Languages サポート

[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 | [한국어](README.ko.md)

[OpenIDEA](https://github.com/l0ng-ai/openidea) に GLSL、HLSL、WGSL、Metal の言語サポートを提供するプラグインです。

## 機能

- **ファイル認識**：`.glsl` / `.vert` / `.frag` / `.geom` / `.comp` などの GLSL 拡張子、`.hlsl` / `.hlsli` / `.fx` などの HLSL 拡張子、`.wgsl` / `.wgslinc`、Metal の `.metal` / `.msl`
- **構文ハイライト**：キーワード、型、組み込み関数、組み込み変数、数値、文字列、コメント、ドキュメントコメント、プリプロセッサ指令
- **構造ビューと折りたたみ**：関数、構造体、定数、変数。波括弧、複数行コメント、ディレクティブ行の折りたたみ
- **コード補完**：言語のキーワード / 型 / 組み込み関数、現在のファイル内のローカルシンボル、シェーダーのライブテンプレート（`vmain`、`fmain`、`vsmain`、`psmain`、`vs_main`、`fs_main`、`cbuffer` など）
- **ホバー表示**：キーワード、型、組み込み関数の簡単な説明
- **定義へジャンプ**：現在のファイル内のシンボルへ移動
- **診断**：括弧の不一致、閉じられていない括弧、閉じられていないブロックコメントと文字列
- **ファイルテンプレート**：GLSL 頂点 / フラグメント、HLSL 頂点 / ピクセル、WGSL シェーダーモジュール、Metal コンピュートシェーダー
- **ファイルアイコン**：GLSL / HLSL / WGSL / Metal のソースファイルに SVG アイコンを表示
- **言語サーバー**：言語ごとに専用サーバーを搭載し、OpenIDEA 標準の切り替えに対応。`shader-language-server` は IDE 内からインストールでき、GLSL / HLSL / WGSL のフォールバックとして利用可能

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

### 言語サーバーのワンクリックインストール

```powershell
./scripts/install-language-server.ps1
```

```bash
bash scripts/install-language-server.sh
```

スクリプトは GitHub Releases から `shader-language-server` 2.0.0 のビルド済みバイナリをダウンロードし、`PATH` に配置します。Rust ツールチェーンは不要です。

OpenIDEA 内では Search Everywhere から **Shader Languages: Install Language Server** を実行し、プラットフォームを選択します。Windows ではプラグインがバイナリを専用ディレクトリにダウンロードし、実行可能にして絶対パスを表示します。**Settings › Languages & Frameworks › Language Servers** の `shader-language-server-glsl` / `-hlsl` / `-wgsl` の実行ファイルにそのパスを設定し、`process:shader-language-server` を許可してプラグインをリロードしてください。失敗時は通知に **再試行**、**URLをコピー**、**ガイドを開く** が表示されます。

Linux では、プラグイン API は所有者のみ（`0600`）でしかファイルを書き込めず、実行ビットを設定する方法も提供されないため、IDE 内でダウンロードしたバイナリは起動できません。コマンドはバイナリを取得して場所を通知しますが、インストール成功とは報告せず **手動での手順が必要** と表示します。移動して設定を完了してください。

```bash
install -m 755 "<通知に表示されたパス>" ~/.cargo/bin/shader-language-server
```

その後、同じ設定ページで `~/.cargo/bin/shader-language-server` を実行ファイルに指定します。`scripts/install-language-server.sh` を使えば、ダウンロード・`chmod`・`--version` 確認を一度に行えます。

OpenIDEA の `Settings › Plugins` でプラグインをリロードしてください。

## 言語サーバーと切り替え

各言語は専用サーバーを優先し、未インストールの場合は `shader-language-server` にフォールバックします。

| 言語 | 優先 | フォールバック |
| --- | --- | --- |
| GLSL | `glsl_analyzer` | `shader-language-server-glsl` |
| HLSL | `hlsl-lsp` | `shader-language-server-hlsl` |
| WGSL | `wgsl-analyzer` | `shader-language-server-wgsl` |
| Metal | `metal-analyzer` | `metal-lsp` |

**Settings › Languages & Frameworks › Language Servers** では、各グループに **Automatic** / 特定サーバー / **None** のセレクターがあります。GLSL のフォールバックは `--config '{"glsl":{"targetClient":"OpenGL450"}}'` を渡すため、Vulkan 既定の `'non-opaque uniforms outside a block'` エラーは発生しません。Vulkan 向け場合は起動引数の `targetClient` を変更してください。

ディレクトリ全体をプラグインパッケージとして配布することもできます。`dist/plugin.wasm` は `openidea-plugin build` で生成されます。

## プロジェクト構成

```text
ShaderLanguages/
├── plugin.toml              # プラグインマニフェスト
├── Cargo.toml               # Rust プラグイン crate
├── languages/               # 4 言語の definitions
├── src/
│   ├── lib.rs               # プラグインのエントリーポイントと provider 登録
│   ├── lexer.rs             # 共通字句解析器
│   ├── lang.rs              # キーワード / 型 / 組み込み関数 / ライブテンプレート
│   └── features.rs          # ハイライト、構造、折りたたみ、補完、診断
├── templates/               # ファイルテンプレート
└── scripts/                 # 言語サーバーインストールスクリプト
```

## 注意

OpenIDEA のプラグイン API は現在 preview 段階です。プラグイン本体は `syntax`、`providers`、`hover`、`diagnostics` のエクスポートのみを使用します。言語サーバーは外部プログラムのため、起動前に高リスクの `process:` 権限が求められます。拒否しても組み込み機能はそのまま利用できます。
