//! Multi-file module resolver with circular dependency detection and diamond deduplication.

use revo_ast::{Program, Stmt};
use revo_diagnostics::RevoDiagnostic;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors returned during module resolution or loading.
#[derive(Debug, Error)]
pub enum ModuleError {
    /// Target module file could not be found or read.
    #[error("failed to load module `{path}`: {source}")]
    Io {
        /// Resolved path string.
        path: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// Circular dependency detected in the import graph.
    #[error("circular module dependency detected: {cycle}")]
    CircularDependency {
        /// Human-readable cycle chain.
        cycle: String,
    },
    /// Syntax errors inside an imported module.
    #[error("parse error(s) in module `{module}`: {count} diagnostic(s)")]
    ParseErrors {
        /// Module path.
        module: String,
        /// Diagnostics emitted.
        diagnostics: Vec<RevoDiagnostic>,
        /// Error count.
        count: usize,
    },
}

/// Load an entry `.revo` file and recursively resolve all `import` statements.
///
/// Exported declarations (`export ...`) from imported modules are merged into the resulting
/// program in topological dependency order, with diamond imports loaded exactly once and
/// circular dependencies rejected cleanly.
pub fn load_program_with_imports(entry_path: &Path) -> Result<Program, ModuleError> {
    let mut loader = ModuleLoader {
        loading: Vec::new(),
        loaded: HashSet::new(),
        merged_stmts: Vec::new(),
    };
    loader.load_file(entry_path, true)?;
    let span = loader
        .merged_stmts
        .first()
        .zip(loader.merged_stmts.last())
        .map(|(_, _)| revo_source::Span::default())
        .unwrap_or_default();
    Ok(Program {
        statements: loader.merged_stmts,
        span,
    })
}

struct ModuleLoader {
    loading: Vec<PathBuf>,
    loaded: HashSet<PathBuf>,
    merged_stmts: Vec<Stmt>,
}

impl ModuleLoader {
    fn resolve_path(from_file: &Path, import_spec: &str) -> PathBuf {
        let base_dir = from_file.parent().unwrap_or_else(|| Path::new("."));
        let mut candidate = base_dir.join(import_spec);
        if candidate.extension().is_none() {
            candidate.set_extension("revo");
        }
        candidate
    }

    fn canonical_or_clean(path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn load_file(&mut self, path: &Path, is_entry: bool) -> Result<(), ModuleError> {
        let canon = Self::canonical_or_clean(path);
        if self.loaded.contains(&canon) {
            return Ok(());
        }
        if let Some(pos) = self.loading.iter().position(|p| p == &canon) {
            let mut cycle_parts: Vec<String> = self.loading[pos..]
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            cycle_parts.push(canon.display().to_string());
            return Err(ModuleError::CircularDependency {
                cycle: cycle_parts.join(" -> "),
            });
        }

        let source = std::fs::read_to_string(&canon).map_err(|source| ModuleError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let parsed = revo_parser::parse(&source);
        if !parsed.diagnostics.is_empty() {
            let count = parsed.diagnostics.len();
            return Err(ModuleError::ParseErrors {
                module: path.display().to_string(),
                diagnostics: parsed.diagnostics,
                count,
            });
        }

        self.loading.push(canon.clone());
        let mut local_stmts = Vec::new();
        for stmt in parsed.program.statements {
            match stmt {
                Stmt::Import { path: imp_path, .. } => {
                    let target = Self::resolve_path(&canon, &imp_path);
                    self.load_file(&target, false)?;
                }
                Stmt::Export { decl, .. } => {
                    local_stmts.push(*decl);
                }
                other if is_entry => {
                    local_stmts.push(other);
                }
                // Non-exported declarations in imported modules remain private to that module.
                _ => {}
            }
        }
        self.loading.pop();
        self.loaded.insert(canon);
        self.merged_stmts.extend(local_stmts);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_exported_symbols_and_detects_cycles() {
        let dir = std::env::temp_dir().join("revo_module_test_v2");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let lib = dir.join("math_lib.revo");
        let main = dir.join("main.revo");
        std::fs::write(
            &lib,
            "remember private_secret as 99\nexport create a function called double with x { return x multiplied by 2 }\n",
        )
        .unwrap();
        std::fs::write(&main, "import math_lib\nshow double using 21\n").unwrap();

        let prog = load_program_with_imports(&main).unwrap();
        assert_eq!(prog.statements.len(), 2); // double + show (private_secret excluded!)

        // Circular dependency detection test
        let a = dir.join("a.revo");
        let b = dir.join("b.revo");
        std::fs::write(&a, "import b\n").unwrap();
        std::fs::write(&b, "import a\n").unwrap();
        let err = load_program_with_imports(&a).unwrap_err();
        assert!(matches!(err, ModuleError::CircularDependency { .. }));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
