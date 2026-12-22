//! Whitespace-independent recursive-descent + Pratt parser for REVOLANG v0.1.

use revo_ast::{
    AssignTarget, BinOp, Block, CallArg, CatchClause, ClassField, ClassMethod, Expr, ExprKind,
    Ident, IfBranch, MatchArm, MutationOp, Param, Program, Stmt, TypeExpr, UnaryOp,
};
use revo_diagnostics::{DiagnosticPhase, RevoDiagnostic};
use revo_source::Span;
use revo_token::{Token, TokenKind};

/// Maximum recursion depth allowed during parsing to prevent stack overflow.
const MAX_PARSE_DEPTH: usize = 128;

/// Result of parsing a REVOLANG source file.
#[derive(Debug, Clone)]
pub struct ParseOutput {
    /// Parsed AST (partial when recovery occurred).
    pub program: Program,
    /// Lexer and parser diagnostics.
    pub diagnostics: Vec<RevoDiagnostic>,
}

/// Lex and parse REVOLANG source text into an AST with diagnostics.
pub fn parse(source: &str) -> ParseOutput {
    let lex_out = revo_lexer::lex(source);
    let mut parser = Parser::new(lex_out.tokens, lex_out.diagnostics);
    let program = parser.parse_program();
    ParseOutput {
        program,
        diagnostics: parser.diagnostics,
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    diagnostics: Vec<RevoDiagnostic>,
    depth: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>, diagnostics: Vec<RevoDiagnostic>) -> Self {
        Self {
            tokens,
            pos: 0,
            diagnostics,
            depth: 0,
        }
    }

    fn peek(&self) -> &Token {
        self.peek_offset(0)
    }

    fn peek_offset(&self, offset: usize) -> &Token {
        let idx = (self.pos + offset).min(self.tokens.len().saturating_sub(1));
        &self.tokens[idx]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !self.is_eof() {
            self.pos += 1;
        }
        tok
    }

    fn prev_span(&self) -> Span {
        if self.pos == 0 {
            self.peek().span
        } else {
            self.tokens[self.pos - 1].span
        }
    }

    fn consume_optional_semicolon(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Semicolon) {
            self.advance();
        }
    }

    fn expect(&mut self, expected: &TokenKind, code: &str, msg: &str) -> Option<Token> {
        if self.peek_kind() == expected {
            Some(self.advance())
        } else {
            self.emit_error(
                code,
                format!("{msg} (found {})", self.peek_kind()),
                self.peek().span,
            );
            None
        }
    }

    fn expect_ident(&mut self, code: &str, msg: &str) -> Option<Ident> {
        match self.peek_kind().clone() {
            TokenKind::Ident(name) => {
                let tok = self.advance();
                Some(Ident {
                    name,
                    span: tok.span,
                })
            }
            _ => {
                self.emit_error(
                    code,
                    format!("{msg} (found {})", self.peek_kind()),
                    self.peek().span,
                );
                None
            }
        }
    }

    fn emit_error(&mut self, code: &str, message: String, span: Span) {
        self.diagnostics.push(RevoDiagnostic::error(
            code,
            DiagnosticPhase::Parser,
            message,
            span,
        ));
    }

    fn enter_depth(&mut self) -> bool {
        if self.depth >= MAX_PARSE_DEPTH {
            self.emit_error(
                "E1099",
                "maximum nesting depth exceeded while parsing".to_string(),
                self.peek().span,
            );
            return false;
        }
        self.depth += 1;
        true
    }

    fn leave_depth(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn synchronize(&mut self) {
        while !self.is_eof() {
            match self.peek_kind() {
                TokenKind::Semicolon => {
                    self.advance();
                    return;
                }
                TokenKind::RBrace
                | TokenKind::Remember
                | TokenKind::Define
                | TokenKind::Update
                | TokenKind::Show
                | TokenKind::Ask
                | TokenKind::If
                | TokenKind::Match
                | TokenKind::Repeat
                | TokenKind::While
                | TokenKind::Create
                | TokenKind::Try
                | TokenKind::Throw
                | TokenKind::Return
                | TokenKind::Break
                | TokenKind::Continue => return,
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn parse_program(&mut self) -> Program {
        let start = self.peek().span;
        let mut statements = Vec::new();
        while !self.is_eof() {
            self.consume_optional_semicolon();
            if self.is_eof() {
                break;
            }
            let before = self.pos;
            if let Some(stmt) = self.parse_statement() {
                statements.push(stmt);
            } else {
                self.synchronize();
                if self.pos == before && !self.is_eof() {
                    self.advance();
                }
            }
            self.consume_optional_semicolon();
        }
        let end = self.prev_span();
        Program {
            statements,
            span: start.merge(end),
        }
    }

    fn parse_block(&mut self) -> Option<Block> {
        let open = self.expect(&TokenKind::LBrace, "E1001", "expected `{` to start block")?;
        if !self.enter_depth() {
            return None;
        }
        let mut statements = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            self.consume_optional_semicolon();
            if matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
                break;
            }
            let before = self.pos;
            if let Some(stmt) = self.parse_statement() {
                statements.push(stmt);
            } else {
                self.synchronize();
                if self.pos == before
                    && !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof)
                {
                    self.advance();
                }
            }
            self.consume_optional_semicolon();
        }
        let close = self.expect(&TokenKind::RBrace, "E1002", "expected `}` to close block")?;
        self.leave_depth();
        Some(Block {
            statements,
            span: open.span.merge(close.span),
        })
    }

    fn parse_statement(&mut self) -> Option<Stmt> {
        match self.peek_kind() {
            TokenKind::Remember => self.parse_var_decl(),
            TokenKind::Define => self.parse_const_decl(),
            TokenKind::Update => self.parse_update_stmt(),
            TokenKind::Show => self.parse_show_stmt(),
            TokenKind::Ask => self.parse_ask_stmt(),
            TokenKind::If => self.parse_if_stmt(),
            TokenKind::Match => self.parse_match_stmt(),
            TokenKind::Repeat => self.parse_repeat_stmt(),
            TokenKind::While => self.parse_while_stmt(),
            TokenKind::Create => self.parse_func_decl(),
            TokenKind::Async => {
                self.advance(); // async
                self.parse_func_decl()
            }
            TokenKind::Try => self.parse_try_stmt(),
            TokenKind::Throw => self.parse_throw_stmt(),
            TokenKind::Return => self.parse_return_stmt(),
            TokenKind::Break => {
                let tok = self.advance();
                Some(Stmt::Break { span: tok.span })
            }
            TokenKind::Continue => {
                let tok = self.advance();
                Some(Stmt::Continue { span: tok.span })
            }
            TokenKind::Import => self.parse_import_stmt(),
            TokenKind::Export => self.parse_export_stmt(),
            TokenKind::Class => self.parse_class_decl(),
            _ => self.parse_expr_or_assign_stmt(),
        }
    }

    fn parse_var_decl(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // remember
        let name = self.expect_ident("E1003", "expected variable name after `remember`")?;

        let mut ty = None;
        if matches!(self.peek_kind(), TokenKind::Colon) {
            self.advance();
            ty = Some(self.parse_type_expr()?);
        }

        self.expect(
            &TokenKind::As,
            "E1004",
            "expected `as` in variable declaration",
        )?;

        // Support both `remember x as expr` and `remember x as Type = expr`.
        let value = if matches!(self.peek_kind(), TokenKind::Ident(_)) && self.is_typed_as_equals()
        {
            ty = Some(self.parse_type_expr()?);
            self.expect(
                &TokenKind::Assign,
                "E1005",
                "expected `=` after type annotation",
            )?;
            self.parse_expr()?
        } else {
            self.parse_expr()?
        };

        let span = start.merge(value.span);
        Some(Stmt::VarDecl {
            name,
            ty,
            value,
            span,
        })
    }

    fn is_typed_as_equals(&self) -> bool {
        let mut idx = self.pos;
        if !matches!(
            self.tokens.get(idx).map(|t| &t.kind),
            Some(TokenKind::Ident(_))
        ) {
            return false;
        }
        idx += 1;
        // Skip optional generic args `<...>`
        if matches!(self.tokens.get(idx).map(|t| &t.kind), Some(TokenKind::Lt)) {
            let mut depth = 1usize;
            idx += 1;
            while idx < self.tokens.len() && depth > 0 {
                match self.tokens[idx].kind {
                    TokenKind::Lt => depth += 1,
                    TokenKind::Gt => depth -= 1,
                    _ => {}
                }
                idx += 1;
            }
        }
        if matches!(
            self.tokens.get(idx).map(|t| &t.kind),
            Some(TokenKind::Question)
        ) {
            idx += 1;
        }
        matches!(
            self.tokens.get(idx).map(|t| &t.kind),
            Some(TokenKind::Assign)
        )
    }

    fn parse_const_decl(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // define
        let name = self.expect_ident("E1006", "expected constant name after `define`")?;
        let mut ty = None;
        if matches!(self.peek_kind(), TokenKind::Colon) {
            self.advance();
            ty = Some(self.parse_type_expr()?);
        }
        self.expect(
            &TokenKind::As,
            "E1007",
            "expected `as` in constant declaration",
        )?;
        let value = if matches!(self.peek_kind(), TokenKind::Ident(_)) && self.is_typed_as_equals()
        {
            ty = Some(self.parse_type_expr()?);
            self.expect(
                &TokenKind::Assign,
                "E1008",
                "expected `=` after type annotation",
            )?;
            self.parse_expr()?
        } else {
            self.parse_expr()?
        };
        let span = start.merge(value.span);
        Some(Stmt::ConstDecl {
            name,
            ty,
            value,
            span,
        })
    }

    fn parse_update_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // update
        let target = self.parse_assign_target()?;
        if matches!(self.peek_kind(), TokenKind::To) {
            self.advance();
            let value = self.parse_expr()?;
            let span = start.merge(value.span);
            Some(Stmt::Update {
                target,
                op: None,
                value,
                span,
            })
        } else if matches!(self.peek_kind(), TokenKind::By) {
            self.advance();
            let op = match self.peek_kind() {
                TokenKind::Adding => {
                    self.advance();
                    MutationOp::Add
                }
                TokenKind::Subtracting => {
                    self.advance();
                    MutationOp::Sub
                }
                TokenKind::Multiplying => {
                    self.advance();
                    MutationOp::Mul
                }
                TokenKind::Dividing => {
                    self.advance();
                    MutationOp::Div
                }
                _ => {
                    self.emit_error(
                        "E1009",
                        format!(
                            "expected `adding`, `subtracting`, `multiplying`, or `dividing` after `by` (found {})",
                            self.peek_kind()
                        ),
                        self.peek().span,
                    );
                    return None;
                }
            };
            let value = self.parse_expr()?;
            let span = start.merge(value.span);
            Some(Stmt::Update {
                target,
                op: Some(op),
                value,
                span,
            })
        } else {
            self.emit_error(
                "E1010",
                format!(
                    "expected `to` or `by` in `update` statement (found {})",
                    self.peek_kind()
                ),
                self.peek().span,
            );
            None
        }
    }

    fn parse_assign_target(&mut self) -> Option<AssignTarget> {
        let (mut current_expr, mut target) = if matches!(self.peek_kind(), TokenKind::This) {
            let tok = self.advance();
            let id = Ident {
                name: "this".to_string(),
                span: tok.span,
            };
            (Expr::new(ExprKind::This, tok.span), AssignTarget::Ident(id))
        } else {
            let ident = self.expect_ident("E1011", "expected assignment target identifier")?;
            (
                Expr::new(ExprKind::Ident(ident.name.clone()), ident.span),
                AssignTarget::Ident(ident),
            )
        };

        loop {
            if matches!(self.peek_kind(), TokenKind::Dot) {
                self.advance();
                let field = self.expect_ident("E1012", "expected field name after `.`")?;
                let span = current_expr.span.merge(field.span);
                target = AssignTarget::Member {
                    target: Box::new(current_expr.clone()),
                    field: field.clone(),
                    span,
                };
                current_expr = Expr::new(
                    ExprKind::Member {
                        target: Box::new(current_expr),
                        field,
                    },
                    span,
                );
            } else if matches!(self.peek_kind(), TokenKind::LBracket) {
                self.advance();
                let index = self.parse_expr()?;
                let close =
                    self.expect(&TokenKind::RBracket, "E1013", "expected `]` after index")?;
                let span = current_expr.span.merge(close.span);
                target = AssignTarget::Index {
                    target: Box::new(current_expr.clone()),
                    index: Box::new(index.clone()),
                    span,
                };
                current_expr = Expr::new(
                    ExprKind::Index {
                        target: Box::new(current_expr),
                        index: Box::new(index),
                    },
                    span,
                );
            } else {
                break;
            }
        }
        Some(target)
    }

    fn parse_show_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // show
        let value = self.parse_expr()?;
        let span = start.merge(value.span);
        Some(Stmt::Show { value, span })
    }

    fn parse_ask_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // ask
        let target = self.expect_ident("E1014", "expected variable name after `ask`")?;
        self.expect(
            &TokenKind::With,
            "E1015",
            "expected `with` after variable name in `ask`",
        )?;
        let prompt = self.parse_expr()?;
        let span = start.merge(prompt.span);
        Some(Stmt::Ask {
            target,
            prompt,
            span,
        })
    }

    fn parse_if_stmt(&mut self) -> Option<Stmt> {
        let if_tok = self.advance(); // if
        let cond = self.parse_expr()?;
        let body = self.parse_block()?;
        let start = if_tok.span;
        let mut end = body.span;
        let mut branches = vec![IfBranch {
            condition: cond,
            body,
            span: start.merge(end),
        }];
        let mut else_body = None;

        while matches!(self.peek_kind(), TokenKind::Otherwise) {
            let oth = self.advance();
            if matches!(self.peek_kind(), TokenKind::If) {
                self.advance();
                let c = self.parse_expr()?;
                let b = self.parse_block()?;
                end = b.span;
                branches.push(IfBranch {
                    condition: c,
                    body: b,
                    span: oth.span.merge(end),
                });
            } else {
                let b = self.parse_block()?;
                end = b.span;
                else_body = Some(b);
                break;
            }
        }

        Some(Stmt::If {
            branches,
            else_body,
            span: start.merge(end),
        })
    }

    fn parse_match_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // match
        let value = self.parse_expr()?;
        self.expect(
            &TokenKind::LBrace,
            "E1060",
            "expected `{` to open match body",
        )?;

        let mut arms = Vec::new();
        let mut else_body = None;

        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            self.consume_optional_semicolon();
            if matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
                break;
            }
            match self.peek_kind() {
                TokenKind::Case => {
                    let cspan = self.advance().span;
                    let pattern = self.parse_expr()?;
                    let body = self.parse_block()?;
                    let span = cspan.merge(body.span);
                    arms.push(MatchArm {
                        pattern,
                        body,
                        span,
                    });
                }
                TokenKind::Otherwise => {
                    self.advance();
                    else_body = Some(self.parse_block()?);
                    break;
                }
                _ => {
                    self.emit_error(
                        "E1061",
                        format!(
                            "expected `case` or `otherwise` inside match body (found {})",
                            self.peek_kind()
                        ),
                        self.peek().span,
                    );
                    self.advance();
                }
            }
            self.consume_optional_semicolon();
        }
        let close = self.expect(
            &TokenKind::RBrace,
            "E1062",
            "expected `}` to close match body",
        )?;
        Some(Stmt::Match {
            value,
            arms,
            else_body,
            span: start.merge(close.span),
        })
    }

    fn parse_repeat_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // repeat
        if matches!(self.peek_kind(), TokenKind::For) {
            self.advance(); // for
            self.expect(
                &TokenKind::Each,
                "E1016",
                "expected `each` after `repeat for`",
            )?;
            let item = self.expect_ident("E1017", "expected loop variable name after `each`")?;
            self.expect(
                &TokenKind::In,
                "E1018",
                "expected `in` after loop variable name",
            )?;
            let iterable = self.parse_expr()?;
            let body = self.parse_block()?;
            let span = start.merge(body.span);
            Some(Stmt::RepeatEach {
                item,
                iterable,
                body,
                span,
            })
        } else if matches!(self.peek_kind(), TokenKind::From) {
            self.advance(); // from
            let from_expr = self.parse_expr()?;
            self.expect(&TokenKind::To, "E1019", "expected `to` in range loop")?;
            let to_expr = self.parse_expr()?;
            let step = if matches!(self.peek_kind(), TokenKind::Step) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            let body = self.parse_block()?;
            let span = start.merge(body.span);
            Some(Stmt::RepeatRange {
                var: None,
                start: from_expr,
                end: to_expr,
                step,
                body,
                span,
            })
        } else if matches!(self.peek_kind(), TokenKind::Ident(_))
            && matches!(self.peek_offset(1).kind, TokenKind::From)
        {
            let var = self.expect_ident("E1020", "expected range variable name")?;
            self.advance(); // from
            let from_expr = self.parse_expr()?;
            self.expect(&TokenKind::To, "E1019", "expected `to` in range loop")?;
            let to_expr = self.parse_expr()?;
            let step = if matches!(self.peek_kind(), TokenKind::Step) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            let body = self.parse_block()?;
            let span = start.merge(body.span);
            Some(Stmt::RepeatRange {
                var: Some(var),
                start: from_expr,
                end: to_expr,
                step,
                body,
                span,
            })
        } else {
            let count = self.parse_expr()?;
            self.expect(
                &TokenKind::Times,
                "E1021",
                "expected `times` after repeat count",
            )?;
            let body = self.parse_block()?;
            let span = start.merge(body.span);
            Some(Stmt::RepeatTimes { count, body, span })
        }
    }

    fn parse_while_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // while
        let condition = self.parse_expr()?;
        let body = self.parse_block()?;
        let span = start.merge(body.span);
        Some(Stmt::While {
            condition,
            body,
            span,
        })
    }

    fn parse_func_decl(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // create
                                         // Treat `a` contextually so users can still name variables/params `a`.
        match self.peek_kind() {
            TokenKind::Ident(word) if word == "a" => {
                self.advance();
            }
            TokenKind::A => {
                self.advance();
            }
            _ => {
                self.emit_error(
                    "E1022",
                    format!("expected `a` after `create` (found {})", self.peek_kind()),
                    self.peek().span,
                );
                return None;
            }
        }
        self.expect(
            &TokenKind::Function,
            "E1023",
            "expected `function` after `create a`",
        )?;
        self.expect(
            &TokenKind::Called,
            "E1024",
            "expected `called` after `function`",
        )?;
        let name = self.expect_ident("E1025", "expected function name after `called`")?;

        let mut params = Vec::new();
        if matches!(self.peek_kind(), TokenKind::With) {
            self.advance();
            loop {
                let pname = self.expect_ident("E1026", "expected parameter name")?;
                let mut ty = None;
                if matches!(self.peek_kind(), TokenKind::Colon) {
                    self.advance();
                    ty = Some(self.parse_type_expr()?);
                }
                let default = if matches!(self.peek_kind(), TokenKind::Assign) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                let pspan = pname.span.merge(self.prev_span());
                params.push(Param {
                    name: pname,
                    ty,
                    default,
                    span: pspan,
                });
                if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::AndKw) {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        let return_type = if matches!(self.peek_kind(), TokenKind::Returns) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        let body = self.parse_block()?;
        let span = start.merge(body.span);
        Some(Stmt::FuncDecl {
            name,
            params,
            return_type,
            body,
            span,
        })
    }

    fn parse_try_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // try
        let try_body = self.parse_block()?;
        let mut end = try_body.span;

        let catch_clause = if matches!(self.peek_kind(), TokenKind::Catch) {
            let cstart = self.advance().span;
            let error_name =
                self.expect_ident("E1027", "expected error variable name after `catch`")?;
            let error_type = if matches!(self.peek_kind(), TokenKind::Colon) {
                self.advance();
                Some(self.parse_type_expr()?)
            } else {
                None
            };
            let body = self.parse_block()?;
            end = body.span;
            Some(CatchClause {
                error_name,
                error_type,
                body,
                span: cstart.merge(end),
            })
        } else {
            None
        };

        let finally_body = if matches!(self.peek_kind(), TokenKind::Finally) {
            self.advance();
            let body = self.parse_block()?;
            end = body.span;
            Some(body)
        } else {
            None
        };

        if catch_clause.is_none() && finally_body.is_none() {
            self.emit_error(
                "E1028",
                "`try` statement must have a `catch` or `finally` block".to_string(),
                start,
            );
            return None;
        }

        Some(Stmt::Try {
            try_body,
            catch_clause,
            finally_body,
            span: start.merge(end),
        })
    }

    fn parse_throw_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // throw
        let value = self.parse_expr()?;
        let span = start.merge(value.span);
        Some(Stmt::Throw { value, span })
    }

    fn parse_return_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // return
        let value = if matches!(
            self.peek_kind(),
            TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof
        ) {
            None
        } else {
            Some(self.parse_expr()?)
        };
        let end = value.as_ref().map_or(start, |v| v.span);
        Some(Stmt::Return {
            value,
            span: start.merge(end),
        })
    }

    fn parse_import_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // import
        let (path, mut end) = match self.peek_kind().clone() {
            TokenKind::Text(s) => {
                let tok = self.advance();
                (s, tok.span)
            }
            TokenKind::Ident(first) => {
                let mut parts = vec![first];
                let mut last_span = self.advance().span;
                while matches!(self.peek_kind(), TokenKind::Dot) {
                    self.advance();
                    let seg = self.expect_ident("E1050", "expected module segment after `.`")?;
                    last_span = seg.span;
                    parts.push(seg.name);
                }
                (parts.join("/"), last_span)
            }
            _ => {
                self.emit_error(
                    "E1051",
                    format!(
                        "expected module path after `import` (found {})",
                        self.peek_kind()
                    ),
                    self.peek().span,
                );
                return None;
            }
        };
        let alias = if matches!(self.peek_kind(), TokenKind::As) {
            self.advance();
            let id = self.expect_ident("E1052", "expected alias identifier after `as`")?;
            end = id.span;
            Some(id)
        } else {
            None
        };
        Some(Stmt::Import {
            path,
            alias,
            span: start.merge(end),
        })
    }

    fn parse_export_stmt(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // export
        let decl = match self.peek_kind() {
            TokenKind::Remember => self.parse_var_decl()?,
            TokenKind::Define => self.parse_const_decl()?,
            TokenKind::Create => self.parse_func_decl()?,
            TokenKind::Class => self.parse_class_decl()?,
            _ => {
                self.emit_error(
                    "E1053",
                    format!(
                        "expected `remember`, `define`, `create`, or `class` after `export` (found {})",
                        self.peek_kind()
                    ),
                    self.peek().span,
                );
                return None;
            }
        };
        let end = match &decl {
            Stmt::VarDecl { span, .. }
            | Stmt::ConstDecl { span, .. }
            | Stmt::FuncDecl { span, .. }
            | Stmt::ClassDecl { span, .. } => *span,
            _ => start,
        };
        Some(Stmt::Export {
            decl: Box::new(decl),
            span: start.merge(end),
        })
    }

    fn parse_class_decl(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // class
        let name = self.expect_ident("E1054", "expected class name after `class`")?;
        let parent = if matches!(self.peek_kind(), TokenKind::Extends) {
            self.advance();
            Some(self.expect_ident("E1055", "expected superclass name after `extends`")?)
        } else {
            None
        };
        self.expect(
            &TokenKind::LBrace,
            "E1056",
            "expected `{` to open class body",
        )?;

        let mut fields = Vec::new();
        let mut constructor = None;
        let mut methods = Vec::new();

        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            self.consume_optional_semicolon();
            if matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
                break;
            }
            match self.peek_kind() {
                TokenKind::Remember => {
                    if let Some(Stmt::VarDecl {
                        name: fname,
                        ty,
                        value,
                        span,
                    }) = self.parse_var_decl()
                    {
                        fields.push(ClassField {
                            name: fname,
                            ty,
                            default: value,
                            span,
                        });
                    }
                }
                TokenKind::Constructor => {
                    let ctok = self.advance();
                    let params = self.parse_optional_param_list()?;
                    let body = self.parse_block()?;
                    let cspan = ctok.span.merge(body.span);
                    constructor = Some(ClassMethod {
                        name: Ident {
                            name: "constructor".to_string(),
                            span: ctok.span,
                        },
                        params,
                        return_type: None,
                        body,
                        span: cspan,
                    });
                }
                TokenKind::Create => {
                    if let Some(Stmt::FuncDecl {
                        name: mname,
                        params,
                        return_type,
                        body,
                        span,
                    }) = self.parse_func_decl()
                    {
                        methods.push(ClassMethod {
                            name: mname,
                            params,
                            return_type,
                            body,
                            span,
                        });
                    }
                }
                _ => {
                    self.emit_error(
                        "E1057",
                        format!(
                            "unexpected token {} inside class body (expected `remember`, `constructor`, or `create`)",
                            self.peek_kind()
                        ),
                        self.peek().span,
                    );
                    self.advance();
                }
            }
            self.consume_optional_semicolon();
        }
        let close = self.expect(
            &TokenKind::RBrace,
            "E1058",
            "expected `}` to close class body",
        )?;
        Some(Stmt::ClassDecl {
            name,
            parent,
            fields,
            constructor,
            methods,
            span: start.merge(close.span),
        })
    }

    fn parse_optional_param_list(&mut self) -> Option<Vec<Param>> {
        let mut params = Vec::new();
        if matches!(self.peek_kind(), TokenKind::With) {
            self.advance();
            loop {
                let pname = self.expect_ident("E1026", "expected parameter name")?;
                let mut ty = None;
                if matches!(self.peek_kind(), TokenKind::Colon) {
                    self.advance();
                    ty = Some(self.parse_type_expr()?);
                }
                let default = if matches!(self.peek_kind(), TokenKind::Assign) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                let pspan = pname.span.merge(self.prev_span());
                params.push(Param {
                    name: pname,
                    ty,
                    default,
                    span: pspan,
                });
                if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::AndKw) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        Some(params)
    }

    fn parse_expr_or_assign_stmt(&mut self) -> Option<Stmt> {
        let expr = self.parse_expr()?;
        if matches!(self.peek_kind(), TokenKind::Assign) {
            self.advance();
            let target = match expr.kind {
                ExprKind::Ident(name) => AssignTarget::Ident(Ident {
                    name,
                    span: expr.span,
                }),
                ExprKind::Index { target, index } => AssignTarget::Index {
                    target,
                    index,
                    span: expr.span,
                },
                ExprKind::Member { target, field } => AssignTarget::Member {
                    target,
                    field,
                    span: expr.span,
                },
                _ => {
                    self.emit_error("E1029", "invalid assignment target".to_string(), expr.span);
                    return None;
                }
            };
            let value = self.parse_expr()?;
            let span = expr.span.merge(value.span);
            Some(Stmt::Update {
                target,
                op: None,
                value,
                span,
            })
        } else {
            let span = expr.span;
            Some(Stmt::Expr { expr, span })
        }
    }

    fn parse_type_expr(&mut self) -> Option<TypeExpr> {
        let ident = self.expect_ident("E1030", "expected type name")?;
        let mut end = ident.span;
        let mut args = Vec::new();
        if matches!(self.peek_kind(), TokenKind::Lt) {
            self.advance();
            loop {
                args.push(self.parse_type_expr()?);
                if matches!(self.peek_kind(), TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            let gt = self.expect(
                &TokenKind::Gt,
                "E1031",
                "expected `>` after generic type arguments",
            )?;
            end = gt.span;
        }
        let nullable = if matches!(self.peek_kind(), TokenKind::Question) {
            end = self.advance().span;
            true
        } else {
            false
        };
        Some(TypeExpr {
            name: ident.name,
            args,
            nullable,
            span: ident.span.merge(end),
        })
    }

    // --- Expression Parsing (Pratt / Precedence Climbing) ---

    fn parse_expr(&mut self) -> Option<Expr> {
        if !self.enter_depth() {
            return None;
        }
        let res = self.parse_binary_expr(1);
        self.leave_depth();
        res
    }

    fn parse_binary_expr(&mut self, min_prec: u8) -> Option<Expr> {
        let mut left = self.parse_unary_expr()?;
        while let Some((op, prec, consume_len, non_assoc)) = self.peek_binary_op() {
            if prec < min_prec {
                break;
            }
            for _ in 0..consume_len {
                self.advance();
            }
            let next_min = prec + 1;
            let right = self.parse_binary_expr(next_min)?;
            let span = left.span.merge(right.span);
            left = Expr::new(
                ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            );
            if non_assoc {
                break;
            }
        }
        Some(left)
    }

    /// Returns `(op, precedence, token_count, non_associative)`.
    fn peek_binary_op(&self) -> Option<(BinOp, u8, usize, bool)> {
        let k0 = &self.peek_offset(0).kind;
        let k1 = &self.peek_offset(1).kind;
        let k2 = &self.peek_offset(2).kind;
        let k3 = &self.peek_offset(3).kind;

        match (k0, k1, k2, k3) {
            // Multi-word English comparison operators
            (TokenKind::Is, TokenKind::NotKw, TokenKind::Equal, TokenKind::To) => {
                Some((BinOp::NotEq, 3, 4, false))
            }
            (TokenKind::Is, TokenKind::Equal, TokenKind::To, _) => Some((BinOp::Eq, 3, 3, false)),
            (TokenKind::Is, TokenKind::Greater, TokenKind::Than, _) => {
                Some((BinOp::Gt, 4, 3, true))
            }
            (TokenKind::Is, TokenKind::Less, TokenKind::Than, _) => Some((BinOp::Lt, 4, 3, true)),
            (TokenKind::Is, TokenKind::At, TokenKind::Least, _) => Some((BinOp::GtEq, 4, 3, true)),
            (TokenKind::Is, TokenKind::At, TokenKind::Most, _) => Some((BinOp::LtEq, 4, 3, true)),
            // Multi-word English arithmetic operators
            (TokenKind::Multiplied, TokenKind::By, _, _) => Some((BinOp::Mul, 6, 2, false)),
            (TokenKind::Divided, TokenKind::By, _, _) => Some((BinOp::Div, 6, 2, false)),
            (TokenKind::Remainder, TokenKind::Of, _, _) => Some((BinOp::Rem, 6, 2, false)),
            // Single-word English & symbolic operators
            (TokenKind::OrKw | TokenKind::OrOr, _, _, _) => Some((BinOp::Or, 1, 1, false)),
            (TokenKind::AndKw | TokenKind::AndAnd, _, _, _) => Some((BinOp::And, 2, 1, false)),
            (TokenKind::EqEq, _, _, _) => Some((BinOp::Eq, 3, 1, false)),
            (TokenKind::NotEq, _, _, _) => Some((BinOp::NotEq, 3, 1, false)),
            (TokenKind::Lt, _, _, _) => Some((BinOp::Lt, 4, 1, true)),
            (TokenKind::LtEq, _, _, _) => Some((BinOp::LtEq, 4, 1, true)),
            (TokenKind::Gt, _, _, _) => Some((BinOp::Gt, 4, 1, true)),
            (TokenKind::GtEq, _, _, _) => Some((BinOp::GtEq, 4, 1, true)),
            (TokenKind::PlusKw | TokenKind::Plus, _, _, _) => Some((BinOp::Add, 5, 1, false)),
            (TokenKind::MinusKw | TokenKind::Minus, _, _, _) => Some((BinOp::Sub, 5, 1, false)),
            (TokenKind::Star, _, _, _) => Some((BinOp::Mul, 6, 1, false)),
            (TokenKind::Slash, _, _, _) => Some((BinOp::Div, 6, 1, false)),
            (TokenKind::Percent, _, _, _) => Some((BinOp::Rem, 6, 1, false)),
            _ => None,
        }
    }

    fn parse_unary_expr(&mut self) -> Option<Expr> {
        match self.peek_kind() {
            TokenKind::Minus => {
                let tok = self.advance();
                let operand = self.parse_unary_expr()?;
                let span = tok.span.merge(operand.span);
                Some(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Neg,
                        operand: Box::new(operand),
                    },
                    span,
                ))
            }
            TokenKind::NotKw | TokenKind::Bang => {
                let tok = self.advance();
                let operand = self.parse_unary_expr()?;
                let span = tok.span.merge(operand.span);
                Some(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Not,
                        operand: Box::new(operand),
                    },
                    span,
                ))
            }
            TokenKind::Await => {
                let tok = self.advance();
                let inner = self.parse_unary_expr()?;
                let span = tok.span.merge(inner.span);
                Some(Expr::new(ExprKind::Await(Box::new(inner)), span))
            }
            _ => self.parse_postfix_expr(),
        }
    }

    fn parse_postfix_expr(&mut self) -> Option<Expr> {
        let mut expr = self.parse_primary_expr()?;
        loop {
            match self.peek_kind() {
                TokenKind::Dot => {
                    self.advance();
                    let field =
                        self.expect_ident("E1032", "expected field or method name after `.`")?;
                    let span = expr.span.merge(field.span);
                    expr = Expr::new(
                        ExprKind::Member {
                            target: Box::new(expr),
                            field,
                        },
                        span,
                    );
                }
                TokenKind::LBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    let close =
                        self.expect(&TokenKind::RBracket, "E1033", "expected `]` after index")?;
                    let span = expr.span.merge(close.span);
                    expr = Expr::new(
                        ExprKind::Index {
                            target: Box::new(expr),
                            index: Box::new(index),
                        },
                        span,
                    );
                }
                TokenKind::LParen => {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.peek_kind(), TokenKind::RParen) {
                        loop {
                            args.push(self.parse_call_arg(false)?);
                            if matches!(self.peek_kind(), TokenKind::Comma) {
                                self.advance();
                                if matches!(self.peek_kind(), TokenKind::RParen) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    let close = self.expect(
                        &TokenKind::RParen,
                        "E1034",
                        "expected `)` after call arguments",
                    )?;
                    let span = expr.span.merge(close.span);
                    expr = Expr::new(
                        ExprKind::Call {
                            callee: Box::new(expr),
                            args,
                        },
                        span,
                    );
                }
                TokenKind::Using => {
                    self.advance();
                    let mut args = Vec::new();
                    loop {
                        args.push(self.parse_call_arg(true)?);
                        if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::AndKw) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let end = args.last().map_or(expr.span, |a| a.span);
                    let span = expr.span.merge(end);
                    expr = Expr::new(
                        ExprKind::Call {
                            callee: Box::new(expr),
                            args,
                        },
                        span,
                    );
                }
                _ => break,
            }
        }
        Some(expr)
    }

    fn parse_call_arg(&mut self, stop_at_and: bool) -> Option<CallArg> {
        let name = if matches!(self.peek_kind(), TokenKind::Ident(_))
            && matches!(self.peek_offset(1).kind, TokenKind::Assign)
        {
            let id = self.expect_ident("E1035", "expected named argument identifier")?;
            self.advance(); // =
            Some(id)
        } else {
            None
        };
        // In `fn using a and b`, `and` separates arguments rather than acting as logical AND.
        let value = if stop_at_and {
            self.parse_binary_expr(3)?
        } else {
            self.parse_expr()?
        };
        let span = name
            .as_ref()
            .map_or(value.span, |n| n.span.merge(value.span));
        Some(CallArg { name, value, span })
    }

    fn parse_primary_expr(&mut self) -> Option<Expr> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Int(v) => {
                self.advance();
                Some(Expr::new(ExprKind::Int(v), tok.span))
            }
            TokenKind::Number(v) => {
                self.advance();
                Some(Expr::new(ExprKind::Number(v), tok.span))
            }
            TokenKind::Text(s) => {
                self.advance();
                Some(Expr::new(ExprKind::Text(s), tok.span))
            }
            TokenKind::Char(c) => {
                self.advance();
                Some(Expr::new(ExprKind::Char(c), tok.span))
            }
            TokenKind::True => {
                self.advance();
                Some(Expr::new(ExprKind::Bool(true), tok.span))
            }
            TokenKind::False => {
                self.advance();
                Some(Expr::new(ExprKind::Bool(false), tok.span))
            }
            TokenKind::Null => {
                self.advance();
                Some(Expr::new(ExprKind::Null, tok.span))
            }
            TokenKind::This => {
                self.advance();
                Some(Expr::new(ExprKind::This, tok.span))
            }
            TokenKind::New => {
                self.advance();
                let class_name = self.expect_ident("E1059", "expected class name after `new`")?;
                let mut end = class_name.span;
                let mut args = Vec::new();
                if matches!(self.peek_kind(), TokenKind::LParen) {
                    self.advance();
                    if !matches!(self.peek_kind(), TokenKind::RParen) {
                        loop {
                            args.push(self.parse_call_arg(false)?);
                            if matches!(self.peek_kind(), TokenKind::Comma) {
                                self.advance();
                                if matches!(self.peek_kind(), TokenKind::RParen) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    let close = self.expect(
                        &TokenKind::RParen,
                        "E1060",
                        "expected `)` after constructor args",
                    )?;
                    end = close.span;
                } else if matches!(self.peek_kind(), TokenKind::Using) {
                    self.advance();
                    loop {
                        args.push(self.parse_call_arg(true)?);
                        if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::AndKw) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    if let Some(last) = args.last() {
                        end = last.span;
                    }
                }
                Some(Expr::new(
                    ExprKind::New { class_name, args },
                    tok.span.merge(end),
                ))
            }
            TokenKind::Ident(name) => {
                self.advance();
                Some(Expr::new(ExprKind::Ident(name), tok.span))
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expr()?;
                let close =
                    self.expect(&TokenKind::RParen, "E1036", "expected `)` after expression")?;
                Some(Expr::new(
                    ExprKind::Group(Box::new(inner)),
                    tok.span.merge(close.span),
                ))
            }
            TokenKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RBracket) {
                    loop {
                        items.push(self.parse_expr()?);
                        if matches!(self.peek_kind(), TokenKind::Comma) {
                            self.advance();
                            if matches!(self.peek_kind(), TokenKind::RBracket) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                let close = self.expect(
                    &TokenKind::RBracket,
                    "E1037",
                    "expected `]` after list literal",
                )?;
                Some(Expr::new(ExprKind::List(items), tok.span.merge(close.span)))
            }
            TokenKind::LBrace => {
                self.advance();
                let mut entries = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RBrace) {
                    loop {
                        let key = self.parse_expr()?;
                        self.expect(&TokenKind::Colon, "E1038", "expected `:` after map key")?;
                        let val = self.parse_expr()?;
                        entries.push((key, val));
                        if matches!(self.peek_kind(), TokenKind::Comma) {
                            self.advance();
                            if matches!(self.peek_kind(), TokenKind::RBrace) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                let close = self.expect(
                    &TokenKind::RBrace,
                    "E1039",
                    "expected `}` after map literal",
                )?;
                Some(Expr::new(
                    ExprKind::Map(entries),
                    tok.span.merge(close.span),
                ))
            }
            _ => {
                self.emit_error(
                    "E1040",
                    format!("expected expression (found {})", tok.kind),
                    tok.span,
                );
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whitespace_independent_if() {
        let a = parse(r#"if age is at least 18 { show "Eligible" }"#);
        let b = parse(
            r#"
            if age is at least 18 {
                show "Eligible"
            }
        "#,
        );
        assert!(a.diagnostics.is_empty(), "{:?}", a.diagnostics);
        assert!(b.diagnostics.is_empty(), "{:?}", b.diagnostics);
        assert_eq!(a.program.statements.len(), b.program.statements.len());
    }

    #[test]
    fn parses_function_and_using_call() {
        let src = r#"
            create a function called add with first_number and second_number {
                return first_number plus second_number
            }
            remember result as add using 10 and 20
            show result
        "#;
        let out = parse(src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(out.program.statements.len(), 3);
    }

    #[test]
    fn parses_precedence_correctly() {
        let out = parse("remember x as 1 plus 2 multiplied by 3");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        match &out.program.statements[0] {
            Stmt::VarDecl { value, .. } => match &value.kind {
                ExprKind::Binary {
                    op: BinOp::Add,
                    right,
                    ..
                } => {
                    assert!(matches!(
                        right.kind,
                        ExprKind::Binary { op: BinOp::Mul, .. }
                    ));
                }
                other => panic!("unexpected expr: {other:?}"),
            },
            other => panic!("unexpected stmt: {other:?}"),
        }
    }

    #[test]
    fn reports_missing_closing_brace() {
        let out = parse("if true { show 1");
        assert!(!out.diagnostics.is_empty());
    }
}
