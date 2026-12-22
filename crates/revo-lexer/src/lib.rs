//! Whitespace-independent Logos-based lexer for REVOLANG.

use logos::Logos;
use revo_diagnostics::{DiagnosticPhase, RevoDiagnostic};
use revo_source::Span;
use revo_token::{Token, TokenKind};

/// Result of lexing a source string.
#[derive(Debug, Clone)]
pub struct LexOutput {
    /// Emitted tokens, always ending with `TokenKind::Eof`.
    pub tokens: Vec<Token>,
    /// Any lexical diagnostics encountered.
    pub diagnostics: Vec<RevoDiagnostic>,
}

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip r"#[^\n]*")]
#[logos(skip r"//[^\n]*")]
enum RawToken {
    #[token("/*")]
    BlockCommentStart,

    #[regex(r#""([^"\\]|\\.)*""#)]
    Text,

    #[regex(r"'([^'\\]|\\.)*'")]
    Char,

    #[regex(r"[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?")]
    Number,

    #[regex(r"[0-9][0-9_]*")]
    Int,

    #[regex(r"[A-Za-z_][A-Za-z0-9_]*")]
    Word,

    #[token("==")]
    EqEq,
    #[token("!=")]
    NotEq,
    #[token("<=")]
    LtEq,
    #[token(">=")]
    GtEq,
    #[token("&&")]
    AndAnd,
    #[token("||")]
    OrOr,
    #[token("->")]
    Arrow,

    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("=")]
    Assign,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("!")]
    Bang,
    #[token("?")]
    Question,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
    #[token(":")]
    Colon,
    #[token(";")]
    Semicolon,
}

