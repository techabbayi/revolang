//! Shared REVOLANG Standard Library (`core`, `text`, `math`, `collections`, `time`, `json`, `files`, `paths`, `environment`).

use revo_runtime::{Capabilities, RuntimeError, Value};
use revo_source::Span;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Complete list of built-in standard library function names exposed in every scope.
pub const STDLIB_FUNCTIONS: &[&str] = &[
    // core
    "length",
    "to_text",
    "to_integer",
    "to_number",
    "type_of",
    // collections
    "push",
    "pop",
    "keys",
    "values",
    "contains",
    "range",
    "reverse",
    "sort",
    "slice",
    // text
    "uppercase",
    "lowercase",
    "trim",
    "split",
    "join",
    "replace",
    "starts_with",
    "ends_with",
    "substring",
    // math
    "abs",
    "sqrt",
    "floor",
    "ceil",
    "round",
    "min",
    "max",
    "pow",
    "sin",
    "cos",
    // time
    "unix_timestamp_ms",
    // json
    "json_parse",
    "json_stringify",
    // paths & files (capability-gated)
    "path_join",
    "path_exists",
    "file_read",
    "file_write",
    "file_append",
    "file_write_atomic",
    "file_delete",
    "dir_list",
    // environment (capability-gated)
    "env_get",
    // random
    "random_int",
    "random_number",
    // date
    "date_today",
    "datetime_now",
    // csv
    "csv_parse",
    "csv_stringify",
    // http (capability-gated)
    "http_get",
    // collections (functional helpers)
    "unique",
    "zip",
    // encoding & crypto (OS-backed FIPS SHA-256)
    "base64_encode",
    "base64_decode",
    "sha256",
    "constant_time_eq",
    "is_safe_url",
    // math/collection & concurrency helpers
    "list_sum",
    "list_avg",
    "flatten",
    "chunk",
    "task_sleep",
];

