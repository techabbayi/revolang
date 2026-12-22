//! Deterministic curly-brace formatter for REVOLANG (`.revo`) source files.

/// Format REVOLANG source code using 4-space indentation, trimmed trailing whitespace,
/// preserved comments and strings, and a single trailing newline.
pub fn format_source(source: &str) -> String {
    let mut out = Vec::new();
    let mut indent: usize = 0;
    let indent_unit = "    ";
    let mut prev_blank = false;

    for raw_line in source.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if !out.is_empty() && !prev_blank {
                out.push(String::new());
            }
            prev_blank = true;
            continue;
        }
        prev_blank = false;

        let leading_closes = count_leading_closes(trimmed);
        let effective_indent = indent.saturating_sub(leading_closes);
        out.push(format!(
            "{}{}",
            indent_unit.repeat(effective_indent),
            trimmed
        ));

        let (opens, closes) = count_braces_outside_strings_and_comments(trimmed);
        indent = indent.saturating_add(opens).saturating_sub(closes);
    }

    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    let mut result = out.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    result
}

fn count_leading_closes(line: &str) -> usize {
    line.chars().take_while(|&c| c == '}').count()
}

fn count_braces_outside_strings_and_comments(line: &str) -> (usize, usize) {
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut chars = line.chars().peekable();
    let mut in_str = false;
    let mut in_char = false;
    let mut escape = false;

    while let Some(c) = chars.next() {
        if escape {
            escape = false;
            continue;
        }
        if in_str {
            if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        if in_char {
            if c == '\\' {
                escape = true;
            } else if c == '\'' {
                in_char = false;
            }
            continue;
        }
        if c == '#' {
            break;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        match c {
            '"' => in_str = true,
            '\'' => in_char = true,
            '{' => opens += 1,
            '}' => closes += 1,
            _ => {}
        }
    }
    (opens, closes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_nested_blocks_deterministically() {
        let ugly = "if true {\nshow \"hi\"\n  if false {\n   show \"no\"\n}\n}\n\n\n";
        let expected =
            "if true {\n    show \"hi\"\n    if false {\n        show \"no\"\n    }\n}\n";
        let once = format_source(ugly);
        assert_eq!(once, expected);
        assert_eq!(format_source(&once), once); // idempotent
    }

    #[test]
    fn ignores_braces_inside_strings_and_comments() {
        let src = "remember s as \"{{{\"\n# comment }\nshow s\n";
        assert_eq!(format_source(src), src);
    }
}
