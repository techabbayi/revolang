import Link from "next/link";

const BENCHMARKS = [
  { name: "C (gcc -O3)", ms: 63.39, pct: 5.6, revo: false },
  { name: "REVOLANG Native (Cranelift)", ms: 80.64, pct: 7.1, revo: true },
  { name: "REVOLANG Native (LLVM -O3)", ms: 87.84, pct: 7.7, revo: true },
  { name: "Node.js (V8)", ms: 264.89, pct: 23.2, revo: false },
  { name: "Python 3.x", ms: 505.45, pct: 44.3, revo: false },
  { name: "REVOLANG AST Interpreter", ms: 825.71, pct: 72.4, revo: true },
  { name: "REVOLANG Bytecode VM", ms: 1139.86, pct: 100, revo: true },
];

const FEATURES = [
  {
    title: "Dual Native Compilers",
    desc: "Compile .revo programs directly to standalone executables using pure-Rust Cranelift or LLVM clang -O3.",
  },
  {
    title: "Deny-by-Default Security",
    desc: "Filesystem, env, and HTTP access require explicit flags. Built-in SSRF guard, resource caps, and Windows Job Object sandboxing.",
  },
  {
    title: "Cycle-Safe Runtime & Async",
    desc: "Pure-Rust CycleCollector breaks unreachable reference cycles. Threaded await propagates step, depth, timeout, and heap budgets.",
  },
  {
    title: "REVOLANG IDLE & LSP",
    desc: "Includes a custom Obsidian & Gold desktop IDE plus a full stdio LSP (symbols, definition, references, rename, code actions).",
  },
  {
    title: "Zero-Subprocess SHA-256",
    desc: "Pure safe Rust FIPS 180-4 hashing powers revo.lock and revo verify-lock with zero external shell-outs.",
  },
  {
    title: "Open Source & AI-Ready",
    desc: "Dual-licensed MIT OR Apache-2.0. Runs 100% offline with optional sandboxed MCP agent tools.",
  },
];