/// Dispatch a standard library function call with capability enforcement.
pub fn call_stdlib(
    name: &str,
    args: Vec<Value>,
    caps: &Capabilities,
    span: Span,
) -> Result<Value, RuntimeError> {
    match name {
        // ---- core ----
        "length" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(s) => Ok(Value::Integer(s.chars().count() as i64)),
                Value::List(l) => Ok(Value::Integer(l.borrow().len() as i64)),
                Value::Map(m) => Ok(Value::Integer(m.borrow().len() as i64)),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "to_text" => {
            expect_argc(name, &args, 1, span)?;
            Ok(Value::Text(args[0].to_string()))
        }
        "to_integer" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Integer(n) => Ok(Value::Integer(*n)),
                Value::Number(n) => Ok(Value::Integer(*n as i64)),
                Value::Text(s) => s.trim().parse::<i64>().map(Value::Integer).map_err(|_| {
                    RuntimeError::new("ValueError", format!("cannot parse `{s}` as Integer"), span)
                }),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "to_number" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Integer(n) => Ok(Value::Number(*n as f64)),
                Value::Number(n) => Ok(Value::Number(*n)),
                Value::Text(s) => s.trim().parse::<f64>().map(Value::Number).map_err(|_| {
                    RuntimeError::new("ValueError", format!("cannot parse `{s}` as Number"), span)
                }),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "type_of" => {
            expect_argc(name, &args, 1, span)?;
            Ok(Value::Text(args[0].type_name().to_string()))
        }

        // ---- collections ----
        "push" => {
            expect_argc(name, &args, 2, span)?;
            match &args[0] {
                Value::List(list) => {
                    list.borrow_mut().push(args[1].clone());
                    Ok(args[0].clone())
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "pop" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => Ok(list.borrow_mut().pop().unwrap_or(Value::Null)),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "keys" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Map(map) => {
                    let ks: Vec<Value> = map.borrow().keys().cloned().map(Value::Text).collect();
                    Ok(Value::List(Rc::new(RefCell::new(ks))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "values" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Map(map) => {
                    let vs: Vec<Value> = map.borrow().values().cloned().collect();
                    Ok(Value::List(Rc::new(RefCell::new(vs))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "contains" => {
            expect_argc(name, &args, 2, span)?;
            match &args[0] {
                Value::List(list) => Ok(Value::Boolean(
                    list.borrow().iter().any(|x| x.equals(&args[1])),
                )),
                Value::Map(map) => Ok(Value::Boolean(
                    map.borrow().contains_key(&args[1].to_string()),
                )),
                Value::Text(s) => Ok(Value::Boolean(s.contains(&args[1].to_string()))),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "range" => match args.as_slice() {
            [Value::Integer(start), Value::Integer(end)] => {
                let items: Vec<Value> = (*start..*end).map(Value::Integer).collect();
                Ok(Value::List(Rc::new(RefCell::new(items))))
            }
            _ => Err(arg_err("`range` expects (Integer, Integer)", span)),
        },
        "reverse" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let mut out = list.borrow().clone();
                    out.reverse();
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                Value::Text(s) => Ok(Value::Text(s.chars().rev().collect())),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "sort" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let mut out = list.borrow().clone();
                    out.sort_by(|a, b| match (a, b) {
                        (Value::Integer(x), Value::Integer(y)) => x.cmp(y),
                        (Value::Number(x), Value::Number(y)) => {
                            x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        _ => a.to_string().cmp(&b.to_string()),
                    });
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "slice" => match args.as_slice() {
            [Value::List(list), Value::Integer(start), Value::Integer(end)] => {
                let items = list.borrow();
                let s = (*start).max(0) as usize;
                let e = (*end).max(0).min(items.len() as i64) as usize;
                let out = if s <= e && s <= items.len() {
                    items[s..e].to_vec()
                } else {
                    Vec::new()
                };
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            _ => Err(arg_err("`slice` expects (List, Integer, Integer)", span)),
        },

        // ---- text ----
        "uppercase" => match args.as_slice() {
            [Value::Text(s)] => Ok(Value::Text(s.to_uppercase())),
            _ => Err(arg_err("`uppercase` expects (Text)", span)),
        },
        "lowercase" => match args.as_slice() {
            [Value::Text(s)] => Ok(Value::Text(s.to_lowercase())),
            _ => Err(arg_err("`lowercase` expects (Text)", span)),
        },
        "trim" => match args.as_slice() {
            [Value::Text(s)] => Ok(Value::Text(s.trim().to_string())),
            _ => Err(arg_err("`trim` expects (Text)", span)),
        },
        "split" => match args.as_slice() {
            [Value::Text(s), Value::Text(sep)] => {
                let parts: Vec<Value> = s
                    .split(sep.as_str())
                    .map(|p| Value::Text(p.to_string()))
                    .collect();
                Ok(Value::List(Rc::new(RefCell::new(parts))))
            }
            _ => Err(arg_err("`split` expects (Text, Text)", span)),
        },
        "join" => match args.as_slice() {
            [Value::List(list), Value::Text(sep)] => {
                let parts: Vec<String> = list.borrow().iter().map(ToString::to_string).collect();
                Ok(Value::Text(parts.join(sep)))
            }
            _ => Err(arg_err("`join` expects (List, Text)", span)),
        },
        "replace" => match args.as_slice() {
            [Value::Text(s), Value::Text(from), Value::Text(to)] => {
                Ok(Value::Text(s.replace(from.as_str(), to.as_str())))
            }
            _ => Err(arg_err("`replace` expects (Text, Text, Text)", span)),
        },
        "starts_with" => match args.as_slice() {
            [Value::Text(s), Value::Text(prefix)] => {
                Ok(Value::Boolean(s.starts_with(prefix.as_str())))
            }
            _ => Err(arg_err("`starts_with` expects (Text, Text)", span)),
        },
        "ends_with" => match args.as_slice() {
            [Value::Text(s), Value::Text(suffix)] => {
                Ok(Value::Boolean(s.ends_with(suffix.as_str())))
            }
            _ => Err(arg_err("`ends_with` expects (Text, Text)", span)),
        },
        "substring" => match args.as_slice() {
            [Value::Text(s), Value::Integer(start), Value::Integer(end)] => {
                let st = (*start).max(0) as usize;
                let en = (*end).max(st as i64) as usize;
                let sub: String = s.chars().skip(st).take(en - st).collect();
                Ok(Value::Text(sub))
            }
            _ => Err(arg_err(
                "`substring` expects (Text, Integer, Integer)",
                span,
            )),
        },

        // ---- math ----
        "abs" => match args.as_slice() {
            [Value::Integer(n)] => n
                .checked_abs()
                .map(Value::Integer)
                .ok_or_else(|| RuntimeError::new("OverflowError", "`abs` overflowed", span)),
            [Value::Number(n)] => Ok(Value::Number(n.abs())),
            _ => Err(arg_err("`abs` expects 1 numeric value", span)),
        },
        "sqrt" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Number(n.sqrt())),
            [Value::Integer(n)] => Ok(Value::Number((*n as f64).sqrt())),
            _ => Err(arg_err("`sqrt` expects 1 numeric value", span)),
        },
        "floor" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Integer(n.floor() as i64)),
            _ => Err(arg_err("`floor` expects (Number)", span)),
        },
        "ceil" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Integer(n.ceil() as i64)),
            _ => Err(arg_err("`ceil` expects (Number)", span)),
        },
        "round" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Integer(n.round() as i64)),
            _ => Err(arg_err("`round` expects (Number)", span)),
        },
        "min" => match args.as_slice() {
            [Value::Integer(a), Value::Integer(b)] => Ok(Value::Integer((*a).min(*b))),
            [Value::Number(a), Value::Number(b)] => Ok(Value::Number(a.min(*b))),
            _ => Err(arg_err("`min` expects 2 matching numbers", span)),
        },
        "max" => match args.as_slice() {
            [Value::Integer(a), Value::Integer(b)] => Ok(Value::Integer((*a).max(*b))),
            [Value::Number(a), Value::Number(b)] => Ok(Value::Number(a.max(*b))),
            _ => Err(arg_err("`max` expects 2 matching numbers", span)),
        },
        "pow" => match args.as_slice() {
            [Value::Integer(base), Value::Integer(exp)] => {
                if *exp < 0 {
                    return Ok(Value::Number((*base as f64).powf(*exp as f64)));
                }
                base.checked_pow(*exp as u32)
                    .map(Value::Integer)
                    .ok_or_else(|| RuntimeError::new("OverflowError", "`pow` overflowed", span))
            }
            [Value::Number(base), Value::Number(exp)] => Ok(Value::Number(base.powf(*exp))),
            _ => Err(arg_err("`pow` expects 2 matching numbers", span)),
        },
        "sin" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Number(n.sin())),
            [Value::Integer(n)] => Ok(Value::Number((*n as f64).sin())),
            _ => Err(arg_err("`sin` expects 1 numeric value", span)),
        },
        "cos" => match args.as_slice() {
            [Value::Number(n)] => Ok(Value::Number(n.cos())),
            [Value::Integer(n)] => Ok(Value::Number((*n as f64).cos())),
            _ => Err(arg_err("`cos` expects 1 numeric value", span)),
        },

        // ---- time ----
        "unix_timestamp_ms" => {
            expect_argc(name, &args, 0, span)?;
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            Ok(Value::Integer(ms))
        }

        // ---- json ----
        "json_parse" => match args.as_slice() {
            [Value::Text(s)] => {
                let parsed: serde_json::Value = serde_json::from_str(s).map_err(|e| {
                    RuntimeError::new("JsonError", format!("invalid JSON: {e}"), span)
                })?;
                Ok(json_to_value(parsed))
            }
            _ => Err(arg_err("`json_parse` expects (Text)", span)),
        },
        "json_stringify" => {
            expect_argc(name, &args, 1, span)?;
            let jv = value_to_json(&args[0]);
            serde_json::to_string(&jv).map(Value::Text).map_err(|e| {
                RuntimeError::new("JsonError", format!("JSON serialize failed: {e}"), span)
            })
        }

        // ---- paths & files (capability-gated) ----
        "path_join" => match args.as_slice() {
            [Value::Text(a), Value::Text(b)] => {
                let mut pb = PathBuf::from(a);
                pb.push(b);
                Ok(Value::Text(pb.to_string_lossy().into_owned()))
            }
            _ => Err(arg_err("`path_join` expects (Text, Text)", span)),
        },
        "path_exists" => {
            if !caps.allow_fs_read {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "filesystem read capability (`fs.read`) is denied",
                    span,
                ));
            }
            match args.as_slice() {
                [Value::Text(p)] => Ok(Value::Boolean(Path::new(p).exists())),
                _ => Err(arg_err("`path_exists` expects (Text)", span)),
            }
        }
        "file_read" => {
            if !caps.allow_fs_read {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "filesystem read capability (`fs.read`) is denied",
                    span,
                ));
            }
            match args.as_slice() {
                [Value::Text(p)] => std::fs::read_to_string(p).map(Value::Text).map_err(|e| {
                    RuntimeError::new("IoError", format!("failed reading `{p}`: {e}"), span)
                }),
                _ => Err(arg_err("`file_read` expects (Text)", span)),
            }
        }
        "file_write" => {
            if !caps.allow_fs_write {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "filesystem write capability (`fs.write`) is denied",
                    span,
                ));
            }
            match args.as_slice() {
                [Value::Text(p), Value::Text(content)] => std::fs::write(p, content)
                    .map(|()| Value::Boolean(true))
                    .map_err(|e| {
                        RuntimeError::new("IoError", format!("failed writing `{p}`: {e}"), span)
                    }),
                _ => Err(arg_err("`file_write` expects (Text, Text)", span)),
            }
        }

        // ---- environment (capability-gated) ----
        "env_get" => {
            if !caps.allow_env {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "environment read capability (`env.read`) is denied",
                    span,
                ));
            }
            match args.as_slice() {
                [Value::Text(key)] => match std::env::var(key) {
                    Ok(v) => Ok(Value::Text(v)),
                    Err(_) => Ok(Value::Null),
                },
                _ => Err(arg_err("`env_get` expects (Text)", span)),
            }
        }

        // ---- random ----
        "random_int" => match args.as_slice() {
            [Value::Integer(min), Value::Integer(max)] => {
                if min > max {
                    return Err(RuntimeError::new(
                        "ValueError",
                        "`random_int` requires min <= max",
                        span,
                    ));
                }
                let span_u = (*max as i128 - *min as i128 + 1) as u64;
                let r = next_random_u64() % span_u.max(1);
                Ok(Value::Integer(*min + r as i64))
            }
            _ => Err(arg_err("`random_int` expects (Integer, Integer)", span)),
        },
        "random_number" => {
            expect_argc(name, &args, 0, span)?;
            let r = (next_random_u64() >> 11) as f64 / ((1_u64 << 53) as f64);
            Ok(Value::Number(r))
        }

        // ---- date ----
        "date_today" => {
            expect_argc(name, &args, 0, span)?;
            let (y, m, d, _, _, _) = current_utc_ymdhms();
            Ok(Value::Text(format!("{y:04}-{m:02}-{d:02}")))
        }
        "datetime_now" => {
            expect_argc(name, &args, 0, span)?;
            let (y, m, d, hh, mm, ss) = current_utc_ymdhms();
            Ok(Value::Text(format!(
                "{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}"
            )))
        }

        // ---- csv ----
        "csv_parse" => match args.as_slice() {
            [Value::Text(raw)] => {
                let rows = parse_csv(raw)
                    .into_iter()
                    .map(|row| {
                        let cols = row.into_iter().map(Value::Text).collect();
                        Value::List(Rc::new(RefCell::new(cols)))
                    })
                    .collect();
                Ok(Value::List(Rc::new(RefCell::new(rows))))
            }
            _ => Err(arg_err("`csv_parse` expects (Text)", span)),
        },
        "csv_stringify" => match args.as_slice() {
            [Value::List(rows)] => {
                let mut lines = Vec::new();
                for row in rows.borrow().iter() {
                    let line = match row {
                        Value::List(cols) => cols
                            .borrow()
                            .iter()
                            .map(|c| escape_csv_field(&c.to_string()))
                            .collect::<Vec<_>>()
                            .join(","),
                        other => escape_csv_field(&other.to_string()),
                    };
                    lines.push(line);
                }
                Ok(Value::Text(lines.join("\n")))
            }
            _ => Err(arg_err("`csv_stringify` expects (List)", span)),
        },

        // ---- extended files & directories (capability-gated) ----
        "file_append" => {
            if !caps.allow_fs_write {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "capability `fs.write` denied (pass --allow-fs-write to enable)",
                    span,
                ));
            }
            expect_argc(name, &args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Text(p), Value::Text(content)) => {
                    use std::io::Write;
                    let mut f = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p)
                        .map_err(|e| {
                            RuntimeError::new("IoError", format!("failed opening `{p}`: {e}"), span)
                        })?;
                    f.write_all(content.as_bytes()).map_err(|e| {
                        RuntimeError::new("IoError", format!("failed appending `{p}`: {e}"), span)
                    })?;
                    Ok(Value::Null)
                }
                (a, b) => Err(arg_err(
                    &format!(
                        "`file_append` expects (Text, Text), got ({}, {})",
                        a.type_name(),
                        b.type_name()
                    ),
                    span,
                )),
            }
        }
        "file_write_atomic" => {
            if !caps.allow_fs_write {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "capability `fs.write` denied (pass --allow-fs-write to enable)",
                    span,
                ));
            }
            expect_argc(name, &args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Text(p), Value::Text(content)) => {
                    let target = Path::new(p);
                    let tmp = target.with_extension("revo_tmp");
                    std::fs::write(&tmp, content).map_err(|e| {
                        RuntimeError::new("IoError", format!("failed writing temp file: {e}"), span)
                    })?;
                    std::fs::rename(&tmp, target).map_err(|e| {
                        let _ = std::fs::remove_file(&tmp);
                        RuntimeError::new(
                            "IoError",
                            format!("failed atomic rename to `{p}`: {e}"),
                            span,
                        )
                    })?;
                    Ok(Value::Null)
                }
                (a, b) => Err(arg_err(
                    &format!(
                        "`file_write_atomic` expects (Text, Text), got ({}, {})",
                        a.type_name(),
                        b.type_name()
                    ),
                    span,
                )),
            }
        }
        "file_delete" => {
            if !caps.allow_fs_write {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "capability `fs.write` denied (pass --allow-fs-write to enable)",
                    span,
                ));
            }
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(p) => {
                    std::fs::remove_file(p).map_err(|e| {
                        RuntimeError::new("IoError", format!("failed deleting `{p}`: {e}"), span)
                    })?;
                    Ok(Value::Null)
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "dir_list" => {
            if !caps.allow_fs_read {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "capability `fs.read` denied (pass --allow-fs-read to enable)",
                    span,
                ));
            }
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(p) => {
                    let mut names = Vec::new();
                    let entries = std::fs::read_dir(p).map_err(|e| {
                        RuntimeError::new("IoError", format!("failed listing `{p}`: {e}"), span)
                    })?;
                    for entry in entries.flatten() {
                        names.push(entry.file_name().to_string_lossy().into_owned());
                    }
                    names.sort();
                    let list = names.into_iter().map(Value::Text).collect();
                    Ok(Value::List(Rc::new(RefCell::new(list))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }

        // ---- http (capability-gated) ----
        "http_get" => {
            if !caps.allow_net {
                return Err(RuntimeError::new(
                    "PermissionError",
                    "network capability (`net.connect`) is denied (pass --allow-net)",
                    span,
                ));
            }
            match args.as_slice() {
                [Value::Text(url)] => {
                    if let Err(msg) = validate_http_url(url) {
                        return Err(RuntimeError::new("SecurityError", msg, span));
                    }
                    let out = std::process::Command::new("curl")
                        .args(["-sS", "-L", "--max-time", "15", url])
                        .output()
                        .map_err(|e| {
                            RuntimeError::new(
                                "NetworkError",
                                format!("failed invoking curl: {e}"),
                                span,
                            )
                        })?;
                    if !out.status.success() {
                        return Err(RuntimeError::new(
                            "NetworkError",
                            format!(
                                "http_get failed ({}): {}",
                                out.status,
                                String::from_utf8_lossy(&out.stderr)
                            ),
                            span,
                        ));
                    }
                    Ok(Value::Text(
                        String::from_utf8_lossy(&out.stdout).into_owned(),
                    ))
                }
                _ => Err(arg_err("`http_get` expects (Text)", span)),
            }
        }

        // ---- collections (functional helpers) ----
        "unique" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let mut out: Vec<Value> = Vec::new();
                    for item in list.borrow().iter() {
                        if !out.iter().any(|existing| existing.equals(item)) {
                            out.push(item.clone());
                        }
                    }
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "zip" => {
            expect_argc(name, &args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::List(a), Value::List(b)) => {
                    let la = a.borrow();
                    let lb = b.borrow();
                    let pairs: Vec<Value> = la
                        .iter()
                        .zip(lb.iter())
                        .map(|(x, y)| {
                            Value::List(Rc::new(RefCell::new(vec![x.clone(), y.clone()])))
                        })
                        .collect();
                    Ok(Value::List(Rc::new(RefCell::new(pairs))))
                }
                (a, b) => Err(arg_err(
                    &format!(
                        "`zip` expects (List, List), got ({}, {})",
                        a.type_name(),
                        b.type_name()
                    ),
                    span,
                )),
            }
        }

        // ---- encoding & crypto ----
        "base64_encode" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(s) => Ok(Value::Text(b64_encode(s.as_bytes()))),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "base64_decode" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(s) => {
                    let bytes =
                        b64_decode(s).map_err(|msg| RuntimeError::new("ValueError", msg, span))?;
                    let text = String::from_utf8(bytes).map_err(|e| {
                        RuntimeError::new(
                            "ValueError",
                            format!("decoded base64 is not UTF-8: {e}"),
                            span,
                        )
                    })?;
                    Ok(Value::Text(text))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "sha256" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(s) => {
                    let digest = os_sha256(s.as_bytes())
                        .map_err(|msg| RuntimeError::new("CryptoError", msg, span))?;
                    Ok(Value::Text(digest))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "constant_time_eq" => {
            expect_argc(name, &args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Text(a), Value::Text(b)) => {
                    let ab = a.as_bytes();
                    let bb = b.as_bytes();
                    let mut diff = ab.len() ^ bb.len();
                    let max_len = ab.len().max(bb.len());
                    for i in 0..max_len {
                        let x = if i < ab.len() { ab[i] } else { 0 };
                        let y = if i < bb.len() { bb[i] } else { 0 };
                        diff |= (x ^ y) as usize;
                    }
                    Ok(Value::Boolean(diff == 0))
                }
                (a, b) => Err(arg_err(
                    &format!(
                        "`constant_time_eq` expects (Text, Text), got ({}, {})",
                        a.type_name(),
                        b.type_name()
                    ),
                    span,
                )),
            }
        }
        "is_safe_url" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Text(url) => Ok(Value::Boolean(validate_http_url(url).is_ok())),
                other => Err(type_err(name, other.type_name(), span)),
            }
        }

        // ---- math/collection & concurrency helpers ----
        "list_sum" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let items = list.borrow();
                    let mut is_float = false;
                    let mut i_acc: i64 = 0;
                    let mut f_acc: f64 = 0.0;
                    for item in items.iter() {
                        match item {
                            Value::Integer(n) => {
                                if is_float {
                                    f_acc += *n as f64;
                                } else {
                                    i_acc = i_acc.checked_add(*n).ok_or_else(|| {
                                        RuntimeError::new(
                                            "OverflowError",
                                            "integer sum overflowed",
                                            span,
                                        )
                                    })?;
                                }
                            }
                            Value::Number(f) => {
                                if !is_float {
                                    f_acc = i_acc as f64;
                                    is_float = true;
                                }
                                f_acc += *f;
                            }
                            other => return Err(type_err(name, other.type_name(), span)),
                        }
                    }
                    if is_float {
                        Ok(Value::Number(f_acc))
                    } else {
                        Ok(Value::Integer(i_acc))
                    }
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "list_avg" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let items = list.borrow();
                    if items.is_empty() {
                        return Err(RuntimeError::new(
                            "ValueError",
                            "`average` requires a non-empty list",
                            span,
                        ));
                    }
                    let mut total = 0.0f64;
                    for item in items.iter() {
                        match item {
                            Value::Integer(n) => total += *n as f64,
                            Value::Number(f) => total += *f,
                            other => return Err(type_err(name, other.type_name(), span)),
                        }
                    }
                    Ok(Value::Number(total / items.len() as f64))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "flatten" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::List(list) => {
                    let mut out = Vec::new();
                    for item in list.borrow().iter() {
                        if let Value::List(inner) = item {
                            out.extend(inner.borrow().iter().cloned());
                        } else {
                            out.push(item.clone());
                        }
                    }
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }
        "chunk" => {
            expect_argc(name, &args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::List(list), Value::Integer(size)) => {
                    if *size <= 0 {
                        return Err(RuntimeError::new(
                            "ValueError",
                            "`chunk` size must be greater than 0",
                            span,
                        ));
                    }
                    let items = list.borrow();
                    let chunks: Vec<Value> = items
                        .chunks(*size as usize)
                        .map(|c| Value::List(Rc::new(RefCell::new(c.to_vec()))))
                        .collect();
                    Ok(Value::List(Rc::new(RefCell::new(chunks))))
                }
                (a, b) => Err(arg_err(
                    &format!(
                        "`chunk` expects (List, Integer), got ({}, {})",
                        a.type_name(),
                        b.type_name()
                    ),
                    span,
                )),
            }
        }
        "task_sleep" => {
            expect_argc(name, &args, 1, span)?;
            match &args[0] {
                Value::Integer(ms) => {
                    if *ms < 0 || *ms > 60_000 {
                        return Err(RuntimeError::new(
                            "ValueError",
                            "`task_sleep` duration must be between 0 and 60000 ms",
                            span,
                        ));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(*ms as u64));
                    Ok(Value::Null)
                }
                other => Err(type_err(name, other.type_name(), span)),
            }
        }

        other => Err(RuntimeError::new(
            "NameError",
            format!("unknown stdlib function `{other}`"),
            span,
        )),
    }
}

