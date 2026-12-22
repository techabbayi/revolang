//! Token types and spans for the REVOLANG compiler frontend.

use revo_source::Span;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A single token emitted by the REVOLANG lexer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Token {
    /// Syntactic kind of this token.
    pub kind: TokenKind,
    /// Exact byte span in the source file.
    pub span: Span,
}

impl Token {
    /// Create a new token.
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

/// All token kinds in REVOLANG v0.1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TokenKind {
    // Literals
    /// Integer literal (`i64`).
    Int(i64),
    /// Floating-point number literal (`f64`).
    Number(f64),
    /// Decoded UTF-8 text literal.
    Text(String),
    /// Character literal.
    Char(char),
    /// Identifier.
    Ident(String),

    // Boolean & Null literals
    /// `true`
    True,
    /// `false`
    False,
    /// `null`
    Null,

    // Declarations & mutations
    /// `remember`
    Remember,
    /// `define`
    Define,
    /// `as`
    As,
    /// `update`
    Update,
    /// `set`
    Set,
    /// `to`
    To,
    /// `by`
    By,
    /// `adding`
    Adding,
    /// `subtracting`
    Subtracting,
    /// `multiplying`
    Multiplying,
    /// `dividing`
    Dividing,

    // I/O
    /// `show`
    Show,
    /// `ask`
    Ask,
    /// `with`
    With,

    // Control flow
    /// `if`
    If,
    /// `otherwise`
    Otherwise,
    /// `repeat`
    Repeat,
    /// `times`
    Times,
    /// `for`
    For,
    /// `each`
    Each,
    /// `in`
    In,
    /// `from`
    From,
    /// `step`
    Step,
    /// `while`
    While,
    /// `match`
    Match,
    /// `case`
    Case,
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `return`
    Return,

    // Functions
    /// `create`
    Create,
    /// `a`
    A,
    /// `function`
    Function,
    /// `called`
    Called,
    /// `using`
    Using,
    /// `returns`
    Returns,

    // Exceptions
    /// `try`
    Try,
    /// `catch`
    Catch,
    /// `finally`
    Finally,
    /// `throw`
    Throw,

    // Modules & OOP (parsed for forward spec completeness)
    /// `import`
    Import,
    /// `export`
    Export,
    /// `class`
    Class,
    /// `extends`
    Extends,
    /// `implements`
    Implements,
    /// `interface`
    Interface,
    /// `new`
    New,
    /// `this`
    This,
    /// `super`
    Super,
    /// `constructor`
    Constructor,
    /// `async`
    Async,
    /// `await`
    Await,

    // English operator keywords
    /// `plus`
    PlusKw,
    /// `minus`
    MinusKw,
    /// `multiplied`
    Multiplied,
    /// `divided`
    Divided,
    /// `remainder`
    Remainder,
    /// `of`
    Of,
    /// `is`
    Is,
    /// `not`
    NotKw,
    /// `equal`
    Equal,
    /// `greater`
    Greater,
    /// `less`
    Less,
    /// `than`
    Than,
    /// `at`
    At,
    /// `least`
    Least,
    /// `most`
    Most,
    /// `and`
    AndKw,
    /// `or`
    OrKw,

    // Symbolic operators
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `=`
    Assign,
    /// `==`
    EqEq,
    /// `!=`
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `&&`
    AndAnd,
    /// `||`
    OrOr,
    /// `!`
    Bang,
    /// `?`
    Question,
    /// `->`
    Arrow,

    // Delimiters & punctuation
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `:`
    Colon,
    /// `;`
    Semicolon,