export default function HomePage() {
  return (
    <div className="mx-auto max-w-6xl px-6">
      {/* Hero */}
      <section className="py-20 text-center">
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-4 py-1 text-xs font-semibold tracking-wide text-[#f2d472]">
          v0.1.0 Public Beta · Open Source (MIT OR Apache-2.0)
        </span>
        <h1 className="mx-auto mt-6 max-w-3xl text-4xl font-extrabold tracking-tight sm:text-6xl leading-[1.08]">
          Code in English.{" "}
          <span className="bg-gradient-to-r from-[#f2d472] to-[#d4af37] bg-clip-text text-transparent">
            Think in Logic.
          </span>
        </h1>
        <p className="mx-auto mt-5 max-w-2xl text-lg text-[#a0a0b2]">
          REVOLANG (<code className="text-[#f2d472]">.revo</code>) is an independent,
          English-first programming language built in Rust with an AST interpreter,
          Bytecode VM, native <strong className="text-[#f3f3f7]">Cranelift &amp; LLVM -O3</strong>{" "}
          compilers, OS sandboxing, and its own desktop IDE.
        </p>
        <div className="mt-8 flex flex-wrap justify-center gap-3.5">
          <Link
            href="/download"
            className="rounded-xl bg-gradient-to-r from-[#f2d472] to-[#d4af37] px-6 py-3 font-bold text-[#0b0b0d] hover:opacity-95 transition"
          >
            Download REVOLANG v0.1.0
          </Link>
          <Link
            href="/guide"
            className="rounded-xl border border-[#262632] bg-[#111116] px-6 py-3 font-semibold text-[#f3f3f7] hover:border-[#d4af37] transition"
          >
            Read Learning Guide
          </Link>
          <a
            href="https://github.com/techabbayi/revolang"
            target="_blank"
            rel="noopener noreferrer"
            className="rounded-xl border border-[#262632] bg-[#111116] px-6 py-3 font-semibold text-[#a0a0b2] hover:border-[#d4af37] hover:text-[#f3f3f7] transition"
          >
            Star on GitHub
          </a>
        </div>
      </section>

      {/* Code Showcase */}
      <section className="grid gap-6 md:grid-cols-[1.15fr_0.85fr]">
        <div className="overflow-hidden rounded-2xl border border-[#262632] bg-[#0d0d12]">
          <div className="flex items-center justify-between border-b border-[#262632] bg-[#17171f] px-4 py-2.5 text-xs uppercase tracking-widest text-[#f2d472]">
            <span>example.revo</span>
            <span>Whitespace-Independent</span>
          </div>
          <pre className="overflow-x-auto p-5 text-[13.5px] leading-relaxed text-[#e8e8f2]">{`# Clean English syntax with explicit { } blocks
remember language as "REVOLANG"
remember age as 19

if age is at least 18 {
    show "Welcome to " plus language
} otherwise {
    show "Access denied"
}

match age {
    case 19 { show "Builder tier unlocked" }
    otherwise { show "Standard tier" }
}

create a function called fib with n {
    if n is at most 1 { return n }
    return (fib using n minus 1) plus (fib using n minus 2)
}
show fib using 10`}</pre>
        </div>

        <div className="flex flex-col justify-between rounded-2xl border border-[#262632] bg-[#111116] p-6">
          <div>
            <h2 className="text-xl font-bold text-[#f2d472]">One Frontend. Four Engines.</h2>
            <p className="mt-2 text-sm text-[#a0a0b2]">
              Not a wrapper or transpiler. REVOLANG owns its grammar, lexer, parser, AST,
              semantic checker, <code>REVOIR</code>, and runtime — run interactively or
              compile to standalone native executables.
            </p>
          </div>
          <pre className="mt-4 overflow-x-auto rounded-xl border border-[#262632] bg-[#0a0a0e] p-4 text-xs leading-relaxed text-[#d7e7c8]">{`revo                          # Interactive REPL
revo app.revo                 # AST Interpreter
revo run --engine vm app.revo # Bytecode VM
revo build app.revo --release # Cranelift native
revo build app.revo --backend llvm --release
revo run app.revo --os-sandbox`}</pre>
        </div>
      </section>

      {/* Features */}
      <section className="py-16">
        <h2 className="text-3xl font-bold tracking-tight">Engineered for Humans &amp; AI Agents</h2>
        <p className="mt-2 text-[#a0a0b2]">
          26-crate Rust workspace · 25 crates strictly <code>unsafe_code = &quot;forbid&quot;</code> · Verified with tests &amp; clippy.
        </p>
        <div className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((f) => (
            <div key={f.title} className="rounded-2xl border border-[#262632] bg-[#111116] p-6">
              <h3 className="font-bold text-[#f2d472]">{f.title}</h3>
              <p className="mt-2 text-sm text-[#a0a0b2]">{f.desc}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Why Choose REVOLANG */}
      <section id="why" className="py-12">
        <h2 className="text-3xl font-bold tracking-tight">Why Choose REVOLANG?</h2>
        <p className="mt-2 max-w-2xl text-[#a0a0b2]">
          Designed to combine beginner-friendly English clarity with serious Rust-powered native performance and security.
        </p>
        <div className="mt-6 overflow-x-auto rounded-2xl border border-[#262632] bg-[#111116]">
          <table className="w-full min-w-[600px] text-left text-sm">
            <thead>
              <tr className="border-b border-[#262632] bg-[#17171f] text-xs uppercase tracking-wider text-[#f2d472]">
                <th className="px-5 py-3.5">Capability</th>
                <th className="px-5 py-3.5">REVOLANG</th>
                <th className="px-5 py-3.5 text-[#a0a0b2]">Python</th>
                <th className="px-5 py-3.5 text-[#a0a0b2]">Java / C++</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#262632]">
              {[
                ["Readable English-first syntax", "Yes (standardized)", "Partial", "No"],
                ["Whitespace-independent { } blocks", "Yes", "No (indentation)", "Yes"],
                ["Built-in VM AND Native Compiler", "Both (Cranelift + LLVM)", "No (interpreted)", "JVM / Native only"],
                ["Deny-by-default capability sandbox", "Built-in + OS sandbox", "No", "No"],
                ["Ships with Obsidian & Gold IDE", "REVOLANG IDLE included", "IDLE (basic)", "Separate install"],
                ["Zero AI runtime dependency + MCP", "Built-in", "Manual", "Manual"],
              ].map(([cap, revo, py, jc]) => (
                <tr key={cap} className="hover:bg-[#17171f]/40">
                  <td className="px-5 py-3.5 font-medium text-[#f3f3f7]">{cap}</td>
                  <td className="px-5 py-3.5 font-semibold text-[#f2d472]">{revo}</td>
                  <td className="px-5 py-3.5 text-[#a0a0b2]">{py}</td>
                  <td className="px-5 py-3.5 text-[#a0a0b2]">{jc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Use Cases */}
      <section id="use-cases" className="py-12">
        <h2 className="text-3xl font-bold tracking-tight">Built for Real-World Use Cases</h2>
        <p className="mt-2 max-w-2xl text-[#a0a0b2]">
          From writing your very first loop in a classroom to compiling fast, sandboxed native utilities.
        </p>
        <div className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {[
            {
              title: "Students & Beginners",
              desc: "Learn variables, logic, loops, functions, and OOP in clear English with friendly diagnostics and zero setup friction.",
            },
            {
              title: "Fast Native CLI Tools",
              desc: "Write readable scripts and compile them into standalone .exe binaries with Cranelift or LLVM -O3 for near-C startup and speed.",
            },
            {
              title: "Safe AI Agent Execution",
              desc: "Validate and run AI-generated code through parse → semantic → lint → bytecode checks inside deny-by-default sandboxes.",
            },
            {
              title: "Data & Automation Scripts",
              desc: "Parse CSV & JSON, transform lists and maps, write files atomically, and compute pure-Rust SHA-256 checksums offline.",
            },
            {
              title: "Schools & Coding Labs",
              desc: "Install once on Windows lab PCs with REVOLANG IDLE, .revo file support, and offline execution — no internet required.",
            },
            {
              title: "Compiler & Systems Learning",
              desc: "Explore a real, readable 26-crate Rust compiler covering lexing, Pratt parsing, type checking, REVOIR, VM, Cranelift, and LLVM.",
            },
          ].map((u) => (
            <div key={u.title} className="rounded-2xl border border-[#262632] bg-[#111116] p-6">
              <h3 className="font-bold text-[#f2d472]">{u.title}</h3>
              <p className="mt-2 text-sm text-[#a0a0b2]">{u.desc}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Benchmarks */}
      <section id="benchmarks" className="py-8">
        <h2 className="text-3xl font-bold tracking-tight">Real Measured Benchmarks</h2>
        <p className="mt-2 text-sm text-[#a0a0b2]">
          Workload: recursive <code>fib(24)</code> + loop <code>sum(1..10000)</code> · Intel Core i7-13620H · Windows 11 · Warm-up: 1, Runs: 5 (end-to-end median including startup).
        </p>
        <div className="mt-6 rounded-2xl border border-[#262632] bg-[#111116] p-6">
          {BENCHMARKS.map((b) => (
            <div
              key={b.name}
              className="grid grid-cols-[160px_1fr_80px] sm:grid-cols-[240px_1fr_90px] items-center gap-4 border-b border-white/5 py-3 text-sm last:border-b-0"
            >
              <span className={b.revo ? "font-semibold text-[#f3f3f7]" : "text-[#a0a0b2]"}>
                {b.name}
              </span>
              <div className="h-3.5 overflow-hidden rounded-full bg-[#1d1d26]">
                <div
                  className={
                    b.revo
                      ? "h-full rounded-full bg-gradient-to-r from-[#d4af37] to-[#f2d472]"
                      : "h-full rounded-full bg-[#4a4a60]"
                  }
                  style={{ width: `${b.pct}%` }}
                />
              </div>
              <span className="text-right font-mono text-xs text-[#f3f3f7]">
                {b.ms.toFixed(2)} ms
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* Desktop IDE Preview */}
      <section className="py-12">
        <h2 className="text-3xl font-bold tracking-tight">Ships With REVOLANG IDLE</h2>
        <p className="mt-2 text-[#a0a0b2]">
          A clean Obsidian &amp; Gold desktop IDE with multi-tab editing, autocomplete (<code>Ctrl+Space</code>), real-time error highlighting, and built-in stdin for <code>ask</code>.
        </p>
        <div className="mt-6 overflow-hidden rounded-2xl border border-[#262632] bg-[#0d0d12]">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src="/revo-idle-editor.png"
            alt="REVOLANG IDLE — Obsidian & Gold Desktop IDE"
            className="w-full object-cover"
          />
        </div>
      </section>
    </div>
  );
}