fn expect_argc(
    name: &str,
    args: &[Value],
    expected: usize,
    span: Span,
) -> Result<(), RuntimeError> {
    if args.len() != expected {
        return Err(arg_err(
            &format!(
                "`{name}` expects {expected} argument(s), got {}",
                args.len()
            ),
            span,
        ));
    }
    Ok(())
}

fn arg_err(msg: &str, span: Span) -> RuntimeError {
    RuntimeError::new("ArgumentError", msg, span)
}

fn type_err(name: &str, ty: &str, span: Span) -> RuntimeError {
    RuntimeError::new(
        "TypeError",
        format!("`{name}` does not support type `{ty}`"),
        span,
    )
}

fn json_to_value(v: serde_json::Value) -> Value {
    match v {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Boolean(b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Integer(i)
            } else {
                Value::Number(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(s) => Value::Text(s),
        serde_json::Value::Array(arr) => {
            let items: Vec<Value> = arr.into_iter().map(json_to_value).collect();
            Value::List(Rc::new(RefCell::new(items)))
        }
        serde_json::Value::Object(obj) => {
            let mut map = BTreeMap::new();
            for (k, val) in obj {
                map.insert(k, json_to_value(val));
            }
            Value::Map(Rc::new(RefCell::new(map)))
        }
    }
}

fn value_to_json(v: &Value) -> serde_json::Value {
    match v {
        Value::Null => serde_json::Value::Null,
        Value::Boolean(b) => serde_json::Value::Bool(*b),
        Value::Integer(i) => serde_json::Value::Number((*i).into()),
        Value::Number(f) => serde_json::Number::from_f64(*f)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        Value::Text(s) => serde_json::Value::String(s.clone()),
        Value::Char(c) => serde_json::Value::String(c.to_string()),
        Value::List(list) => {
            serde_json::Value::Array(list.borrow().iter().map(value_to_json).collect())
        }
        Value::Map(map) => {
            let obj: serde_json::Map<String, serde_json::Value> = map
                .borrow()
                .iter()
                .map(|(k, val)| (k.clone(), value_to_json(val)))
                .collect();
            serde_json::Value::Object(obj)
        }
        other => serde_json::Value::String(other.to_string()),
    }
}

fn next_random_u64() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEED: AtomicU64 = AtomicU64::new(0);
    let mut s = SEED.load(Ordering::Relaxed);
    if s == 0 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        s = nanos ^ ((std::process::id() as u64) << 17) ^ 0xA076_1D64_78BD_642F;
    }
    // SplitMix64 mixing step
    s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    SEED.store(s, Ordering::Relaxed);
    let mut z = s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Howard Hinnant's civil-from-days algorithm converting Unix seconds to UTC `(Y, M, D, h, m, s)`.
fn current_utc_ymdhms() -> (i64, u32, u32, u32, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hh = (rem / 3600) as u32;
    let mm = ((rem % 3600) / 60) as u32;
    let ss = (rem % 60) as u32;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d, hh, mm, ss)
}

fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in input.lines() {
        let mut row = Vec::new();
        let mut field = String::new();
        let mut in_quotes = false;
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if in_quotes {
                if ch == '"' {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                } else {
                    field.push(ch);
                }
            } else if ch == '"' {
                in_quotes = true;
            } else if ch == ',' {
                row.push(std::mem::take(&mut field));
            } else {
                field.push(ch);
            }
        }
        row.push(field);
        rows.push(row);
    }
    rows
}

fn escape_csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Validate an outbound HTTP/HTTPS URL against scheme injection and SSRF targets.
///
/// Blocks non-`http://`/`https://` schemes, loopback addresses, cloud metadata IPs
/// (`169.254.*`), and RFC1918 private networks.
pub fn validate_http_url(url: &str) -> Result<(), String> {
    let rest = if let Some(r) = url.strip_prefix("https://") {
        r
    } else if let Some(r) = url.strip_prefix("http://") {
        r
    } else {
        return Err("only http:// or https:// URLs are allowed".to_string());
    };
    if rest.contains(['\r', '\n']) {
        return Err("URL must not contain control characters".to_string());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if host_port.starts_with('[') {
        host_port
            .trim_start_matches('[')
            .split(']')
            .next()
            .unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    }
    .to_ascii_lowercase();

    if host.is_empty() {
        return Err("URL host is empty".to_string());
    }
    if host == "localhost" || host == "::1" || host == "0.0.0.0" || host.ends_with(".localhost") {
        return Err(format!(
            "SSRF blocked: host `{host}` is loopback/unspecified"
        ));
    }
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        let octets = ip.octets();
        let blocked = ip.is_loopback()
            || ip.is_unspecified()
            || ip.is_link_local()
            || ip.is_private()
            || (octets[0] == 100 && (64..=127).contains(&octets[1]));
        if blocked {
            return Err(format!("SSRF blocked: private/internal IP `{ip}`"));
        }
    }
    Ok(())
}

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ALPHABET[((n >> 18) & 0x3F) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHABET[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHABET[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(4) {
        return Err("invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let a = b64_val(chunk[0]).ok_or_else(|| "invalid base64 character".to_string())?;
        let b = b64_val(chunk[1]).ok_or_else(|| "invalid base64 character".to_string())?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = b64_val(chunk[2]).ok_or_else(|| "invalid base64 character".to_string())?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = b64_val(chunk[3]).ok_or_else(|| "invalid base64 character".to_string())?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

fn os_sha256(bytes: &[u8]) -> Result<String, String> {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(bytes.len() + 72);
    msg.extend_from_slice(bytes);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.as_chunks::<64>().0 {
        for (i, slot) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *slot = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    Ok(hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_date_csv_and_http_capability_gate() {
        let caps = Capabilities::default();
        let r = call_stdlib(
            "random_int",
            vec![Value::Integer(1), Value::Integer(10)],
            &caps,
            Span::default(),
        )
        .unwrap();
        match r {
            Value::Integer(n) => assert!((1..=10).contains(&n)),
            other => panic!("expected Integer, got {other:?}"),
        }
        let today = call_stdlib("date_today", vec![], &caps, Span::default())
            .unwrap()
            .to_string();
        assert_eq!(today.len(), 10);

        let parsed = call_stdlib(
            "csv_parse",
            vec![Value::Text("name,role\n\"Aarav, Jr\",dev".into())],
            &caps,
            Span::default(),
        )
        .unwrap();
        let round = call_stdlib("csv_stringify", vec![parsed], &caps, Span::default())
            .unwrap()
            .to_string();
        assert!(round.contains("\"Aarav, Jr\",dev"));

        let err = call_stdlib(
            "http_get",
            vec![Value::Text("https://example.com".into())],
            &caps,
            Span::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, "PermissionError");
    }

    #[test]
    fn json_roundtrip_and_text_helpers() {
        let caps = Capabilities::default();
        let parsed = call_stdlib(
            "json_parse",
            vec![Value::Text(r#"{"name":"revo","v":1}"#.into())],
            &caps,
            Span::default(),
        )
        .unwrap();
        let s = call_stdlib("json_stringify", vec![parsed], &caps, Span::default()).unwrap();
        assert_eq!(s.to_string(), r#"{"name":"revo","v":1}"#);

        let up = call_stdlib(
            "uppercase",
            vec![Value::Text("revo".into())],
            &caps,
            Span::default(),
        )
        .unwrap();
        assert_eq!(up.to_string(), "REVO");
    }

    #[test]
    fn file_and_env_capabilities_denied_by_default() {
        let caps = Capabilities::default();
        let err = call_stdlib(
            "file_read",
            vec![Value::Text("Cargo.toml".into())],
            &caps,
            Span::default(),
        )
        .unwrap_err();
        assert_eq!(err.kind, "PermissionError");
        let err2 = call_stdlib(
            "env_get",
            vec![Value::Text("PATH".into())],
            &caps,
            Span::default(),
        )
        .unwrap_err();
        assert_eq!(err2.kind, "PermissionError");
    }

    #[test]
    fn ssrf_guard_base64_unique_zip_and_sha256() {
        assert!(validate_http_url("https://example.com/api").is_ok());
        assert!(validate_http_url("http://127.0.0.1:8080/secret").is_err());
        assert!(validate_http_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_http_url("file:///etc/passwd").is_err());
        assert!(validate_http_url("http://localhost/admin").is_err());
        assert!(validate_http_url("http://192.168.1.1/").is_err());

        let caps = Capabilities::default();
        let enc = call_stdlib(
            "base64_encode",
            vec![Value::Text("REVOLANG".into())],
            &caps,
            Span::default(),
        )
        .unwrap();
        assert_eq!(enc.to_string(), "UkVWT0xBTkc=");
        let dec = call_stdlib("base64_decode", vec![enc], &caps, Span::default()).unwrap();
        assert_eq!(dec.to_string(), "REVOLANG");

        let uniq = call_stdlib(
            "unique",
            vec![Value::List(Rc::new(RefCell::new(vec![
                Value::Integer(1),
                Value::Integer(2),
                Value::Integer(1),
                Value::Integer(3),
            ])))],
            &caps,
            Span::default(),
        )
        .unwrap();
        assert_eq!(uniq.to_string(), "[1, 2, 3]");

        let zipped = call_stdlib(
            "zip",
            vec![
                Value::List(Rc::new(RefCell::new(vec![
                    Value::Text("a".into()),
                    Value::Text("b".into()),
                ]))),
                Value::List(Rc::new(RefCell::new(vec![
                    Value::Integer(1),
                    Value::Integer(2),
                ]))),
            ],
            &caps,
            Span::default(),
        )
        .unwrap();
        assert_eq!(zipped.to_string(), "[[\"a\", 1], [\"b\", 2]]");

        let hash = call_stdlib(
            "sha256",
            vec![Value::Text("revo".into())],
            &caps,
            Span::default(),
        )
        .unwrap();
        assert_eq!(hash.to_string().len(), 64);
    }

    #[test]
    fn sum_average_flatten_chunk_and_task_sleep() {
        let caps = Capabilities::default();
        let nums = Value::List(Rc::new(RefCell::new(vec![
            Value::Integer(10),
            Value::Integer(20),
            Value::Integer(30),
        ])));
        assert_eq!(
            call_stdlib("list_sum", vec![nums.clone()], &caps, Span::default())
                .unwrap()
                .to_string(),
            "60"
        );
        assert_eq!(
            call_stdlib("list_avg", vec![nums], &caps, Span::default())
                .unwrap()
                .to_string(),
            "20.0"
        );

        let nested = Value::List(Rc::new(RefCell::new(vec![
            Value::List(Rc::new(RefCell::new(vec![
                Value::Integer(1),
                Value::Integer(2),
            ]))),
            Value::Integer(3),
        ])));
        assert_eq!(
            call_stdlib("flatten", vec![nested], &caps, Span::default())
                .unwrap()
                .to_string(),
            "[1, 2, 3]"
        );

        let list = Value::List(Rc::new(RefCell::new(vec![
            Value::Integer(1),
            Value::Integer(2),
            Value::Integer(3),
            Value::Integer(4),
            Value::Integer(5),
        ])));
        assert_eq!(
            call_stdlib(
                "chunk",
                vec![list, Value::Integer(2)],
                &caps,
                Span::default()
            )
            .unwrap()
            .to_string(),
            "[[1, 2], [3, 4], [5]]"
        );
        assert!(call_stdlib(
            "task_sleep",
            vec![Value::Integer(1)],
            &caps,
            Span::default()
        )
        .is_ok());
    }

    #[test]
    fn extended_file_ops_respect_capabilities_and_roundtrip() {
        let denied = Capabilities::default();
        assert_eq!(
            call_stdlib(
                "dir_list",
                vec![Value::Text(".".into())],
                &denied,
                Span::default()
            )
            .unwrap_err()
            .kind,
            "PermissionError"
        );
        assert_eq!(
            call_stdlib(
                "file_write_atomic",
                vec![Value::Text("a".into()), Value::Text("b".into())],
                &denied,
                Span::default()
            )
            .unwrap_err()
            .kind,
            "PermissionError"
        );

        let allowed = Capabilities {
            allow_fs_read: true,
            allow_fs_write: true,
            ..Capabilities::default()
        };
        let path = std::env::temp_dir().join("revo_stdlib_atomic_test.txt");
        let pstr = path.to_string_lossy().into_owned();
        call_stdlib(
            "file_write_atomic",
            vec![Value::Text(pstr.clone()), Value::Text("hello".into())],
            &allowed,
            Span::default(),
        )
        .unwrap();
        call_stdlib(
            "file_append",
            vec![Value::Text(pstr.clone()), Value::Text(" world".into())],
            &allowed,
            Span::default(),
        )
        .unwrap();
        let read = call_stdlib(
            "file_read",
            vec![Value::Text(pstr.clone())],
            &allowed,
            Span::default(),
        )
        .unwrap();
        assert_eq!(read.to_string(), "hello world");
        let listed = call_stdlib(
            "dir_list",
            vec![Value::Text(
                std::env::temp_dir().to_string_lossy().into_owned(),
            )],
            &allowed,
            Span::default(),
        )
        .unwrap();
        assert!(listed.to_string().contains("revo_stdlib_atomic_test.txt"));
        call_stdlib(
            "file_delete",
            vec![Value::Text(pstr)],
            &allowed,
            Span::default(),
        )
        .unwrap();
    }
}