/// Tokenize REVOLANG source text into a token stream with byte spans.
pub fn lex(source: &str) -> LexOutput {
    // Strip optional UTF-8 BOM emitted by some Windows editors (e.g. Notepad / .NET UTF8).
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut tokens = Vec::new();
    let mut diagnostics = Vec::new();
    let mut lexer = RawToken::lexer(source);

    while let Some(res) = lexer.next() {
        let range = lexer.span();
        let span = Span::new(range.start, range.end);
        let slice = lexer.slice();

        match res {
            Ok(RawToken::BlockCommentStart) => {
                // Consume nested /* ... */ block comments.
                let remainder = lexer.remainder();
                match skip_nested_block_comment(remainder) {
                    Some(consumed) => {
                        lexer.bump(consumed);
                    }
                    None => {
                        diagnostics.push(
                            RevoDiagnostic::error(
                                "E0001",
                                DiagnosticPhase::Lexer,
                                "unterminated block comment",
                                span,
                            )
                            .with_help("Add a closing `*/` to end this block comment."),
                        );
                        lexer.bump(remainder.len());
                    }
                }
            }
            Ok(RawToken::Text) => match unescape_string(&slice[1..slice.len() - 1]) {
                Ok(text) => tokens.push(Token::new(TokenKind::Text(text), span)),
                Err(msg) => diagnostics.push(RevoDiagnostic::error(
                    "E0002",
                    DiagnosticPhase::Lexer,
                    msg,
                    span,
                )),
            },
            Ok(RawToken::Char) => match unescape_char(&slice[1..slice.len() - 1]) {
                Ok(ch) => tokens.push(Token::new(TokenKind::Char(ch), span)),
                Err(msg) => diagnostics.push(RevoDiagnostic::error(
                    "E0003",
                    DiagnosticPhase::Lexer,
                    msg,
                    span,
                )),
            },
            Ok(RawToken::Number) => {
                let clean = slice.replace('_', "");
                match clean.parse::<f64>() {
                    Ok(v) if v.is_finite() => tokens.push(Token::new(TokenKind::Number(v), span)),
                    _ => diagnostics.push(RevoDiagnostic::error(
                        "E0004",
                        DiagnosticPhase::Lexer,
                        format!("invalid number literal `{slice}`"),
                        span,
                    )),
                }
            }
            Ok(RawToken::Int) => {
                let clean = slice.replace('_', "");
                match clean.parse::<i64>() {
                    Ok(v) => tokens.push(Token::new(TokenKind::Int(v), span)),
                    Err(_) => diagnostics.push(
                        RevoDiagnostic::error(
                            "E0005",
                            DiagnosticPhase::Lexer,
                            format!("integer literal `{slice}` overflows 64-bit signed integer"),
                            span,
                        )
                        .with_help("Use a smaller integer or a floating-point Number literal."),
                    ),
                }
            }
            Ok(RawToken::Word) => {
                let kind = keyword_or_ident(slice);
                tokens.push(Token::new(kind, span));
            }
            Ok(RawToken::EqEq) => tokens.push(Token::new(TokenKind::EqEq, span)),
            Ok(RawToken::NotEq) => tokens.push(Token::new(TokenKind::NotEq, span)),
            Ok(RawToken::LtEq) => tokens.push(Token::new(TokenKind::LtEq, span)),
            Ok(RawToken::GtEq) => tokens.push(Token::new(TokenKind::GtEq, span)),
            Ok(RawToken::AndAnd) => tokens.push(Token::new(TokenKind::AndAnd, span)),
            Ok(RawToken::OrOr) => tokens.push(Token::new(TokenKind::OrOr, span)),
            Ok(RawToken::Arrow) => tokens.push(Token::new(TokenKind::Arrow, span)),
            Ok(RawToken::Plus) => tokens.push(Token::new(TokenKind::Plus, span)),
            Ok(RawToken::Minus) => tokens.push(Token::new(TokenKind::Minus, span)),
            Ok(RawToken::Star) => tokens.push(Token::new(TokenKind::Star, span)),
            Ok(RawToken::Slash) => tokens.push(Token::new(TokenKind::Slash, span)),
            Ok(RawToken::Percent) => tokens.push(Token::new(TokenKind::Percent, span)),
            Ok(RawToken::Assign) => tokens.push(Token::new(TokenKind::Assign, span)),
            Ok(RawToken::Lt) => tokens.push(Token::new(TokenKind::Lt, span)),
            Ok(RawToken::Gt) => tokens.push(Token::new(TokenKind::Gt, span)),
            Ok(RawToken::Bang) => tokens.push(Token::new(TokenKind::Bang, span)),
            Ok(RawToken::Question) => tokens.push(Token::new(TokenKind::Question, span)),
            Ok(RawToken::LBrace) => tokens.push(Token::new(TokenKind::LBrace, span)),
            Ok(RawToken::RBrace) => tokens.push(Token::new(TokenKind::RBrace, span)),
            Ok(RawToken::LParen) => tokens.push(Token::new(TokenKind::LParen, span)),
            Ok(RawToken::RParen) => tokens.push(Token::new(TokenKind::RParen, span)),
            Ok(RawToken::LBracket) => tokens.push(Token::new(TokenKind::LBracket, span)),
            Ok(RawToken::RBracket) => tokens.push(Token::new(TokenKind::RBracket, span)),
            Ok(RawToken::Comma) => tokens.push(Token::new(TokenKind::Comma, span)),
            Ok(RawToken::Dot) => tokens.push(Token::new(TokenKind::Dot, span)),
            Ok(RawToken::Colon) => tokens.push(Token::new(TokenKind::Colon, span)),
            Ok(RawToken::Semicolon) => tokens.push(Token::new(TokenKind::Semicolon, span)),
            Err(()) => {
                let msg = if slice.starts_with('"') {
                    "unterminated text literal".to_string()
                } else if slice.starts_with('\'') {
                    "unterminated character literal".to_string()
                } else {
                    format!("unexpected character `{slice}`")
                };
                diagnostics.push(RevoDiagnostic::error(
                    "E0006",
                    DiagnosticPhase::Lexer,
                    msg,
                    span,
                ));
            }
        }
    }

    let eof_pos = source.len();
    tokens.push(Token::new(TokenKind::Eof, Span::new(eof_pos, eof_pos)));

    LexOutput {
        tokens,
        diagnostics,
    }
}

