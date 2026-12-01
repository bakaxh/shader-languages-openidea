//! Shader Languages for OpenIDEA.
//!
//! Provides GLSL, HLSL, WGSL and Metal file detection, syntax highlighting,
//! structure view, folding, completion, live templates, hover, definition,
//! diagnostics and an in-IDE language server installer through OpenIDEA's
//! sandboxed WebAssembly plugin API.

mod features;
mod lang;
mod lexer;

use std::io::Read;

use zip::ZipArchive;

use openidea_plugin::diagnostics::DiagnosticsProvider;
use openidea_plugin::hover::{Hover, HoverProvider};
use openidea_plugin::providers::{CompletionItem, Document, Providers};
use openidea_plugin::syntax::{Fold, Symbol, SyntaxProvider, Token};
use openidea_plugin::{Diagnostic, HttpRequest, Location, PickItem, Position};
use openidea_plugin::{Error, Invocation, Plugin, register_plugin};
use openidea_plugin::{NotificationAction, NotificationLevel, StatusItem, host};

const STATUS_ID: &str = "shader-language-server";
const RELEASE_BASE: &str = "https://github.com/antaalt/shader-sense/releases/download/v2.0.0";
const INSTALL_DOCS: &str = "https://github.com/antaalt/shader-sense/tree/main/shader-language-server";

fn install_actions() -> Vec<NotificationAction> {
    vec![
        NotificationAction::new("Retry install", "install-language-server"),
        NotificationAction::new("Copy guide URL", "copy-install-command"),
        NotificationAction::new("Open guide", "open-install-docs"),
    ]
}

fn set_status(text: &str, tooltip: &str, command: &str) {
    host::set_status_item(
        STATUS_ID,
        &StatusItem {
            text: text.to_owned(),
            tooltip: Some(tooltip.to_owned()),
            command: Some(command.to_owned()),
        },
    );
}

fn asset_for(platform: &str) -> Option<(&'static str, &'static str)> {
    match platform {
        "win-x64" => Some((
            "shader-language-server-x86_64-pc-windows-msvc.zip",
            "shader-language-server.exe",
        )),
        "win-arm64" => Some((
            "shader-language-server-aarch64-pc-windows-msvc.zip",
            "shader-language-server.exe",
        )),
        "linux-x64" => Some((
            "shader-language-server-x86_64-unknown-linux-gnu.zip",
            "shader-language-server",
        )),
        _ => None,
    }
}

fn binary_path(exe: &str) -> Result<String, Error> {
    let dir = host::fs::plugin_dir()?;
    Ok(format!("{dir}/{exe}"))
}

/// Whether a binary written through `fs.write_bytes` can actually be started.
///
/// The host writes private plugin files owner-only (`0600`) on Unix, and the
/// plugin API has no chmod, so on Linux the bytes land without an executable
/// bit and the server cannot run. Windows ignores the executable bit.
fn written_binary_is_executable(platform: &str) -> bool {
    !platform.starts_with("linux")
}

fn notify_install_failed(reason: &str) -> Result<(), Error> {
    host::notify_with_actions(
        NotificationLevel::Warning,
        "Shader language server not installed",
        reason,
        &install_actions(),
    )
}

