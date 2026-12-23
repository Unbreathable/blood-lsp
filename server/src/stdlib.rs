use tower_lsp::lsp_types::CompletionItemKind;

#[derive(Debug, Clone, Copy)]
pub struct StdEntry {
    pub path: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
    pub doc: &'static str,
    pub kind: CompletionItemKind,
    pub insert_text: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct KeywordDoc {
    pub keyword: &'static str,
    pub summary: &'static str,
    pub detail: &'static str,
    pub snippet: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct AttrDoc {
    pub name: &'static str,
    pub detail: &'static str,
    pub doc: &'static str,
    pub snippet: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct MethodDoc {
    pub receiver: &'static str,
    pub name: &'static str,
    pub signature: &'static str,
    pub doc: &'static str,
    pub snippet: &'static str,
}

pub const KEYWORD_DOCS: &[KeywordDoc] = &[
    KeywordDoc {
        keyword: "namespace",
        summary: "Declare the module namespace for this file",
        detail: "Each `.blood` file belongs to one package. `namespace a.b` applies until the next `namespace` or EOF. Blood has no imports — reference symbols via dot-qualified paths.",
        snippet: Some("namespace ${1:pkg.module}"),
    },
    KeywordDoc {
        keyword: "fn",
        summary: "Declare a function or method (`fn Type.method(...)`)",
        detail: "Signature order: `fn name(x: T) -> U needs { S } fails { E }`. Parameters borrow by default unless marked `mut` or `move`.",
        snippet: Some("fn ${1:name}(${2:x: i64}) -> ${3:i64} {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "pub",
        summary: "Export an item or struct field outside its package",
        detail: "Use `pub` for exported items and struct fields, and `priv` for package-private items and fields.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "priv",
        summary: "Hide an item or struct field from other packages",
        detail: "On a struct field, `priv` stops other packages from constructing the struct directly or mutating that field.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "struct",
        summary: "Define a product type with named fields",
        detail: "Fields may specify defaults (`qty: u64 = 1`). Add `@derive(Copy, Eq)` when the struct is small value data.",
        snippet: Some("struct ${1:Name} {\n    pub ${2:field}: ${3:i64},\n}"),
    },
    KeywordDoc {
        keyword: "enum",
        summary: "Define a tagged sum type",
        detail: "Variants can be unit (`Dot`), tuple (`Pt(i64, i64)`), or struct (`Line { a: Point, b: Point }`). Qualify as `Type.Variant` or `.Variant` when type-inferred.",
        snippet: Some("enum ${1:Name} {\n    ${2:Unit},\n    ${3:Payload} { ${4:value}: ${5:i64} },\n}"),
    },
    KeywordDoc {
        keyword: "trait",
        summary: "Define a behavioral interface",
        detail: "Implement traits with `impl Trait for Type { ... }` or generate them via `@derive(...)`.",
        snippet: Some("trait ${1:Name} {\n    fn ${2:method}(x: Self) -> ${3:str}\n}"),
    },
    KeywordDoc {
        keyword: "impl",
        summary: "Implement a trait for a type",
        detail: "Trait implementations must not introduce undeclared `needs` effects.",
        snippet: Some("impl ${1:Trait} for ${2:Type} {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "let",
        summary: "Bind a local variable (mutable by default)",
        detail: "In Blood, `let` bindings are mutable by default — never write `let mut`. Reassign directly with `x = new_val`.",
        snippet: Some("let ${1:name} = ${2:value}"),
    },
    KeywordDoc {
        keyword: "mut",
        summary: "Mutable borrow parameter or call-site modifier",
        detail: "Mark mutable parameters `mut x: T` and repeat `mut x` at call sites (`f(mut x)`). Dot-method receivers pass `mut` automatically.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "move",
        summary: "Ownership transfer parameter or call-site modifier",
        detail: "Transfers ownership of an affine/linear value into a function (`fn take(move x: T)` and `take(move x)`).",
        snippet: None,
    },
    KeywordDoc {
        keyword: "view",
        summary: "Borrowed read-only view type (`view T`, `view str`)",
        detail: "Represents a zero-copy borrowed view without lifetime parameters.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "needs",
        summary: "Declare effect services required by a function",
        detail: "Example: `fn read() -> str needs { std.sys.Fs } fails { std.sys.IoError }`. Services are supplied with `provide { ... } { ... }`.",
        snippet: Some("needs { ${1:std.sys.Fs} }"),
    },
    KeywordDoc {
        keyword: "fails",
        summary: "Declare typed failure modes of a function",
        detail: "Example: `fn parse(s: str) -> u64 fails { std.Malformed }`. Propagate with `?`, default with `??`, or handle with `try { ... } catch { ... }`.",
        snippet: Some("fails { ${1:std.Malformed} }"),
    },
    KeywordDoc {
        keyword: "provide",
        summary: "Bind effect service implementations for a block",
        detail: "Example: `provide { std.sys.Host } { ... }` at program root, or `provide { std.sys.MemFs } { ... }` in tests.",
        snippet: Some("provide { ${1:std.sys.Host} } {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "try",
        summary: "Evaluate fallible expressions with `catch` or convert to `Result`",
        detail: "`try { f()? } catch { Err { .. } => fallback }` handles failures; `try f()` returns `Result<T, E>`.",
        snippet: Some("try {\n    $1\n} catch {\n    ${2:std.sys.IoError { .. }} => ${3:default},\n}"),
    },
    KeywordDoc {
        keyword: "catch",
        summary: "Handle errors raised inside a `try` block",
        detail: "Match error variants or structs; re-propagate remaining errors with `_ => ?`.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "fail",
        summary: "Return an error declared in the function's `fails` row",
        detail: "Example: `fail std.Malformed { at: 0 }` or `fail .Bad { code: 42 }`.",
        snippet: Some("fail ${1:std.Malformed { at: 0 }}"),
    },
    KeywordDoc {
        keyword: "defer",
        summary: "Run cleanup code on every exit from the current scope",
        detail: "Executes in LIFO order when leaving the enclosing block (both normal return and failure).",
        snippet: Some("defer { $0 }"),
    },
    KeywordDoc {
        keyword: "errdefer",
        summary: "Run cleanup code only when exiting via failure",
        detail: "Executes only if the enclosing scope exits with an error (`fail` or `?`).",
        snippet: Some("errdefer { $0 }"),
    },
    KeywordDoc {
        keyword: "match",
        summary: "Exhaustive pattern matching expression",
        detail: "Arms use `=>`. Enum variants can use leading-dot shorthand (`.Some(v)`, `.None`).",
        snippet: Some("match ${1:value} {\n    ${2:.Some(v)} => ${3:v},\n    ${4:.None} => ${5:0},\n}"),
    },
    KeywordDoc {
        keyword: "is",
        summary: "Pattern test expression (`if x is .Some(v)`)",
        detail: "Binds pattern variables inside the truthy branch; supports `|` alternation (`k is .A | .B`).",
        snippet: None,
    },
    KeywordDoc {
        keyword: "test",
        summary: "Define an inline unit test block",
        detail: "Run with `blood test` or `blood test -k \"name\"`. Tests automatically infer `fails` rows.",
        snippet: Some("test \"${1:case name}\" {\n    $0\n    assert ${2:true}\n}"),
    },
    KeywordDoc {
        keyword: "prop",
        summary: "Define a property-based test block",
        detail: "Runs with generated inputs and automatically shrinks counterexamples.",
        snippet: Some("prop \"${1:property}\" (seed: u64, mut random: std.Tape) {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "assert",
        summary: "Assert a boolean condition (traps on failure)",
        detail: "Used in `test` blocks and runtime invariants.",
        snippet: Some("assert ${1:cond}"),
    },
    KeywordDoc {
        keyword: "requires",
        summary: "Function precondition contract",
        detail: "Checked at runtime on function entry: `fn f(n: u64) -> u64 requires n > 0`.",
        snippet: Some("requires ${1:cond}"),
    },
    KeywordDoc {
        keyword: "ensures",
        summary: "Function postcondition contract",
        detail: "Checked at runtime on return: `ensures { r => r >= 0 }`.",
        snippet: Some("ensures { r => ${1:cond} }"),
    },
    KeywordDoc {
        keyword: "loop",
        summary: "Infinite or stateful loop (`loop (i: u64 = 0) { ... }`)",
        detail: "Stateful loops advance with `continue(next_i)` and exit with `break value`.",
        snippet: Some("loop (${1:i: u64 = 0}) {\n    if ${2:done} { break ${3:i} }\n    continue(${4:i + 1})\n}"),
    },
    KeywordDoc {
        keyword: "for",
        summary: "Iterate over a range or collection",
        detail: "Supports `for i in 0..n`, `for x in xs` (borrow), `for x in mut xs` (edit), and `for x in move xs` (consume).",
        snippet: Some("for ${1:item} in ${2:items} {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "while",
        summary: "Conditional loop",
        detail: "Repeats while condition holds.",
        snippet: Some("while ${1:cond} {\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "race",
        summary: "Structured concurrency race — first finished task wins",
        detail: "Returns the first completed branch, cancels the others, and waits for them to stop.",
        snippet: Some("race {\n    { $1 },\n    { $2 },\n}"),
    },
    KeywordDoc {
        keyword: "scope",
        summary: "Structured concurrency scope",
        detail: "Waits for all tasks spawned inside the scope before returning.",
        snippet: Some("scope { s =>\n    $0\n}"),
    },
    KeywordDoc {
        keyword: "with_timeout",
        summary: "Run a concurrent expression with a deadline",
        detail: "Cancels the operation if the timeout duration expires.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "service",
        summary: "Declare an effect service interface",
        detail: "Services can declare a default layer (`service S default L`) and be overridden via `provide`.",
        snippet: None,
    },
    KeywordDoc {
        keyword: "linear",
        summary: "Mark a type as linear (must be consumed exactly once)",
        detail: "Linear types cannot be silently dropped and require explicit consumption.",
        snippet: None,
    },
];

pub const ATTR_DOCS: &[AttrDoc] = &[
    AttrDoc {
        name: "derive",
        detail: "@derive(Copy, Eq, Ord, Hash, Show, std.Json)",
        doc: "Generate trait implementations at compile time. Note: `.clone()` is built-in in Blood — never write `@derive(Clone)`.",
        snippet: "derive(${1|Copy,Eq,Copy, Eq,Ord,Hash,Show,std.Json|})",
    },
    AttrDoc {
        name: "overflow",
        detail: "@overflow(wrap)",
        doc: "Opt a function or block into wrapping integer arithmetic instead of trapping on overflow.",
        snippet: "overflow(wrap)",
    },
    AttrDoc {
        name: "budget",
        detail: "@budget(...)",
        doc: "Enforce compile-time / profiler-checked performance budgets on hot functions.",
        snippet: "budget(${1:ns: 100})",
    },
    AttrDoc {
        name: "export",
        detail: "@export",
        doc: "Export a Blood function with C/Wasm ABI linkage.",
        snippet: "export",
    },
    AttrDoc {
        name: "ptr",
        detail: "@ptr",
        doc: "Mark FFI raw pointer slice boundary.",
        snippet: "ptr",
    },
];

pub const SERVICE_ENTRIES: &[StdEntry] = &[
    StdEntry {
        path: "std.sys.Host",
        label: "std.sys.Host",
        detail: "Bundle: Fs + Stdio + Env + Clock + Net",
        doc: "Standard host effect bundle. Provide at application root via `provide { std.sys.Host } { ... }`. Note: `std.os.Libc` is separate.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
    StdEntry {
        path: "std.sys.Fs",
        label: "std.sys.Fs",
        detail: "Service: Host filesystem operations",
        doc: "Provides `read_text`, `read`, `write`, `list`, `exists`, `make_dir_all`, `open`, `close`. Replaceable with `std.sys.MemFs` in tests.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
    StdEntry {
        path: "std.sys.MemFs",
        label: "std.sys.MemFs",
        detail: "Layer: In-memory filesystem for deterministic tests",
        doc: "Use in tests via `provide { std.sys.MemFs } { ... }`.",
        kind: CompletionItemKind::MODULE,
        insert_text: None,
    },
    StdEntry {
        path: "std.sys.Stdio",
        label: "std.sys.Stdio",
        detail: "Service: Standard input / output / error",
        doc: "Provides `read_in(mut b: std.bytes.Bytes) -> u64`, `write_out([u8])`, and `eprintln(str)`.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
    StdEntry {
        path: "std.sys.Env",
        label: "std.sys.Env",
        detail: "Service: Process environment variables & args",
        doc: "Provides `var(str) -> Option<str>` and `arg(u64) -> Option<str>`.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
    StdEntry {
        path: "std.os.Libc",
        label: "std.os.Libc",
        detail: "Service: Direct libc bindings (separate from Host)",
        doc: "Required by `std.os.print` / `std.os.eprint`. Not included in `std.sys.Host`.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
    StdEntry {
        path: "std.tasks.Tasks",
        label: "std.tasks.Tasks",
        detail: "Service: Structured concurrency scheduler",
        doc: "Use `provide { std.tasks.Tasks.Deterministic } { ... }` for deterministic concurrency tests.",
        kind: CompletionItemKind::INTERFACE,
        insert_text: None,
    },
];

pub const ERROR_ENTRIES: &[StdEntry] = &[
    StdEntry {
        path: "std.sys.IoError",
        label: "std.sys.IoError",
        detail: "Error: Filesystem / Stdio / OS I/O failure",
        doc: "Returned by `std.sys.Fs`, `std.sys.Stdio`, and socket operations.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
    StdEntry {
        path: "std.Malformed",
        label: "std.Malformed",
        detail: "Error: Invalid syntax, UTF-8, or numeric format",
        doc: "Returned by `parse_u64`, `parse_i64`, `parse_f64`, `Bytes.to_str`, and UTF-8 validation.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
    StdEntry {
        path: "NotFound",
        label: "NotFound",
        detail: "Error: Lookup key, element, or path not found",
        doc: "Returned by `Vec.get`, `Vec.pop`, `Map.get`, `str.find`, `std.path.parent`, `std.os.env`.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
    StdEntry {
        path: "std.Overflow",
        label: "std.Overflow",
        detail: "Error: Numeric range overflow",
        doc: "Returned by `std.num.parse_u64` / `parse_i64` when value exceeds range.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
    StdEntry {
        path: "std.json.Bad",
        label: "std.json.Bad",
        detail: "Error: Malformed JSON input or schema mismatch",
        doc: "Returned by `std.json.decode`, `Cursor.field`, and JSON formatting.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
    StdEntry {
        path: "std.os.Errno",
        label: "std.os.Errno",
        detail: "Error: Raw OS errno failure",
        doc: "Returned by low-level `std.os` functions.",
        kind: CompletionItemKind::STRUCT,
        insert_text: None,
    },
];

pub const STD_MEMBERS: &[StdEntry] = &[
    // Top-level `std.*`
    StdEntry { path: "std.Vec", label: "Vec", detail: "Growable contiguous array `Vec<T>` (prelude)", doc: "Prelude type. Auto-borrows as `[T]`. Indexing `v[i]` traps out of bounds; `.get(i)` fails `{ NotFound }`.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.Map", label: "Map", detail: "Hash map `Map<K, V>` (prelude)", doc: "Prelude type requiring `K: Eq + Hash`. Preserves insertion order until `.remove`.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.Set", label: "Set", detail: "Hash set `Set<T>` (prelude)", doc: "Prelude type requiring `T: Eq + Hash`.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.OrderedMap", label: "OrderedMap", detail: "Order-preserving map `std.OrderedMap<K, V>`", doc: "Not in prelude; preserves insertion order even across `.remove`.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.Option", label: "Option", detail: "Optional value `.Some(T)` | `.None` (prelude)", doc: "Use `.Some(v)` when type is known, else `Option.Some(v)`.", kind: CompletionItemKind::ENUM, insert_text: None },
    StdEntry { path: "std.Result", label: "Result", detail: "Explicit result `.Ok(T)` | `.Err(E)` (prelude)", doc: "Returned by `try expr`. Propagate with `?`.", kind: CompletionItemKind::ENUM, insert_text: None },
    StdEntry { path: "std.Malformed", label: "Malformed", detail: "struct Malformed { at: u64 }", doc: "Standard parse/UTF-8 error.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.Overflow", label: "Overflow", detail: "Numeric overflow error", doc: "Standard numeric overflow error.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.Json", label: "Json", detail: "trait std.Json (derivable via `@derive(std.Json)`)", doc: "JSON serialization/deserialization trait.", kind: CompletionItemKind::INTERFACE, insert_text: None },
    StdEntry { path: "std.bytes", label: "bytes", detail: "module std.bytes", doc: "Byte buffers (`Bytes`), UTF-8 validation, and raw byte helpers.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.text", label: "text", detail: "module std.text", doc: "String utilities: `join`, `show`, `push_u64`, `push_i64`, `from_utf8`, `decode_char`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.json", label: "json", detail: "module std.json", doc: "JSON `encode`, `decode`, `Cursor`, `format_pretty`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.num", label: "num", detail: "module std.num", doc: "Numeric parsing (`parse_u64`, `parse_i64`, `parse_f64`) and `min`/`max`/`clamp`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.math", label: "math", detail: "module std.math", doc: "Mathematical functions.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.path", label: "path", detail: "module std.path", doc: "Path manipulation: `join`, `parent`, `normalize`, `relative`, `OsPath`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.os", label: "os", detail: "module std.os", doc: "Process args, env, `Fd`, `Libc`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.sys", label: "sys", detail: "module std.sys", doc: "Effect services: `Host`, `Fs`, `MemFs`, `Stdio`, `Env`, `IoError`, `write_text`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.time", label: "time", detail: "module std.time", doc: "Durations (`millis`, `secs`, ...) and clocks.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.tasks", label: "tasks", detail: "module std.tasks", doc: "Structured concurrency: `Tasks`, `sleep`, channels, pools.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.mem", label: "mem", detail: "module std.mem", doc: "Memory utilities: `take(mut x)`, `replace(mut x, move v)`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.r#test", label: "r#test", detail: "module std.r#test", doc: "Test helpers such as `TempDir.with_prefix`.", kind: CompletionItemKind::MODULE, insert_text: None },

    // `std.sys.*`
    StdEntry { path: "std.sys.Host", label: "Host", detail: "Effect bundle: Fs + Stdio + Env + Clock + Net", doc: "Provide at entry point: `provide { std.sys.Host } { ... }`.", kind: CompletionItemKind::INTERFACE, insert_text: None },
    StdEntry { path: "std.sys.Fs", label: "Fs", detail: "Service: Filesystem operations", doc: "Functions: `read_text`, `read`, `write`, `list`, `exists`, `make_dir_all`, `open`, `close`.", kind: CompletionItemKind::INTERFACE, insert_text: None },
    StdEntry { path: "std.sys.MemFs", label: "MemFs", detail: "Layer: In-memory filesystem for tests", doc: "Use with `provide { std.sys.MemFs } { ... }`.", kind: CompletionItemKind::MODULE, insert_text: None },
    StdEntry { path: "std.sys.Stdio", label: "Stdio", detail: "Service: Standard I/O", doc: "Functions: `read_in`, `write_out`, `eprintln`.", kind: CompletionItemKind::INTERFACE, insert_text: None },
    StdEntry { path: "std.sys.Env", label: "Env", detail: "Service: Environment & CLI arguments", doc: "Functions: `var(str) -> Option<str>`, `arg(u64) -> Option<str>`.", kind: CompletionItemKind::INTERFACE, insert_text: None },
    StdEntry { path: "std.sys.IoError", label: "IoError", detail: "Error: I/O failure", doc: "Error type raised by `Fs` and `Stdio` operations.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.sys.write_text", label: "write_text", detail: "fn(path: str, text: str) needs { std.sys.Fs } fails { std.sys.IoError }", doc: "Write UTF-8 text to a file.", kind: CompletionItemKind::FUNCTION, insert_text: Some("write_text(${1:path}, ${2:text})?") },

    // `std.sys.Fs.*`
    StdEntry { path: "std.sys.Fs.read_text", label: "read_text", detail: "fn(path: str) -> str fails { std.sys.IoError, Malformed }", doc: "Read an entire file as valid UTF-8 text.", kind: CompletionItemKind::FUNCTION, insert_text: Some("read_text(${1:path})?") },
    StdEntry { path: "std.sys.Fs.read", label: "read", detail: "fn(path: str) -> Vec<u8> fails { std.sys.IoError }", doc: "Read an entire file as raw bytes.", kind: CompletionItemKind::FUNCTION, insert_text: Some("read(${1:path})?") },
    StdEntry { path: "std.sys.Fs.write", label: "write", detail: "fn(path: str, data: Vec<u8>) fails { std.sys.IoError }", doc: "Write bytes to a file.", kind: CompletionItemKind::FUNCTION, insert_text: Some("write(${1:path}, ${2:data})?") },
    StdEntry { path: "std.sys.Fs.list", label: "list", detail: "fn(path: str) -> Vec<std.sys.DirEntry> fails { std.sys.IoError }", doc: "List directory entries.", kind: CompletionItemKind::FUNCTION, insert_text: Some("list(${1:path})?") },
    StdEntry { path: "std.sys.Fs.exists", label: "exists", detail: "fn(path: str) -> bool fails { std.sys.IoError }", doc: "Check if a filesystem path exists.", kind: CompletionItemKind::FUNCTION, insert_text: Some("exists(${1:path})?") },
    StdEntry { path: "std.sys.Fs.make_dir_all", label: "make_dir_all", detail: "fn(path: str) fails { std.sys.IoError }", doc: "Recursively create directories.", kind: CompletionItemKind::FUNCTION, insert_text: Some("make_dir_all(${1:path})?") },

    // `std.sys.Stdio.*`
    StdEntry { path: "std.sys.Stdio.write_out", label: "write_out", detail: "fn(data: [u8]) fails { std.sys.IoError }", doc: "Write text or bytes to stdout (`str` auto-borrows as `[u8]`).", kind: CompletionItemKind::FUNCTION, insert_text: Some("write_out(${1:msg})?") },
    StdEntry { path: "std.sys.Stdio.read_in", label: "read_in", detail: "fn(mut buf: std.bytes.Bytes) -> u64 fails { std.sys.IoError }", doc: "Append bytes from stdin into `buf`; returns `0` on EOF.", kind: CompletionItemKind::FUNCTION, insert_text: Some("read_in(mut ${1:buf})?") },
    StdEntry { path: "std.sys.Stdio.eprintln", label: "eprintln", detail: "fn(msg: str)", doc: "Print a line to stderr.", kind: CompletionItemKind::FUNCTION, insert_text: Some("eprintln(${1:msg})") },

    // `std.sys.Env.*`
    StdEntry { path: "std.sys.Env.var", label: "var", detail: "fn(key: str) -> Option<str>", doc: "Read an environment variable.", kind: CompletionItemKind::FUNCTION, insert_text: Some("var(${1:key})") },
    StdEntry { path: "std.sys.Env.arg", label: "arg", detail: "fn(index: u64) -> Option<str>", doc: "Read the Nth command-line argument.", kind: CompletionItemKind::FUNCTION, insert_text: Some("arg(${1:0})") },

    // `std.os.*`
    StdEntry { path: "std.os.args", label: "args", detail: "fn() -> Vec<str> needs { std.sys.Env }", doc: "Return command-line arguments (excluding argv[0]).", kind: CompletionItemKind::FUNCTION, insert_text: Some("args()") },
    StdEntry { path: "std.os.env", label: "env", detail: "fn(key: str) -> str needs { std.sys.Env } fails { NotFound }", doc: "Look up an environment variable or fail `NotFound`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("env(${1:key})?") },
    StdEntry { path: "std.os.print", label: "print", detail: "fn(s: str) needs { std.os.Libc } fails { std.os.Errno }", doc: "Write to stdout via `Libc`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("print(${1:s})?") },
    StdEntry { path: "std.os.eprint", label: "eprint", detail: "fn(s: str) needs { std.os.Libc } fails { std.os.Errno }", doc: "Write to stderr via `Libc`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("eprint(${1:s})?") },

    // `std.bytes.*`
    StdEntry { path: "std.bytes.Bytes", label: "Bytes", detail: "struct std.bytes.Bytes", doc: "Owned growable 24-byte buffer. Auto-borrows as `[u8]`.", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.bytes.of_str", label: "of_str", detail: "fn(s: str) -> Vec<u8>", doc: "Copy UTF-8 bytes of a string into a `Vec<u8>`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("of_str(${1:s})") },
    StdEntry { path: "std.bytes.validate_utf8", label: "validate_utf8", detail: "fn(b: [u8]) fails { Malformed }", doc: "Validate that a byte slice is valid UTF-8.", kind: CompletionItemKind::FUNCTION, insert_text: Some("validate_utf8(${1:b})?") },
    StdEntry { path: "std.bytes.Bytes.new", label: "new", detail: "fn() -> std.bytes.Bytes", doc: "Create an empty `Bytes` buffer.", kind: CompletionItemKind::FUNCTION, insert_text: Some("new()") },
    StdEntry { path: "std.bytes.Bytes.with_capacity", label: "with_capacity", detail: "fn(cap: u64) -> std.bytes.Bytes", doc: "Create a `Bytes` buffer with preallocated capacity.", kind: CompletionItemKind::FUNCTION, insert_text: Some("with_capacity(${1:cap})") },

    // `std.text.*`
    StdEntry { path: "std.text.join", label: "join", detail: "fn(parts: Vec<str>, sep: str) -> str", doc: "Join strings with a separator.", kind: CompletionItemKind::FUNCTION, insert_text: Some("join(${1:parts}, ${2:\", \"})") },
    StdEntry { path: "std.text.show", label: "show", detail: "fn<T: Show>(v: T) -> str", doc: "Format a `Show` value as a string.", kind: CompletionItemKind::FUNCTION, insert_text: Some("show(${1:val})") },
    StdEntry { path: "std.text.push_u64", label: "push_u64", detail: "fn(mut s: str, n: u64)", doc: "Append decimal representation of `u64` to `s`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("push_u64(mut ${1:s}, ${2:n})") },
    StdEntry { path: "std.text.push_i64", label: "push_i64", detail: "fn(mut s: str, n: i64)", doc: "Append decimal representation of `i64` to `s`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("push_i64(mut ${1:s}, ${2:n})") },
    StdEntry { path: "std.text.from_utf8", label: "from_utf8", detail: "fn(move b: Vec<u8>) -> str fails { Malformed }", doc: "Convert owned bytes to `str` after UTF-8 validation.", kind: CompletionItemKind::FUNCTION, insert_text: Some("from_utf8(move ${1:bytes})?") },
    StdEntry { path: "std.text.from_utf8_slice", label: "from_utf8_slice", detail: "fn(b: [u8]) -> str fails { Malformed }", doc: "Copy validated UTF-8 slice into an owned `str`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("from_utf8_slice(${1:slice})?") },

    // `std.num.*`
    StdEntry { path: "std.num.parse_u64", label: "parse_u64", detail: "fn(s: str) -> u64 fails { Malformed, std.Overflow }", doc: "Parse base-10 unsigned 64-bit integer.", kind: CompletionItemKind::FUNCTION, insert_text: Some("parse_u64(${1:s})?") },
    StdEntry { path: "std.num.parse_i64", label: "parse_i64", detail: "fn(s: str) -> i64 fails { Malformed, std.Overflow }", doc: "Parse base-10 signed 64-bit integer.", kind: CompletionItemKind::FUNCTION, insert_text: Some("parse_i64(${1:s})?") },
    StdEntry { path: "std.num.parse_f64", label: "parse_f64", detail: "fn(s: str) -> f64 fails { Malformed }", doc: "Parse IEEE-754 64-bit float.", kind: CompletionItemKind::FUNCTION, insert_text: Some("parse_f64(${1:s})?") },
    StdEntry { path: "std.num.min", label: "min", detail: "fn<T: Ord>(move a: T, move b: T) -> T", doc: "Return the smaller of two values.", kind: CompletionItemKind::FUNCTION, insert_text: Some("min(${1:a}, ${2:b})") },
    StdEntry { path: "std.num.max", label: "max", detail: "fn<T: Ord>(move a: T, move b: T) -> T", doc: "Return the larger of two values.", kind: CompletionItemKind::FUNCTION, insert_text: Some("max(${1:a}, ${2:b})") },
    StdEntry { path: "std.num.clamp", label: "clamp", detail: "fn<T: Ord>(move x: T, move lo: T, move hi: T) -> T", doc: "Clamp `x` to `[lo, hi]`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("clamp(${1:x}, ${2:lo}, ${3:hi})") },

    // `std.json.*`
    StdEntry { path: "std.json.encode", label: "encode", detail: "fn<T: std.Json>(v: T) -> str", doc: "Encode a `@derive(std.Json)` value as compact JSON.", kind: CompletionItemKind::FUNCTION, insert_text: Some("encode(${1:val})") },
    StdEntry { path: "std.json.decode", label: "decode", detail: "fn<T: std.Json>(s: str) -> T fails { std.json.Bad }", doc: "Decode a JSON string into `T`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("decode(${1:text})?") },
    StdEntry { path: "std.json.format_pretty", label: "format_pretty", detail: "fn(s: str) -> str fails { std.json.Bad }", doc: "Pretty-print a JSON document.", kind: CompletionItemKind::FUNCTION, insert_text: Some("format_pretty(${1:text})?") },
    StdEntry { path: "std.json.Cursor", label: "Cursor", detail: "struct std.json.Cursor", doc: "Zero-allocation JSON traversal cursor (`Cursor.new([u8])`).", kind: CompletionItemKind::STRUCT, insert_text: None },
    StdEntry { path: "std.json.Bad", label: "Bad", detail: "Error: Malformed JSON", doc: "Error returned by `std.json` functions.", kind: CompletionItemKind::STRUCT, insert_text: None },

    // `std.path.*`
    StdEntry { path: "std.path.join", label: "join", detail: "fn(a: str, b: str) -> str", doc: "Join two path segments.", kind: CompletionItemKind::FUNCTION, insert_text: Some("join(${1:base}, ${2:child})") },
    StdEntry { path: "std.path.parent", label: "parent", detail: "fn(p: str) -> str fails { NotFound }", doc: "Return the parent directory of `p`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("parent(${1:path})?") },
    StdEntry { path: "std.path.normalize", label: "normalize", detail: "fn(p: str) -> str", doc: "Normalize redundant `.` / `..` / separators.", kind: CompletionItemKind::FUNCTION, insert_text: Some("normalize(${1:path})") },
    StdEntry { path: "std.path.relative", label: "relative", detail: "fn(base: str, p: str) -> str", doc: "Compute path relative to `base`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("relative(${1:base}, ${2:path})") },

    // `std.mem.*`
    StdEntry { path: "std.mem.take", label: "take", detail: "fn<T: Default>(mut slot: T) -> T", doc: "Move out of `slot` and leave its default value behind.", kind: CompletionItemKind::FUNCTION, insert_text: Some("take(mut ${1:slot})") },
    StdEntry { path: "std.mem.replace", label: "replace", detail: "fn<T>(mut slot: T, move value: T) -> T", doc: "Replace `slot` with `value` and return the previous owner.", kind: CompletionItemKind::FUNCTION, insert_text: Some("replace(mut ${1:slot}, move ${2:val})") },

    // `std.tasks.*`
    StdEntry { path: "std.tasks.sleep", label: "sleep", detail: "fn(d: std.time.Duration) needs { std.tasks.Tasks } fails { ... }", doc: "Suspend the current task for duration `d`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("sleep(std.time.millis(${1:100}))?") },
    StdEntry { path: "std.tasks.Tasks", label: "Tasks", detail: "Service: Structured concurrency runtime", doc: "Use `std.tasks.Tasks.Deterministic` in deterministic tests.", kind: CompletionItemKind::INTERFACE, insert_text: None },

    // `std.time.*`
    StdEntry { path: "std.time.millis", label: "millis", detail: "fn(ms: u64) -> std.time.Duration", doc: "Construct a `Duration` from milliseconds.", kind: CompletionItemKind::FUNCTION, insert_text: Some("millis(${1:100})") },
    StdEntry { path: "std.time.secs", label: "secs", detail: "fn(s: u64) -> std.time.Duration", doc: "Construct a `Duration` from seconds.", kind: CompletionItemKind::FUNCTION, insert_text: Some("secs(${1:1})") },

    // Prelude constructors (`Vec.*`, `Map.*`, `Set.*`, `Option.*`, `Result.*`)
    StdEntry { path: "Vec.new", label: "new", detail: "fn<T>() -> Vec<T>", doc: "Create an empty `Vec<T>`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("new()") },
    StdEntry { path: "Vec.with_capacity", label: "with_capacity", detail: "fn<T>(cap: u64) -> Vec<T>", doc: "Create a `Vec<T>` with preallocated capacity.", kind: CompletionItemKind::FUNCTION, insert_text: Some("with_capacity(${1:cap})") },
    StdEntry { path: "Map.new", label: "new", detail: "fn<K: Eq + Hash, V>() -> Map<K, V>", doc: "Create an empty `Map<K, V>`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("new()") },
    StdEntry { path: "Set.new", label: "new", detail: "fn<T: Eq + Hash>() -> Set<T>", doc: "Create an empty `Set<T>`.", kind: CompletionItemKind::FUNCTION, insert_text: Some("new()") },
    StdEntry { path: "Option.Some", label: "Some", detail: "Option<T>.Some(T)", doc: "Present optional value.", kind: CompletionItemKind::ENUM_MEMBER, insert_text: Some("Some(${1:val})") },
    StdEntry { path: "Option.None", label: "None", detail: "Option<T>.None", doc: "Absent optional value.", kind: CompletionItemKind::ENUM_MEMBER, insert_text: None },
    StdEntry { path: "Result.Ok", label: "Ok", detail: "Result<T, E>.Ok(T)", doc: "Success result value.", kind: CompletionItemKind::ENUM_MEMBER, insert_text: Some("Ok(${1:val})") },
    StdEntry { path: "Result.Err", label: "Err", detail: "Result<T, E>.Err(E)", doc: "Failure result value.", kind: CompletionItemKind::ENUM_MEMBER, insert_text: Some("Err(${1:err})") },
];

pub const BUILTIN_METHODS: &[MethodDoc] = &[
    // `str` methods
    MethodDoc {
        receiver: "str",
        name: "len",
        signature: "fn(self: str) -> u64",
        doc: "Byte length of the string (Blood law: `.len()`, not `.len`).",
        snippet: "len()",
    },
    MethodDoc {
        receiver: "str",
        name: "is_empty",
        signature: "fn(self: str) -> bool",
        doc: "Returns `true` if string has 0 bytes.",
        snippet: "is_empty()",
    },
    MethodDoc {
        receiver: "str",
        name: "byte",
        signature: "fn(self: str, idx: u64) -> u8",
        doc: "Return the UTF-8 byte at `idx`.",
        snippet: "byte(${1:0})",
    },
    MethodDoc {
        receiver: "str",
        name: "starts_with",
        signature: "fn(self: str, prefix: str) -> bool",
        doc: "Check whether string starts with `prefix`.",
        snippet: "starts_with(${1:prefix})",
    },
    MethodDoc {
        receiver: "str",
        name: "ends_with",
        signature: "fn(self: str, suffix: str) -> bool",
        doc: "Check whether string ends with `suffix`.",
        snippet: "ends_with(${1:suffix})",
    },
    MethodDoc {
        receiver: "str",
        name: "contains",
        signature: "fn(self: str, needle: str) -> bool",
        doc: "Check whether string contains `needle`.",
        snippet: "contains(${1:needle})",
    },
    MethodDoc {
        receiver: "str",
        name: "find",
        signature: "fn(self: str, needle: str) -> u64 fails { NotFound }",
        doc: "Find byte index of first match of `needle`.",
        snippet: "find(${1:needle})?",
    },
    MethodDoc {
        receiver: "str",
        name: "trim",
        signature: "fn(self: str) -> str",
        doc: "Return string with leading and trailing whitespace removed.",
        snippet: "trim()",
    },
    MethodDoc {
        receiver: "str",
        name: "split",
        signature: "fn(self: str, sep: str) -> Vec<str>",
        doc: "Split string by `sep`.",
        snippet: "split(${1:sep})",
    },
    MethodDoc {
        receiver: "str",
        name: "lines",
        signature: "fn(self: str) -> Vec<str>",
        doc: "Split string into lines.",
        snippet: "lines()",
    },
    MethodDoc {
        receiver: "str",
        name: "replace",
        signature: "fn(self: str, from: str, to: str) -> str",
        doc: "Replace occurrences of `from` with `to`.",
        snippet: "replace(${1:from}, ${2:to})",
    },
    MethodDoc {
        receiver: "str",
        name: "push",
        signature: "fn(mut self: str, s: str)",
        doc: "Append `s` in place.",
        snippet: "push(${1:s})",
    },
    MethodDoc {
        receiver: "str",
        name: "chars",
        signature: "fn(self: str) -> std.text.Chars",
        doc: "Iterate Unicode scalar values (`u32`).",
        snippet: "chars()",
    },
    MethodDoc {
        receiver: "str",
        name: "clone",
        signature: "fn(self: str) -> str",
        doc: "Built-in deep clone.",
        snippet: "clone()",
    },
    // `Vec` methods
    MethodDoc {
        receiver: "Vec",
        name: "len",
        signature: "fn(self: Vec<T>) -> u64",
        doc: "Number of elements in the vector.",
        snippet: "len()",
    },
    MethodDoc {
        receiver: "Vec",
        name: "is_empty",
        signature: "fn(self: Vec<T>) -> bool",
        doc: "Returns `true` if vector has no elements.",
        snippet: "is_empty()",
    },
    MethodDoc {
        receiver: "Vec",
        name: "push",
        signature: "fn(mut self: Vec<T>, move x: T)",
        doc: "Append `x` to the end of the vector.",
        snippet: "push(${1:val})",
    },
    MethodDoc {
        receiver: "Vec",
        name: "pop",
        signature: "fn(mut self: Vec<T>) -> T fails { NotFound }",
        doc: "Remove and return the last element.",
        snippet: "pop()?",
    },
    MethodDoc {
        receiver: "Vec",
        name: "get",
        signature: "fn(self: Vec<T>, idx: u64) -> T fails { NotFound }",
        doc: "Get element at `idx` or fail `NotFound`.",
        snippet: "get(${1:idx})?",
    },
    MethodDoc {
        receiver: "Vec",
        name: "get_view",
        signature: "fn(self: Vec<T>, idx: u64) -> Option<view T>",
        doc: "Borrow a zero-copy view of element at `idx`.",
        snippet: "get_view(${1:idx})",
    },
    MethodDoc {
        receiver: "Vec",
        name: "get_cloned",
        signature: "fn(self: Vec<T>, idx: u64) -> Option<T>",
        doc: "Clone element at `idx` if present.",
        snippet: "get_cloned(${1:idx})",
    },
    MethodDoc {
        receiver: "Vec",
        name: "contains",
        signature: "fn(self: Vec<T>, x: T) -> bool",
        doc: "Check if `x` is present.",
        snippet: "contains(${1:val})",
    },
    MethodDoc {
        receiver: "Vec",
        name: "clear",
        signature: "fn(mut self: Vec<T>)",
        doc: "Remove all elements.",
        snippet: "clear()",
    },
    MethodDoc {
        receiver: "Vec",
        name: "sort",
        signature: "fn(mut self: Vec<T>)",
        doc: "Sort elements in ascending `Ord` order.",
        snippet: "sort()",
    },
    MethodDoc {
        receiver: "Vec",
        name: "view_of",
        signature: "fn(self: Vec<T>) -> [T]",
        doc: "Borrow slice view `[T]`.",
        snippet: "view_of()",
    },
    MethodDoc {
        receiver: "Vec",
        name: "clone",
        signature: "fn(self: Vec<T>) -> Vec<T>",
        doc: "Built-in deep clone.",
        snippet: "clone()",
    },
    // `Map` methods
    MethodDoc {
        receiver: "Map",
        name: "len",
        signature: "fn(self: Map<K, V>) -> u64",
        doc: "Number of entries in the map.",
        snippet: "len()",
    },
    MethodDoc {
        receiver: "Map",
        name: "insert",
        signature: "fn(mut self: Map<K, V>, move k: K, move v: V)",
        doc: "Insert or update key/value.",
        snippet: "insert(${1:key}, ${2:val})",
    },
    MethodDoc {
        receiver: "Map",
        name: "remove",
        signature: "fn(mut self: Map<K, V>, k: K) -> Option<V>",
        doc: "Remove entry by key.",
        snippet: "remove(${1:key})",
    },
    MethodDoc {
        receiver: "Map",
        name: "contains",
        signature: "fn(self: Map<K, V>, k: K) -> bool",
        doc: "Check if key exists.",
        snippet: "contains(${1:key})",
    },
    MethodDoc {
        receiver: "Map",
        name: "get",
        signature: "fn(self: Map<K, V>, k: K) -> V fails { NotFound }",
        doc: "Lookup value by key or fail `NotFound`.",
        snippet: "get(${1:key})?",
    },
    MethodDoc {
        receiver: "Map",
        name: "lookup",
        signature: "fn(self: Map<K, V>, k: K) -> Option<V>",
        doc: "Lookup value as `Option<V>`.",
        snippet: "lookup(${1:key})",
    },
    MethodDoc {
        receiver: "Map",
        name: "get_view",
        signature: "fn(self: Map<K, V>, k: K) -> Option<view V>",
        doc: "Borrow a read-only view of the value.",
        snippet: "get_view(${1:key})",
    },
    MethodDoc {
        receiver: "Map",
        name: "keys_view",
        signature: "fn(self: Map<K, V>) -> [K]",
        doc: "Borrow a slice view of all keys.",
        snippet: "keys_view()",
    },
    // `Set` methods
    MethodDoc {
        receiver: "Set",
        name: "len",
        signature: "fn(self: Set<T>) -> u64",
        doc: "Number of elements in the set.",
        snippet: "len()",
    },
    MethodDoc {
        receiver: "Set",
        name: "insert",
        signature: "fn(mut self: Set<T>, move x: T) -> bool",
        doc: "Insert `x`; returns `true` if newly inserted.",
        snippet: "insert(${1:val})",
    },
    MethodDoc {
        receiver: "Set",
        name: "remove",
        signature: "fn(mut self: Set<T>, x: T) -> bool",
        doc: "Remove `x`; returns `true` if present.",
        snippet: "remove(${1:val})",
    },
    MethodDoc {
        receiver: "Set",
        name: "contains",
        signature: "fn(self: Set<T>, x: T) -> bool",
        doc: "Check membership.",
        snippet: "contains(${1:val})",
    },
    MethodDoc {
        receiver: "Set",
        name: "items_view",
        signature: "fn(self: Set<T>) -> [T]",
        doc: "Borrow a slice view of all set items.",
        snippet: "items_view()",
    },
    // `Bytes` methods
    MethodDoc {
        receiver: "Bytes",
        name: "len",
        signature: "fn(self: Bytes) -> u64",
        doc: "Byte length of buffer.",
        snippet: "len()",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "is_empty",
        signature: "fn(self: Bytes) -> bool",
        doc: "Returns `true` if buffer is empty.",
        snippet: "is_empty()",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "push_byte",
        signature: "fn(mut self: Bytes, b: u8)",
        doc: "Append a single byte.",
        snippet: "push_byte(${1:b})",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "push_str",
        signature: "fn(mut self: Bytes, s: str)",
        doc: "Append UTF-8 bytes of `s`.",
        snippet: "push_str(${1:s})",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "push_bytes",
        signature: "fn(mut self: Bytes, b: [u8])",
        doc: "Append a byte slice.",
        snippet: "push_bytes(${1:slice})",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "push_u64",
        signature: "fn(mut self: Bytes, n: u64)",
        doc: "Append decimal ASCII text for `u64`.",
        snippet: "push_u64(${1:n})",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "to_str",
        signature: "fn(self: Bytes) -> str fails { Malformed }",
        doc: "Validate UTF-8 and convert to owned `str`.",
        snippet: "to_str()?",
    },
    MethodDoc {
        receiver: "Bytes",
        name: "clear",
        signature: "fn(mut self: Bytes)",
        doc: "Reset buffer length to 0.",
        snippet: "clear()",
    },
    // `Option` & `Result` methods
    MethodDoc {
        receiver: "Option",
        name: "is_some",
        signature: "fn(self: Option<T>) -> bool",
        doc: "Returns `true` if `.Some(_)`.",
        snippet: "is_some()",
    },
    MethodDoc {
        receiver: "Option",
        name: "is_none",
        signature: "fn(self: Option<T>) -> bool",
        doc: "Returns `true` if `.None`.",
        snippet: "is_none()",
    },
    MethodDoc {
        receiver: "Option",
        name: "unwrap_or",
        signature: "fn(move self: Option<T>, move fallback: T) -> T",
        doc: "Extract inner value or return `fallback` (tip: `opt ?? fallback` is shorter).",
        snippet: "unwrap_or(${1:fallback})",
    },
    MethodDoc {
        receiver: "Result",
        name: "is_ok",
        signature: "fn(self: Result<T, E>) -> bool",
        doc: "Returns `true` if `.Ok(_)`.",
        snippet: "is_ok()",
    },
    MethodDoc {
        receiver: "Result",
        name: "is_err",
        signature: "fn(self: Result<T, E>) -> bool",
        doc: "Returns `true` if `.Err(_)`.",
        snippet: "is_err()",
    },
    MethodDoc {
        receiver: "Result",
        name: "ok",
        signature: "fn(move self: Result<T, E>) -> Option<T>",
        doc: "Convert `.Ok(v)` to `.Some(v)` and `.Err(_)` to `.None`.",
        snippet: "ok()",
    },
    MethodDoc {
        receiver: "Result",
        name: "err",
        signature: "fn(move self: Result<T, E>) -> Option<E>",
        doc: "Convert `.Err(e)` to `.Some(e)` and `.Ok(_)` to `.None`.",
        snippet: "err()",
    },
    // Numeric conversions (Blood has no `as` keyword)
    MethodDoc {
        receiver: "num",
        name: "to_u64",
        signature: "fn(self) -> u64",
        doc: "Convert numeric value to `u64` (Blood uses `.to_*()` instead of `as`).",
        snippet: "to_u64()",
    },
    MethodDoc {
        receiver: "num",
        name: "to_i64",
        signature: "fn(self) -> i64",
        doc: "Convert numeric value to `i64`.",
        snippet: "to_i64()",
    },
    MethodDoc {
        receiver: "num",
        name: "to_f64",
        signature: "fn(self) -> f64",
        doc: "Convert numeric value to `f64`.",
        snippet: "to_f64()",
    },
    MethodDoc {
        receiver: "num",
        name: "to_u8",
        signature: "fn(self) -> u8",
        doc: "Convert numeric value to `u8`.",
        snippet: "to_u8()",
    },
];

pub fn lookup_keyword(word: &str) -> Option<&'static KeywordDoc> {
    KEYWORD_DOCS.iter().find(|k| k.keyword == word)
}

pub fn lookup_std_entry(path: &str) -> Option<&'static StdEntry> {
    STD_MEMBERS
        .iter()
        .chain(SERVICE_ENTRIES.iter())
        .chain(ERROR_ENTRIES.iter())
        .find(|e| e.path == path)
}

pub fn std_children(prefix: &str) -> Vec<&'static StdEntry> {
    let want = format!("{prefix}.");
    STD_MEMBERS
        .iter()
        .filter(|e| {
            if let Some(rest) = e.path.strip_prefix(&want) {
                !rest.contains('.')
            } else {
                false
            }
        })
        .collect()
}

pub fn methods_for_type(ty: &str) -> Vec<&'static MethodDoc> {
    let base = ty
        .trim()
        .strip_prefix("view ")
        .unwrap_or(ty.trim())
        .split('<')
        .next()
        .unwrap_or("")
        .rsplit('.')
        .next()
        .unwrap_or("");

    let bucket = match base {
        "str" => "str",
        "Vec" => "Vec",
        "Map" | "OrderedMap" => "Map",
        "Set" => "Set",
        "Bytes" => "Bytes",
        "Option" => "Option",
        "Result" => "Result",
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "i128"
        | "isize" | "f16" | "f32" | "f64" => "num",
        _ => return Vec::new(),
    };

    BUILTIN_METHODS
        .iter()
        .filter(|m| m.receiver == bucket)
        .collect()
}
