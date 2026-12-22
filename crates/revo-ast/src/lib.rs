//! Abstract Syntax Tree definitions for REVOLANG v0.1.

use revo_source::Span;
use serde::{Deserialize, Serialize};

/// A parsed REVOLANG source file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Program {
    /// Top-level statements in source order.
    pub statements: Vec<Stmt>,
    /// Span covering the whole program.
    pub span: Span,
}

/// A `{ ... }` block of statements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    /// Statements inside the block.
    pub statements: Vec<Stmt>,
    /// Span from `{` through `}`.
    pub span: Span,
}

/// An identifier paired with its source span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ident {
    /// Identifier text.
    pub name: String,
    /// Source span.
    pub span: Span,
}

/// A type annotation expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypeExpr {
    /// Base type name (e.g. `Integer`, `Text`, `List`).
    pub name: String,
    /// Generic type arguments (e.g. `List<Integer>`).
    pub args: Vec<TypeExpr>,
    /// Whether this type is nullable (`T?`).
    pub nullable: bool,
    /// Source span.
    pub span: Span,
}

/// A function parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Param {
    /// Parameter name.
    pub name: Ident,
    /// Optional explicit type annotation.
    pub ty: Option<TypeExpr>,
    /// Optional default value expression.
    pub default: Option<Expr>,
    /// Source span.
    pub span: Span,
}

/// A call argument (positional or named).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallArg {
    /// Optional parameter name for named arguments.
    pub name: Option<Ident>,
    /// Argument expression.
    pub value: Expr,
    /// Source span.
    pub span: Span,
}

/// An assignment target (`x`, `obj.field`, `arr[i]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AssignTarget {
    /// Local or global variable.
    Ident(Ident),
    /// Index mutation `target[index]`.
    Index {
        /// Collection expression.
        target: Box<Expr>,
        /// Index expression.
        index: Box<Expr>,
        /// Source span.
        span: Span,
    },
    /// Member field mutation `target.field`.
    Member {
        /// Object or map expression.
        target: Box<Expr>,
        /// Field name.
        field: Ident,
        /// Source span.
        span: Span,
    },
}

/// Compound mutation operator used in `update x by <op> expr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MutationOp {
    /// `adding`
    Add,
    /// `subtracting`
    Sub,
    /// `multiplying`
    Mul,
    /// `dividing`
    Div,
}

/// An `if` / `otherwise if` branch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfBranch {
    /// Condition expression (must evaluate to `Boolean`).
    pub condition: Expr,
    /// Body block executed if condition is `true`.
    pub body: Block,
    /// Source span.
    pub span: Span,
}

/// A single `case pattern { body }` arm inside a `match` statement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchArm {
    /// Pattern expression compared against the `match` subject for equality.
    pub pattern: Expr,
    /// Body block executed when the pattern matches.
    pub body: Block,
    /// Source span.
    pub span: Span,
}

/// A `catch` clause inside a `try` statement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatchClause {
    /// Variable bound to the caught error value.
    pub error_name: Ident,
    /// Optional error type filter.
    pub error_type: Option<TypeExpr>,
    /// Handler block.
    pub body: Block,
    /// Source span.
    pub span: Span,
}

/// A field declaration inside a `class`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassField {
    /// Field name.
    pub name: Ident,
    /// Optional explicit type annotation.
    pub ty: Option<TypeExpr>,
    /// Default initializer expression.
    pub default: Expr,
    /// Source span.
    pub span: Span,
}

/// A method or constructor declaration inside a `class`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassMethod {
    /// Method name (`constructor` for constructors).
    pub name: Ident,
    /// Parameter list.
    pub params: Vec<Param>,
    /// Optional return type annotation.
    pub return_type: Option<TypeExpr>,
    /// Body block.
    pub body: Block,
    /// Source span.
    pub span: Span,
}