    /// End of file sentinel.
    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Int(v) => write!(f, "integer `{v}`"),
            TokenKind::Number(v) => write!(f, "number `{v}`"),
            TokenKind::Text(v) => write!(f, "text \"{v}\""),
            TokenKind::Char(v) => write!(f, "char '{v}'"),
            TokenKind::Ident(s) => write!(f, "identifier `{s}`"),
            TokenKind::True => write!(f, "`true`"),
            TokenKind::False => write!(f, "`false`"),
            TokenKind::Null => write!(f, "`null`"),
            TokenKind::Remember => write!(f, "`remember`"),
            TokenKind::Define => write!(f, "`define`"),
            TokenKind::As => write!(f, "`as`"),
            TokenKind::Update => write!(f, "`update`"),
            TokenKind::Set => write!(f, "`set`"),
            TokenKind::To => write!(f, "`to`"),
            TokenKind::By => write!(f, "`by`"),
            TokenKind::Adding => write!(f, "`adding`"),
            TokenKind::Subtracting => write!(f, "`subtracting`"),
            TokenKind::Multiplying => write!(f, "`multiplying`"),
            TokenKind::Dividing => write!(f, "`dividing`"),
            TokenKind::Show => write!(f, "`show`"),
            TokenKind::Ask => write!(f, "`ask`"),
            TokenKind::With => write!(f, "`with`"),
            TokenKind::If => write!(f, "`if`"),
            TokenKind::Otherwise => write!(f, "`otherwise`"),
            TokenKind::Repeat => write!(f, "`repeat`"),
            TokenKind::Times => write!(f, "`times`"),
            TokenKind::For => write!(f, "`for`"),
            TokenKind::Each => write!(f, "`each`"),
            TokenKind::In => write!(f, "`in`"),
            TokenKind::From => write!(f, "`from`"),
            TokenKind::Step => write!(f, "`step`"),
            TokenKind::While => write!(f, "`while`"),
            TokenKind::Match => write!(f, "`match`"),
            TokenKind::Case => write!(f, "`case`"),
            TokenKind::Break => write!(f, "`break`"),
            TokenKind::Continue => write!(f, "`continue`"),
            TokenKind::Return => write!(f, "`return`"),
            TokenKind::Create => write!(f, "`create`"),
            TokenKind::A => write!(f, "`a`"),
            TokenKind::Function => write!(f, "`function`"),
            TokenKind::Called => write!(f, "`called`"),
            TokenKind::Using => write!(f, "`using`"),
            TokenKind::Returns => write!(f, "`returns`"),
            TokenKind::Try => write!(f, "`try`"),
            TokenKind::Catch => write!(f, "`catch`"),
            TokenKind::Finally => write!(f, "`finally`"),
            TokenKind::Throw => write!(f, "`throw`"),
            TokenKind::Import => write!(f, "`import`"),
            TokenKind::Export => write!(f, "`export`"),
            TokenKind::Class => write!(f, "`class`"),
            TokenKind::Extends => write!(f, "`extends`"),
            TokenKind::Implements => write!(f, "`implements`"),
            TokenKind::Interface => write!(f, "`interface`"),
            TokenKind::New => write!(f, "`new`"),
            TokenKind::This => write!(f, "`this`"),
            TokenKind::Super => write!(f, "`super`"),
            TokenKind::Constructor => write!(f, "`constructor`"),
            TokenKind::Async => write!(f, "`async`"),
            TokenKind::Await => write!(f, "`await`"),
            TokenKind::PlusKw => write!(f, "`plus`"),
            TokenKind::MinusKw => write!(f, "`minus`"),
            TokenKind::Multiplied => write!(f, "`multiplied`"),
            TokenKind::Divided => write!(f, "`divided`"),
            TokenKind::Remainder => write!(f, "`remainder`"),
            TokenKind::Of => write!(f, "`of`"),
            TokenKind::Is => write!(f, "`is`"),
            TokenKind::NotKw => write!(f, "`not`"),
            TokenKind::Equal => write!(f, "`equal`"),
            TokenKind::Greater => write!(f, "`greater`"),
            TokenKind::Less => write!(f, "`less`"),
            TokenKind::Than => write!(f, "`than`"),
            TokenKind::At => write!(f, "`at`"),
            TokenKind::Least => write!(f, "`least`"),
            TokenKind::Most => write!(f, "`most`"),
            TokenKind::AndKw => write!(f, "`and`"),
            TokenKind::OrKw => write!(f, "`or`"),
            TokenKind::Plus => write!(f, "`+`"),
            TokenKind::Minus => write!(f, "`-`"),
            TokenKind::Star => write!(f, "`*`"),
            TokenKind::Slash => write!(f, "`/`"),
            TokenKind::Percent => write!(f, "`%`"),
            TokenKind::Assign => write!(f, "`=`"),
            TokenKind::EqEq => write!(f, "`==`"),
            TokenKind::NotEq => write!(f, "`!=`"),
            TokenKind::Lt => write!(f, "`<`"),
            TokenKind::LtEq => write!(f, "`<=`"),
            TokenKind::Gt => write!(f, "`>`"),
            TokenKind::GtEq => write!(f, "`>=`"),
            TokenKind::AndAnd => write!(f, "`&&`"),
            TokenKind::OrOr => write!(f, "`||`"),
            TokenKind::Bang => write!(f, "`!`"),
            TokenKind::Question => write!(f, "`?`"),
            TokenKind::Arrow => write!(f, "`->`"),
            TokenKind::LBrace => write!(f, "`{{`"),
            TokenKind::RBrace => write!(f, "`}}`"),
            TokenKind::LParen => write!(f, "`(`"),
            TokenKind::RParen => write!(f, "`)`"),
            TokenKind::LBracket => write!(f, "`[`"),
            TokenKind::RBracket => write!(f, "`]`"),
            TokenKind::Comma => write!(f, "`,`"),
            TokenKind::Dot => write!(f, "`.`"),
            TokenKind::Colon => write!(f, "`:`"),
            TokenKind::Semicolon => write!(f, "`;`"),
            TokenKind::Eof => write!(f, "end of file"),
        }
    }
}
