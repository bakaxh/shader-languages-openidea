//! Hand-written lexer shared by GLSL, HLSL and WGSL.
//!
//! Offsets are UTF-8 byte offsets into the source. The lexer is intentionally
//! language-agnostic: keyword classification happens in `lang.rs`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ident,
    Number,
    Str,
    Comment,
    DocComment,
    Macro,
    Op,
    Punct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lexeme {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

impl Lexeme {
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }

    pub fn is_trivia(&self) -> bool {
        matches!(self.kind, Kind::Comment | Kind::DocComment)
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn string_end(bytes: &[u8], open: usize) -> usize {
    let quote = bytes[open];
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'\n' => return i,
            c if c == quote => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

fn number_end(bytes: &[u8], mut i: usize) -> usize {
    if bytes[i..].starts_with(b"0x") || bytes[i..].starts_with(b"0X") {
        i += 2;
        while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
            i += 1;
        }
        // Hex floats (WGSL): 0x1.8p+2
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                i += 1;
            }
        }
        if i < bytes.len() && (bytes[i] == b'p' || bytes[i] == b'P') {
            i += 1;
            if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
        return i;
    }
    if bytes[i..].starts_with(b"0b") || bytes[i..].starts_with(b"0B") {
        i += 2;
        while i < bytes.len() && (bytes[i] == b'0' || bytes[i] == b'1' || bytes[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        i += 1;
    }
    if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_digit() {
            i = j;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    // Numeric suffixes: f, F, h, H, l, L, u, U, lf, hf.
    if i < bytes.len() && matches!(bytes[i], b'f' | b'F' | b'h' | b'H' | b'l' | b'L' | b'u' | b'U') {
        i += 1;
    }
    i
}

/// Skip a `/* ... */` comment, allowing nesting (WGSL permits it).
fn block_comment_end(bytes: &[u8], open: usize) -> usize {
    let mut i = open + 2;
    let mut depth = 1usize;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else if bytes[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    bytes.len()
}

/// A preprocessor directive runs to the end of the line, including continuation.
fn macro_end(bytes: &[u8], open: usize) -> usize {
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                let mut j = i - 1;
                while j > open && (bytes[j] == b'\r' || bytes[j] == b' ' || bytes[j] == b'\t') {
                    j -= 1;
                }
                if bytes[j] == b'\\' {
                    i += 1;
                    continue;
                }
                return i;
            }
            _ => i += 1,
        }
    }
    bytes.len()
}

pub fn lex(text: &str) -> Vec<Lexeme> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut at_line_start = true;

    while i < bytes.len() {
        let b = bytes[i];
        let start = i;

        if b.is_ascii_whitespace() {
            if b == b'\n' {
                at_line_start = true;
            }
            i += 1;
            continue;
        }

        let kind = if bytes[i..].starts_with(b"//") {
            let end = text[i..].find('\n').map_or(bytes.len(), |n| i + n);
            let doc = bytes[i..].starts_with(b"///") && !bytes[i..].starts_with(b"////");
            i = end;
            if doc {
                Kind::DocComment
            } else {
                Kind::Comment
            }
        } else if bytes[i..].starts_with(b"/*") {
            i = block_comment_end(bytes, i);
            if bytes[start..].starts_with(b"/**") && !bytes[start..].starts_with(b"/**/") {
                Kind::DocComment
            } else {
                Kind::Comment
            }
        } else if b == b'#' && at_line_start {
            i = macro_end(bytes, i);
            Kind::Macro
        } else if b == b'"' || b == b'\'' {
            i = string_end(bytes, i);
            Kind::Str
        } else if b.is_ascii_digit() {
            i = number_end(bytes, i);
            Kind::Number
        } else if is_ident_start(b) {
            i += 1;
            while i < bytes.len() && is_ident(bytes[i]) {
                i += 1;
            }
            Kind::Ident
        } else if b";:,.".contains(&b) {
            i += 1;
            Kind::Punct
        } else if b"(){}[]".contains(&b) {
            i += 1;
            Kind::Punct
        } else if b"+-*/%=!<>&|^~?@".contains(&b) {
            while i < bytes.len() && b"+-*/%=!<>&|^~?@".contains(&bytes[i]) {
                if bytes[i..].starts_with(b"//") || bytes[i..].starts_with(b"/*") {
                    break;
                }
                i += 1;
            }
            Kind::Op
        } else {
            // Unknown byte (often part of a non-ASCII identifier): skip the char.
            i += text[i..].chars().next().map_or(1, char::len_utf8);
            at_line_start = false;
            continue;
        };

        out.push(Lexeme { kind, start, end: i });
        at_line_start = false;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_all_token_kinds() {
        let src = "#version 450\nuniform vec3 uLight; // hi\n/// doc\n/* multi\nline */\nvec2 v = vec2(0.5f, 0x1p2);\n";
        let tokens = lex(src);
        assert!(tokens.iter().any(|t| t.kind == Kind::Macro && t.text(src).contains("#version")));
        assert!(tokens.iter().any(|t| t.kind == Kind::Comment && t.text(src) == "// hi"));
        assert!(tokens.iter().any(|t| t.kind == Kind::DocComment && t.text(src) == "/// doc"));
        assert!(tokens.iter().any(|t| t.kind == Kind::Comment && t.text(src).contains("multi")));
        assert!(tokens.iter().any(|t| t.kind == Kind::Number && t.text(src) == "0.5f"));
        assert!(tokens.iter().any(|t| t.kind == Kind::Number && t.text(src) == "0x1p2"));
    }

    #[test]
    fn survives_unterminated_input() {
        for src in ["\"abc", "/* open", "0x", "a.", "#include", "///", "'x", "🙂"] {
            let _ = lex(src);
        }
    }
}