/// Statements in REVOLANG v0.1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stmt {
    /// `remember name [: Type] as value` or `remember name as Type = value`.
    VarDecl {
        /// Variable identifier.
        name: Ident,
        /// Optional explicit type annotation.
        ty: Option<TypeExpr>,
        /// Initializer expression.
        value: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `define name [: Type] as value`.
    ConstDecl {
        /// Constant identifier.
        name: Ident,
        /// Optional explicit type annotation.
        ty: Option<TypeExpr>,
        /// Initializer expression.
        value: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `update target to value`, `update target by op value`, or `target = value`.
    Update {
        /// Target lvalue.
        target: AssignTarget,
        /// Optional compound mutation operator.
        op: Option<MutationOp>,
        /// Right-hand value expression.
        value: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `show expr`.
    Show {
        /// Expression to print.
        value: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `ask name with prompt`.
    Ask {
        /// Variable receiving stdin line.
        target: Ident,
        /// Prompt expression.
        prompt: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `if cond { ... } otherwise if cond2 { ... } otherwise { ... }`.
    If {
        /// One or more conditional branches.
        branches: Vec<IfBranch>,
        /// Optional `otherwise` block.
        else_body: Option<Block>,
        /// Full statement span.
        span: Span,
    },
    /// `match subject { case p1 { ... } case p2 { ... } [otherwise { ... }] }`.
    Match {
        /// Subject expression evaluated once.
        value: Expr,
        /// Ordered `case` arms.
        arms: Vec<MatchArm>,
        /// Optional fallback `otherwise` block.
        else_body: Option<Block>,
        /// Full statement span.
        span: Span,
    },
    /// `repeat count times { ... }`.
    RepeatTimes {
        /// Repetition count expression (`Integer`).
        count: Expr,
        /// Body block.
        body: Block,
        /// Full statement span.
        span: Span,
    },
    /// `repeat for each item in iterable { ... }`.
    RepeatEach {
        /// Loop element binding.
        item: Ident,
        /// Iterable expression.
        iterable: Expr,
        /// Body block.
        body: Block,
        /// Full statement span.
        span: Span,
    },
    /// `repeat [var] from start to end [step s] { ... }`.
    RepeatRange {
        /// Optional loop counter variable.
        var: Option<Ident>,
        /// Inclusive start expression.
        start: Expr,
        /// Inclusive end expression.
        end: Expr,
        /// Optional step expression.
        step: Option<Expr>,
        /// Body block.
        body: Block,
        /// Full statement span.
        span: Span,
    },
    /// `while condition { ... }`.
    While {
        /// Loop condition (`Boolean`).
        condition: Expr,
        /// Body block.
        body: Block,
        /// Full statement span.
        span: Span,
    },
    /// `create a function called name [with params] [returns Type] { ... }`.
    FuncDecl {
        /// Function name.
        name: Ident,
        /// Parameter list.
        params: Vec<Param>,
        /// Optional declared return type.
        return_type: Option<TypeExpr>,
        /// Function body.
        body: Block,
        /// Full statement span.
        span: Span,
    },
    /// `try { ... } catch e { ... } [finally { ... }]`.
    Try {
        /// Protected block.
        try_body: Block,
        /// Catch handler.
        catch_clause: Option<CatchClause>,
        /// Optional finally block.
        finally_body: Option<Block>,
        /// Full statement span.
        span: Span,
    },
    /// `throw expr`.
    Throw {
        /// Error value expression.
        value: Expr,
        /// Full statement span.
        span: Span,
    },
    /// `return [expr]`.
    Return {
        /// Optional return expression.
        value: Option<Expr>,
        /// Full statement span.
        span: Span,
    },
    /// `break`.
    Break {
        /// Source span.
        span: Span,
    },
    /// `continue`.
    Continue {
        /// Source span.
        span: Span,
    },
    /// `import path [as alias]`.
    Import {
        /// Module path segments or file path.
        path: String,
        /// Optional local alias.
        alias: Option<Ident>,
        /// Full statement span.
        span: Span,
    },
    /// `export <decl>`.
    Export {
        /// Exported declaration statement.
        decl: Box<Stmt>,
        /// Full statement span.
        span: Span,
    },
    /// `class Name [extends Parent] { fields, constructor, methods }`.
    ClassDecl {
        /// Class name.
        name: Ident,
        /// Optional superclass name.
        parent: Option<Ident>,
        /// Field declarations.
        fields: Vec<ClassField>,
        /// Optional constructor method.
        constructor: Option<ClassMethod>,
        /// Instance methods.
        methods: Vec<ClassMethod>,
        /// Full statement span.
        span: Span,
    },
    /// Standalone expression statement.
    Expr {
        /// Expression value.
        expr: Expr,
        /// Full statement span.
        span: Span,
    },
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinOp {
    /// `+` / `plus`
    Add,
    /// `-` / `minus`
    Sub,
    /// `*` / `multiplied by`
    Mul,
    /// `/` / `divided by`
    Div,
    /// `%` / `remainder of`
    Rem,
    /// `==` / `is equal to`
    Eq,
    /// `!=` / `is not equal to`
    NotEq,
    /// `<` / `is less than`
    Lt,
    /// `<=` / `is at most`
    LtEq,
    /// `>` / `is greater than`
    Gt,
    /// `>=` / `is at least`
    GtEq,
    /// `&&` / `and`
    And,
    /// `||` / `or`
    Or,
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOp {
    /// Numeric negation `-x`.
    Neg,
    /// Logical negation `not x` / `!x`.
    Not,
}

/// An expression node paired with its source span.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expr {
    /// Expression kind.
    pub kind: ExprKind,
    /// Source span.
    pub span: Span,
}

impl Expr {
    /// Create a new expression node.
    pub const fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}

/// Expression variants in REVOLANG v0.1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExprKind {
    /// Integer literal.
    Int(i64),
    /// Floating-point number literal.
    Number(f64),
    /// Text literal.
    Text(String),
    /// Character literal.
    Char(char),
    /// Boolean literal.
    Bool(bool),
    /// `null` literal.
    Null,
    /// Variable or function identifier reference.
    Ident(String),
    /// List literal `[a, b, c]`.
    List(Vec<Expr>),
    /// Map literal `{ key: value, ... }`.
    Map(Vec<(Expr, Expr)>),
    /// Parenthesized grouping `(expr)`.
    Group(Box<Expr>),
    /// Unary operation.
    Unary {
        /// Operator.
        op: UnaryOp,
        /// Operand.
        operand: Box<Expr>,
    },
    /// Await an async call or expression (`await expr`).
    Await(Box<Expr>),
    /// Binary operation.
    Binary {
        /// Operator.
        op: BinOp,
        /// Left operand.
        left: Box<Expr>,
        /// Right operand.
        right: Box<Expr>,
    },
    /// Function call `callee(args)` or `callee using a and b`.
    Call {
        /// Callable expression.
        callee: Box<Expr>,
        /// Arguments.
        args: Vec<CallArg>,
    },
    /// Index access `target[index]`.
    Index {
        /// Collection expression.
        target: Box<Expr>,
        /// Index expression.
        index: Box<Expr>,
    },
    /// Member access `target.field`.
    Member {
        /// Object or map expression.
        target: Box<Expr>,
        /// Field name.
        field: Ident,
    },
    /// Class instantiation `new ClassName(args)` or `new ClassName using args`.
    New {
        /// Class name identifier.
        class_name: Ident,
        /// Constructor arguments.
        args: Vec<CallArg>,
    },
    /// Current instance reference `this`.
    This,
}
