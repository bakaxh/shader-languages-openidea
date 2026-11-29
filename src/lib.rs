//! Shader Languages for OpenIDEA.
//!
//! Provides GLSL, HLSL and WGSL file detection, syntax highlighting,
//! structure view, folding, completion, live templates, hover, definition
//! and diagnostics through OpenIDEA's sandboxed WebAssembly plugin API.

mod features;
mod lang;
mod lexer;

use openidea_plugin::diagnostics::DiagnosticsProvider;
use openidea_plugin::hover::{Hover, HoverProvider};
use openidea_plugin::providers::{CompletionItem, Document, Providers};
use openidea_plugin::syntax::{Fold, Symbol, SyntaxProvider, Token};
use openidea_plugin::{Diagnostic, Location, Position};
use openidea_plugin::{Error, Invocation, Plugin, register_plugin};

#[derive(Default)]
pub struct ShaderLanguages;

impl Plugin for ShaderLanguages {
    fn run_command(
        &mut self,
        id: &str,
        _ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        Err(Error::NotFound(format!("command {id}")))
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