fn install_from_release(platform: &str) -> Result<Option<String>, Error> {
    let Some((asset, exe)) = asset_for(platform) else {
        return Err(Error::Invalid(format!("unknown platform {platform}")));
    };
    let url = format!("{RELEASE_BASE}/{asset}");
    set_status("Shader LS: downloading…", asset, "install-language-server");

    let request = HttpRequest {
        method: "GET".to_owned(),
        url,
        headers: Vec::new(),
        body: None,
        timeout_ms: Some(120_000),
    };
    let response = match host::fetch(&request) {
        Ok(response) => response,
        Err(err) => {
            let reason = err.to_string();
            set_status("Shader LS: failed", &reason, "install-language-server");
            notify_install_failed(&reason)?;
            return Ok(Some(reason));
        }
    };
    if !(200..300).contains(&response.status) {
        let reason = format!("download failed with HTTP {}", response.status);
        set_status("Shader LS: failed", &reason, "install-language-server");
        notify_install_failed(&reason)?;
        return Ok(Some(reason));
    }

    let mut archive = match ZipArchive::new(std::io::Cursor::new(response.body)) {
        Ok(archive) => archive,
        Err(err) => {
            let reason = format!("invalid release archive: {err}");
            set_status("Shader LS: failed", &reason, "install-language-server");
            notify_install_failed(&reason)?;
            return Ok(Some(reason));
        }
    };

    let mut bytes = Vec::new();
    let mut found = false;
    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        if entry.name().ends_with(exe) {
            if let Err(err) = entry.read_to_end(&mut bytes) {
                let reason = format!("failed to read {exe}: {err}");
                set_status("Shader LS: failed", &reason, "install-language-server");
                notify_install_failed(&reason)?;
                return Ok(Some(reason));
            }
            found = true;
            break;
        }
    }
    if !found {
        let reason = format!("{exe} not found in {asset}");
        set_status("Shader LS: failed", &reason, "install-language-server");
        notify_install_failed(&reason)?;
        return Ok(Some(reason));
    }

    let path = match binary_path(exe) {
        Ok(path) => path,
        Err(err) => {
            let reason = err.to_string();
            set_status("Shader LS: failed", &reason, "install-language-server");
            notify_install_failed(&reason)?;
            return Ok(Some(reason));
        }
    };
    if let Err(err) = host::fs::write_bytes(&path, &bytes) {
        let reason = err.to_string();
        set_status("Shader LS: failed", &reason, "install-language-server");
        notify_install_failed(&reason)?;
        return Ok(Some(reason));
    }

    if !written_binary_is_executable(platform) {
        // The download succeeded but the host cannot give it an executable bit,
        // so the IDE cannot start it. Say so instead of reporting "installed".
        let reason = format!(
            "Downloaded {exe} to:\n{path}\n\nOn Linux the plugin API can only write files owner-only (0600) with no executable bit, so this copy cannot be started. Move it somewhere you can run it:\n  install -m 755 \"{path}\" ~/.cargo/bin/{exe}\n\nThen set ~/.cargo/bin/{exe} as the executable for the shader-language-server entries under Settings › Languages & Frameworks › Language Servers."
        );
        set_status("Shader LS: manual step needed", &reason, "install-language-server");
        let _ = host::notify_with_actions(
            NotificationLevel::Warning,
            "Shader language server downloaded but not executable",
            &reason,
            &[
                NotificationAction::new("Copy guide URL", "copy-install-command"),
                NotificationAction::new("Open guide", "open-install-docs"),
            ],
        );
        return Ok(Some(reason));
    }

    set_status(
        "Shader LS: installed",
        &path,
        "check-language-server",
    );
    let _ = host::notify_with_actions(
        NotificationLevel::Info,
        "Shader language server installed",
        &format!("Downloaded {exe} to:\n{path}\n\nSet the Executable for shader-language-server-glsl / -hlsl / -wgsl under Settings › Languages & Frameworks › Language Servers, grant process:shader-language-server, then pick a server in each language's picker."),
        &[],
    );
    Ok(Some(path))
}

fn install_language_server() -> Result<Option<String>, Error> {
    let items = vec![
        PickItem::new("win-x64", "Windows x64").description("x86_64-pc-windows-msvc"),
        PickItem::new("win-arm64", "Windows ARM64").description("aarch64-pc-windows-msvc"),
        PickItem::new("linux-x64", "Linux x64").description(
            "x86_64-unknown-linux-gnu — downloads into the plugin directory, which cannot hold an executable; you then move it with `install -m 755`",
        ),
    ];
    let Some(platform) = host::pick("Select shader-language-server build", &items)? else {
        return Ok(None);
    };
    install_from_release(&platform)
}