fn keyword_or_ident(word: &str) -> TokenKind {
    match word {
        "true" => TokenKind::True,
        "false" => TokenKind::False,
        "null" => TokenKind::Null,
        "remember" => TokenKind::Remember,
        "define" => TokenKind::Define,
        "as" => TokenKind::As,
        "update" => TokenKind::Update,
        "set" => TokenKind::Set,
        "to" => TokenKind::To,
        "by" => TokenKind::By,
        "adding" => TokenKind::Adding,
        "subtracting" => TokenKind::Subtracting,
        "multiplying" => TokenKind::Multiplying,
        "dividing" => TokenKind::Dividing,
        "show" => TokenKind::Show,
        "ask" => TokenKind::Ask,
        "with" => TokenKind::With,
        "if" => TokenKind::If,
        "otherwise" => TokenKind::Otherwise,
        "repeat" => TokenKind::Repeat,
        "times" => TokenKind::Times,
        "for" => TokenKind::For,
        "each" => TokenKind::Each,
        "in" => TokenKind::In,
        "from" => TokenKind::From,
        "step" => TokenKind::Step,
        "while" => TokenKind::While,
        "match" => TokenKind::Match,
        "case" => TokenKind::Case,
        "break" => TokenKind::Break,
        "continue" => TokenKind::Continue,
        "return" => TokenKind::Return,
        "create" => TokenKind::Create,
        "function" => TokenKind::Function,
        "called" => TokenKind::Called,
        "using" => TokenKind::Using,
        "returns" => TokenKind::Returns,
        "try" => TokenKind::Try,
        "catch" => TokenKind::Catch,
        "finally" => TokenKind::Finally,
        "throw" => TokenKind::Throw,
        "import" => TokenKind::Import,
        "export" => TokenKind::Export,
        "class" => TokenKind::Class,
        "extends" => TokenKind::Extends,
        "implements" => TokenKind::Implements,
        "interface" => TokenKind::Interface,
        "new" => TokenKind::New,
        "this" => TokenKind::This,
        "super" => TokenKind::Super,
        "constructor" => TokenKind::Constructor,
        "async" => TokenKind::Async,
        "await" => TokenKind::Await,
        "plus" => TokenKind::PlusKw,
        "minus" => TokenKind::MinusKw,
        "multiplied" => TokenKind::Multiplied,
        "divided" => TokenKind::Divided,
        "remainder" => TokenKind::Remainder,
        "of" => TokenKind::Of,
        "is" => TokenKind::Is,
        "not" => TokenKind::NotKw,
        "equal" => TokenKind::Equal,
        "greater" => TokenKind::Greater,
        "less" => TokenKind::Less,
        "than" => TokenKind::Than,
        "at" => TokenKind::At,
        "least" => TokenKind::Least,
        "most" => TokenKind::Most,
        "and" => TokenKind::AndKw,
        "or" => TokenKind::OrKw,
        other => TokenKind::Ident(other.to_string()),
    }
}

fn skip_nested_block_comment(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 1usize;
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return Some(i);
            }
        } else {
            i += 1;
        }
    }
    None
}

fn unescape_string(raw: &str) -> Result<String, String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('u') => {
                if chars.next() != Some('{') {
                    return Err("expected `{` after `\\u` escape".to_string());
                }
                let mut hex = String::new();
                let mut closed = false;
                for hc in chars.by_ref() {
                    if hc == '}' {
                        closed = true;
                        break;
                    }
                    hex.push(hc);
                }
                if !closed || hex.is_empty() {
                    return Err("invalid unicode escape sequence".to_string());
                }
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| format!("invalid hex in unicode escape `\\u{{{hex}}}`"))?;
                let decoded = char::from_u32(code)
                    .ok_or_else(|| format!("invalid unicode scalar value `\\u{{{hex}}}`"))?;
                out.push(decoded);
            }
            Some(other) => return Err(format!("unknown escape sequence `\\{other}`")),
            None => return Err("trailing backslash in text literal".to_string()),
        }
    }
    Ok(out)
}

fn unescape_char(raw: &str) -> Result<char, String> {
    let decoded = unescape_string(raw)?;
    let mut chars = decoded.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => Ok(ch),
        _ => Err("character literal must contain exactly one character".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_english_if_block() {
        let src = r#"
            remember age as 19
            if age is at least 18 {
                show "Welcome"
            }
        "#;
        let out = lex(src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(matches!(out.tokens[0].kind, TokenKind::Remember));
        assert!(matches!(out.tokens[1].kind, TokenKind::Ident(ref s) if s == "age"));
        assert!(matches!(out.tokens[2].kind, TokenKind::As));
        assert!(matches!(out.tokens[3].kind, TokenKind::Int(19)));
        assert!(matches!(out.tokens[4].kind, TokenKind::If));
        assert!(matches!(out.tokens.last().unwrap().kind, TokenKind::Eof));
    }

    #[test]
    fn nested_block_comments_supported() {
        let out = lex("/* outer /* inner */ still outer */ show 1");
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens.len(), 3); // show, 1, eof
    }

    #[test]
    fn escapes_and_unicode_work() {
        let out = lex(r#""hi\n\u{0041}!""#);
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens[0].kind, TokenKind::Text("hi\nA!".to_string()));
    }

    #[test]
    fn whitespace_does_not_change_token_kinds() {
        let a = lex("if x is at least 1 { show x }");
        let b = lex("if x is at least 1 {\n    show x\n}");
        let ka: Vec<_> = a.tokens.into_iter().map(|t| t.kind).collect();
        let kb: Vec<_> = b.tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(ka, kb);
    }
}
