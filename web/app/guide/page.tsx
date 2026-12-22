import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Learning Guide",
  description:
    "Learn REVOLANG (.revo) step by step with working code examples: variables, operators, conditions, match/case, loops, functions, OOP, modules, exceptions, async/await, and native compilation.",
  alternates: {
    canonical: "/guide",
  },
};

const LESSONS = [
  {
    id: "hello",
    title: "1. Hello World",
    note: "Save as hello.revo and run with `revo hello.revo` (or press F5 in REVOLANG IDLE).",
    code: `# My first REVOLANG program
show "Hello, REVOLANG!"`,
  },
  {
    id: "vars",
    title: "2. Variables, Constants & Types",
    note: "Use `remember` for mutable variables and `define` for immutable constants. No silent type coercions.",
    code: `remember name as "Vijay"
remember age as 19
remember score as 92.5
remember active as true
define MAX_ATTEMPTS as 5

show "Name: " plus name
show "Age: " plus to_text(age)`,
  },
  {
    id: "cond",
    title: "3. Conditionals & Pattern Matching",
    note: "Curly braces `{ }` define blocks — indentation is optional.",
    code: `remember marks as 85
if marks is at least 90 {
    show "Grade A+"
} otherwise if marks is at least 75 {
    show "Grade A"
} otherwise {
    show "Keep practicing"
}

match marks {
    case 100 { show "Perfect!" }
    case 85 { show "Great score!" }
    otherwise { show "Good effort!" }
}`,
  },
  {
    id: "loops",
    title: "4. Loops (`repeat`, `for each`, `while`)",
    note: "Supports `break` and `continue` inside every loop.",
    code: `repeat 3 times {
    show "REVOLANG rocks!"
}

remember sum_val as 0
repeat i from 1 to 10 {
    if i remainder of 2 is equal to 0 { continue }
    update sum_val by adding i
}
show "Odd sum = " plus to_text(sum_val)`,
  },
  {
    id: "funcs",
    title: "5. Functions & Recursion",
    note: "Call functions using either `fn using a and b` or `fn(a, b)`.",
    code: `create a function called fib with n : Integer returns Integer {
    if n is at most 1 { return n }
    return (fib using n minus 1) plus (fib using n minus 2)
}
show fib using 10`,
  },
  {
    id: "collections",
    title: "6. Collections (`List` & `Map`)",
    note: "Built-in helpers include `sort`, `unique`, `zip`, `list_sum`, `list_avg`, `flatten`, `chunk`, and `json_stringify`.",
    code: `remember nums as [30, 10, 20, 40]
show sort(nums)
show list_sum(nums)
show list_avg(nums)

remember user as { "name": "Aarav", "role": "student" }
show json_stringify(user)`,
  },
  {
    id: "oop",
    title: "7. Object-Oriented Programming",
    note: "Supports classes, constructors, properties, methods, `this`, and single inheritance via `extends`.",
    code: `class Animal {
    remember name as "Creature"
    create a function called speak {
        show this.name plus " makes a sound"
    }
}

class Dog extends Animal {
    constructor with name {
        update this.name to name
    }
    create a function called speak {
        show this.name plus " barks"
    }
}

remember pet as new Dog("Rex")
pet.speak()`,
  },
  {
    id: "modules",
    title: "8. Multi-File Modules & Exceptions",
    note: "Exports are explicit; non-exported declarations stay private to the module.",
    code: `# math_lib.revo
export create a function called square with x {
    return x multiplied by x
}

# main.revo
import "math_lib.revo"
try {
    show square(6)
    remember bad as 10 divided by 0
} catch error {
    show "Caught: " plus error.kind
} finally {
    show "Always runs"
}`,
  },
  {
    id: "async",
    title: "9. Threaded Async / Await & Native Compilation",
    note: "Awaited Send-safe calls run on OS worker threads inheriting remaining step/timeout/heap limits.",
    code: `create a function called compute with a and b {
    return (a multiplied by b) plus 2
}
show await compute(8, 5)

# Compile to standalone native .exe:
# revo build app.revo --backend cranelift --release
# revo build app.revo --backend llvm --release`,
  },
];

export default function GuidePage() {
  return (
    <div className="mx-auto max-w-4xl px-6 py-16">
      <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
        Official Learning Guide
      </span>
      <h1 className="mt-4 text-4xl font-extrabold tracking-tight">
        Learn REVOLANG
      </h1>
      <p className="mt-3 text-[#a0a0b2]">
        Everything students and developers need to start writing, running, and natively
        compiling <code>.revo</code> programs in minutes.
      </p>

      <div className="mt-8 space-y-6">
        {LESSONS.map((l) => (
          <section
            key={l.id}
            id={l.id}
            className="overflow-hidden rounded-2xl border border-[#262632] bg-[#111116]"
          >
            <div className="border-b border-[#262632] bg-[#17171f] px-5 py-3">
              <h2 className="text-lg font-bold text-[#f2d472]">{l.title}</h2>
              <p className="mt-0.5 text-xs text-[#a0a0b2]">{l.note}</p>
            </div>
            <pre className="overflow-x-auto bg-[#0c0c10] p-5 text-[13.5px] leading-relaxed text-[#e8e8f2]">
              {l.code}
            </pre>
          </section>
        ))}
      </div>
    </div>
  );
}