fn check_language_server() -> Result<Option<String>, Error> {
    let args = vec!["--version".to_owned()];
    let mut last_reason = None;

    for exe in ["shader-language-server.exe", "shader-language-server"] {
        let path = binary_path(exe)?;
        match host::run_process(&path, &args, None) {
            Ok(output) if output.status == Some(0) => {
                let version = output.stdout.trim().lines().next().unwrap_or("available").to_owned();
                set_status("Shader LS: ready", &version, "check-language-server");
                host::notify(
                    NotificationLevel::Info,
                    "Shader language server",
                    &format!("Downloaded binary works: {version}. Set it as the executable for the shader-language-server entries in Language Servers settings if the IDE has not started them."),
                );
                return Ok(Some(version));
            }
            Ok(output) => {
                last_reason = Some(format!("{exe} exited with {:?}", output.status));
            }
            Err(err) => {
                last_reason = Some(err.to_string());
            }
        }
    }

    let reason = last_reason.unwrap_or_else(|| "no downloaded binary found".to_owned());
    set_status("Shader LS: unavailable", &reason, "check-language-server");
    let _ = host::notify_with_actions(
        NotificationLevel::Warning,
        "Shader language server not available",
        &format!("{reason}\n\nGrant process:shader-language-server in Settings › Plugins, then retry."),
        &install_actions(),
    );
    Ok(Some(reason))
}

#[derive(Default)]
pub struct ShaderLanguages;

impl Plugin for ShaderLanguages {
    fn run_command(
        &mut self,
        id: &str,
        _ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        match id {
            "install-language-server" => install_language_server(),
            "copy-install-command" => {
                host::copy_to_clipboard(INSTALL_DOCS)?;
                host::notify(
                    NotificationLevel::Info,
                    "Shader Languages",
                    "Install guide URL copied to clipboard.",
                );
                Ok(Some(INSTALL_DOCS.to_owned()))
            }
            "open-install-docs" => {
                host::open_url(INSTALL_DOCS)?;
                Ok(Some(INSTALL_DOCS.to_owned()))
            }
            "check-language-server" => check_language_server(),
            _ => Err(Error::NotFound(format!("command {id}"))),
        }
    }
}

impl SyntaxProvider for ShaderLanguages {
    fn highlights(&mut self, language: &str, text: &str) -> Vec<Token> {
        features::highlights(language, text)
    }

    fn outline(&mut self, language: &str, text: &str) -> Vec<Symbol> {
        features::outline(language, text)
    }

    fn folding(&mut self, language: &str, text: &str) -> Vec<Fold> {
        features::folding(language, text)
    }
}

impl Providers for ShaderLanguages {
    fn completion(
        &mut self,
        doc: &Document,
        at: Position,
        _trigger: Option<&str>,
    ) -> Vec<CompletionItem> {
        let offset = features::utf16_offset(&doc.text, at);
        let prefix = features::word_at(&doc.text, offset);
        features::completion(&doc.language, &doc.text, &prefix)
    }

    fn definition(&mut self, doc: &Document, at: Position) -> Vec<Location> {
        let offset = features::utf16_offset(&doc.text, at);
        let word = features::word_at(&doc.text, offset);
        features::definition(&doc.language, &doc.text, &doc.path, &word)
    }
}

impl HoverProvider for ShaderLanguages {
    fn hover(&mut self, doc: &Document, at: Position) -> Option<Hover> {
        let offset = features::utf16_offset(&doc.text, at);
        let word = features::word_at(&doc.text, offset);
        if word.is_empty() {
            return None;
        }
        features::hover(&doc.language, &word).map(Hover::new)
    }
}

impl DiagnosticsProvider for ShaderLanguages {
    fn diagnostics(&mut self, doc: &Document) -> Vec<Diagnostic> {
        features::diagnostics(&doc.language, &doc.text)
    }
}

register_plugin!(ShaderLanguages, syntax, providers, hover, diagnostics);

#[cfg(test)]
mod tests {
    use super::*;

    /// The host writes private plugin files `0600` on Unix with no way to set
    /// an executable bit, so a Linux download must never be reported as ready.
    #[test]
    fn linux_download_is_not_executable() {
        assert!(!written_binary_is_executable("linux-x64"));
    }

    #[test]
    fn windows_download_is_executable() {
        assert!(written_binary_is_executable("win-x64"));
        assert!(written_binary_is_executable("win-arm64"));
    }

    /// Every offered platform must map to a release asset and a binary name.
    #[test]
    fn offered_platforms_have_assets() {
        for platform in ["win-x64", "win-arm64", "linux-x64"] {
            let (asset, exe) = asset_for(platform).expect("platform has an asset");
            assert!(asset.ends_with(".zip"), "{platform} asset is a zip");
            assert!(!exe.is_empty(), "{platform} names a binary");
        }
    }
}
