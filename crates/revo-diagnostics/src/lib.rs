//! Structured diagnostics and Miette rendering for REVOLANG.

use miette::{Diagnostic, LabeledSpan, NamedSource, Report, Severity as MietteSeverity};
use revo_source::{SourceFile, Span};
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Diagnostic severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    /// Hard error that stops compilation or execution.
    Error,
    /// Non-fatal warning.
    Warning,
    /// Informational hint.
    Info,
}

/// Phase that produced a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticPhase {
    /// Lexical analysis.
    Lexer,
    /// Parsing.
    Parser,
    /// Semantic analysis and type checking.
    Semantic,
    /// Runtime execution.
    Runtime,
}

/// A structured REVOLANG diagnostic with source span and optional help note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
#[error("{message}")]
pub struct RevoDiagnostic {
    /// Unique error code (e.g. `E1001`).
    pub code: String,
    /// Phase that emitted the diagnostic.
    pub phase: DiagnosticPhase,
    /// Severity level.
    pub severity: Severity,
    /// Primary human-readable message.
    pub message: String,
    /// Primary source span.
    pub span: Span,
    /// Optional label displayed next to the span.
    pub label: Option<String>,
    /// Optional actionable hint.
    pub help: Option<String>,
}

impl RevoDiagnostic {
    /// Create a new error diagnostic.
    pub fn error(
        code: impl Into<String>,
        phase: DiagnosticPhase,
        message: impl Into<String>,
        span: Span,
    ) -> Self {
        Self {
            code: code.into(),
            phase,
            severity: Severity::Error,
            message: message.into(),
            span,
            label: None,
            help: None,
        }
    }

    /// Create a new warning diagnostic.
    pub fn warning(
        code: impl Into<String>,
        phase: DiagnosticPhase,
        message: impl Into<String>,
        span: Span,
    ) -> Self {
        Self {
            code: code.into(),
            phase,
            severity: Severity::Warning,
            message: message.into(),
            span,
            label: None,
            help: None,
        }
    }

    /// Attach a span label.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Attach a help suggestion.
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Render this diagnostic with Miette using the given source file.
    pub fn render(&self, source: &SourceFile) -> String {
        let severity = match self.severity {
            Severity::Error => MietteSeverity::Error,
            Severity::Warning => MietteSeverity::Warning,
            Severity::Info => MietteSeverity::Advice,
        };
        let label_text = self.label.clone().unwrap_or_else(|| self.message.clone());
        let start = self.span.start.min(source.text.len());
        let len = self.span.end.min(source.text.len()).saturating_sub(start);
        let span = LabeledSpan::new(
            Some(label_text),
            start,
            len.max(usize::from(!source.text.is_empty())),
        );
        let rendered = RenderedDiagnostic {
            code: self.code.clone(),
            severity,
            message: self.message.clone(),
            help: self.help.clone(),
            labels: vec![span],
        };
        let report = Report::new(rendered)
            .with_source_code(NamedSource::new(source.name.clone(), source.text.clone()));
        format!("{report:?}")
    }
}

#[derive(Debug)]
struct RenderedDiagnostic {
    code: String,
    severity: MietteSeverity,
    message: String,
    help: Option<String>,
    labels: Vec<LabeledSpan>,
}

impl fmt::Display for RenderedDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RenderedDiagnostic {}

impl Diagnostic for RenderedDiagnostic {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(&self.code))
    }

    fn severity(&self) -> Option<MietteSeverity> {
        Some(self.severity)
    }

    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.help
            .as_ref()
            .map(|h| Box::new(h) as Box<dyn fmt::Display + 'a>)
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        Some(Box::new(self.labels.iter().cloned()))
    }
}

/// Format multiple diagnostics against a source file.
pub fn render_all(diagnostics: &[RevoDiagnostic], source: &SourceFile) -> String {
    diagnostics
        .iter()
        .map(|d| d.render(source))
        .collect::<Vec<_>>()
        .join("\n")
}
