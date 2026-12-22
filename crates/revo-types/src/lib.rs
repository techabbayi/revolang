//! Core type definitions and compatibility rules for REVOLANG v0.1.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Static type representation used by the semantic analyzer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Type {
    /// 64-bit signed integer (`Integer`).
    Integer,
    /// 64-bit IEEE 754 floating-point number (`Number`).
    Number,
    /// UTF-8 string (`Text`).
    Text,
    /// Unicode scalar character (`Character`).
    Char,
    /// Boolean (`Boolean`).
    Boolean,
    /// Explicit null (`Null`).
    Null,
    /// Dynamic list (`List<T>`).
    List(Box<Type>),
    /// Key-value map (`Map<K, V>`).
    Map(Box<Type>, Box<Type>),
    /// Nullable wrapper (`T?`).
    Nullable(Box<Type>),
    /// Callable function signature.
    Function {
        /// Parameter types.
        params: Vec<Type>,
        /// Return type.
        ret: Box<Type>,
    },
    /// Error object caught by `catch`.
    Error,
    /// Opt-in dynamic type (`Any`) or unannotated parameter type.
    Any,
    /// Sentinel used after emitting a type error to prevent cascading errors.
    Unknown,
}

impl Type {
    /// Returns `true` if a value of type `self` may be assigned to a slot of type `target`.
    ///
    /// REVOLANG forbids silent coercions (e.g., `Integer` is NOT implicitly `Text` or `Number`).
    pub fn is_assignable_to(&self, target: &Type) -> bool {
        if self == target {
            return true;
        }
        match (self, target) {
            (Type::Unknown, _) | (_, Type::Unknown) => true,
            (Type::Any, _) | (_, Type::Any) => true,
            (Type::Null, Type::Nullable(_)) => true,
            (inner, Type::Nullable(t)) => inner.is_assignable_to(t),
            (Type::List(a), Type::List(b)) => a.is_assignable_to(b),
            (Type::Map(k1, v1), Type::Map(k2, v2)) => {
                k1.is_assignable_to(k2) && v1.is_assignable_to(v2)
            }
            _ => false,
        }
    }

    /// Returns `true` if this type represents a numeric value (`Integer` or `Number`).
    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::Integer | Type::Number)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Integer => write!(f, "Integer"),
            Type::Number => write!(f, "Number"),
            Type::Text => write!(f, "Text"),
            Type::Char => write!(f, "Character"),
            Type::Boolean => write!(f, "Boolean"),
            Type::Null => write!(f, "Null"),
            Type::List(t) => write!(f, "List<{t}>"),
            Type::Map(k, v) => write!(f, "Map<{k}, {v}>"),
            Type::Nullable(t) => write!(f, "{t}?"),
            Type::Function { params, ret } => {
                let ps: Vec<String> = params.iter().map(ToString::to_string).collect();
                write!(f, "Function({}) -> {ret}", ps.join(", "))
            }
            Type::Error => write!(f, "Error"),
            Type::Any => write!(f, "Any"),
            Type::Unknown => write!(f, "<unknown>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_silent_coercions() {
        assert!(!Type::Integer.is_assignable_to(&Type::Text));
        assert!(!Type::Integer.is_assignable_to(&Type::Number));
        assert!(!Type::Text.is_assignable_to(&Type::Boolean));
        assert!(Type::Null.is_assignable_to(&Type::Nullable(Box::new(Type::Text))));
        assert!(!Type::Null.is_assignable_to(&Type::Text));
    }
}
