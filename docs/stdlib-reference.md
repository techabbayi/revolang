# REVOLANG Standard Library Reference (`revo-stdlib`)

Shared across both the AST interpreter and the bytecode VM.

| Module | Function | Arguments | Capability |
|---|---|---|---|
| `core` | `length` | `(Text \| List \| Map)` | none |
| `core` | `to_text` | `(value)` | none |
| `core` | `to_integer` | `(Integer \| Number \| Text)` | none |
| `core` | `to_number` | `(Integer \| Number \| Text)` | none |
| `core` | `type_of` | `(value)` | none |
| `collections` | `push` | `(List, value)` | none |
| `collections` | `pop` | `(List)` | none |
| `collections` | `keys` | `(Map)` | none |
| `collections` | `values` | `(Map)` | none |
| `collections` | `contains` | `(List \| Map \| Text, item)` | none |
| `collections` | `range` | `(Integer, Integer)` | none |
| `collections` | `reverse` | `(List \| Text)` | none |
| `collections` | `sort` | `(List)` | none |
| `collections` | `slice` | `(List, Integer, Integer)` | none |
| `text` | `uppercase` | `(Text)` | none |
| `text` | `lowercase` | `(Text)` | none |
| `text` | `trim` | `(Text)` | none |
| `text` | `split` | `(Text, Text)` | none |
| `text` | `join` | `(List, Text)` | none |
| `text` | `replace` | `(Text, Text, Text)` | none |
| `text` | `starts_with` | `(Text, Text)` | none |
| `text` | `ends_with` | `(Text, Text)` | none |
| `text` | `substring` | `(Text, Integer, Integer)` | none |
| `math` | `abs`, `sqrt`, `sin`, `cos` | `(Integer \| Number)` | none |
| `math` | `floor`, `ceil`, `round` | `(Number)` | none |
| `math` | `min`, `max`, `pow` | `(Integer, Integer)` or `(Number, Number)` | none |
| `time` | `unix_timestamp_ms` | `()` | none |
| `json` | `json_parse` | `(Text)` | none |
| `json` | `json_stringify` | `(value)` | none |
| `paths` | `path_join` | `(Text, Text)` | none |
| `paths` | `path_exists` | `(Text)` | `fs.read` |
| `files` | `file_read` | `(Text)` | `fs.read` |
| `files` | `file_write` | `(Text, Text)` | `fs.write` |
| `files` | `file_append` | `(Text, Text)` | `fs.write` |
| `files` | `file_write_atomic` | `(Text, Text)` | `fs.write` |
| `files` | `file_delete` | `(Text)` | `fs.write` |
| `files` | `dir_list` | `(Text)` | `fs.read` |
| `environment` | `env_get` | `(Text)` | `env.read` |
| `random` | `random_int` | `(Integer, Integer)` | none |
| `random` | `random_number` | `()` | none |
| `date` | `date_today` | `()` | none |
| `date` | `datetime_now` | `()` | none |
| `csv` | `csv_parse` | `(Text)` | none |
| `csv` | `csv_stringify` | `(List)` | none |
| `collections` | `unique` | `(List)` | none |
| `collections` | `zip` | `(List, List)` | none |
| `encoding` | `base64_encode` | `(Text)` | none |
| `encoding` | `base64_decode` | `(Text)` | none |
| `crypto` | `sha256` | `(Text)` | OS FIPS SHA-256 |
| `crypto` | `constant_time_eq` | `(Text, Text)` | none |
| `http` | `is_safe_url` | `(Text)` | none (SSRF check) |
| `http` | `http_get` | `(Text)` | `net.connect` + SSRF guard |
| `collections` | `list_sum` | `(List)` | none |
| `collections` | `list_avg` | `(List)` | none |
| `collections` | `flatten` | `(List)` | none |
| `collections` | `chunk` | `(List, Integer)` | none |
| `concurrency` | `task_sleep` | `(Integer)` | none (0..60000 ms) |
