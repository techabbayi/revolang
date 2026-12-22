import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "License & Attribution",
  description: "REVOLANG open-source dual license (MIT OR Apache-2.0) and official copyright notice.",
  alternates: {
    canonical: "/license",
  },
};

export default function LicensePage() {
  return (
    <div className="mx-auto max-w-3xl px-6 py-16 space-y-8">
      <div>
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
          Legal · Open Source
        </span>
        <h1 className="mt-4 text-4xl font-extrabold tracking-tight">License &amp; Attribution</h1>
        <p className="mt-3 text-[#a0a0b2]">
          REVOLANG is free, open-source software dual-licensed under{" "}
          <strong className="text-[#f3f3f7]">MIT OR Apache-2.0</strong> (the same industry-standard model used by Rust).
        </p>
      </div>

      <section className="rounded-2xl border border-[#262632] bg-[#111116] p-6 space-y-2 text-sm text-[#c8c8d4]">
        <h2 className="text-lg font-bold text-[#f2d472]">Official Copyright Notice</h2>
        <p><strong>Copyright (c) 2026 techabbayi</strong> (<a href="https://github.com/techabbayi" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">github.com/techabbayi</a>)</p>
        <p><strong>Organization:</strong> Sr Digital Telugu — Telugu Developer Community</p>
        <p><strong>On behalf of:</strong> <a href="https://github.com/AI-LAB-SCHOOL-INDIA" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">AI Lab School India</a></p>
        <p><strong>Repository:</strong> <a href="https://github.com/techabbayi/revolang" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">github.com/techabbayi/revolang</a></p>
      </section>

      <section className="rounded-2xl border border-[#262632] bg-[#111116] p-6 space-y-3 text-sm text-[#a0a0b2]">
        <h2 className="text-lg font-bold text-[#f2d472]">What You Are Allowed To Do</h2>
        <ul className="list-disc pl-5 space-y-1.5">
          <li>Use REVOLANG freely for personal, educational, academic, and commercial projects.</li>
          <li>Modify, distribute, fork, and contribute improvements under either the MIT or Apache-2.0 license.</li>
          <li>Apache-2.0 additionally provides an explicit patent license grant from contributors.</li>
          <li>Please retain copyright notices when redistributing the source code or binaries.</li>
        </ul>
      </section>

      <section className="flex flex-wrap gap-3 text-sm">
        <a href="https://github.com/techabbayi/revolang/blob/main/LICENSE-MIT" target="_blank" rel="noopener noreferrer" className="rounded-lg border border-[#262632] bg-[#111116] px-4 py-2 font-semibold text-[#f2d472] hover:border-[#d4af37]">
          View Full MIT License
        </a>
        <a href="https://github.com/techabbayi/revolang/blob/main/LICENSE-APACHE" target="_blank" rel="noopener noreferrer" className="rounded-lg border border-[#262632] bg-[#111116] px-4 py-2 font-semibold text-[#f2d472] hover:border-[#d4af37]">
          View Full Apache-2.0 License
        </a>
        <a href="https://github.com/techabbayi/revolang/blob/main/NOTICE" target="_blank" rel="noopener noreferrer" className="rounded-lg border border-[#262632] bg-[#111116] px-4 py-2 font-semibold text-[#f2d472] hover:border-[#d4af37]">
          View NOTICE File
        </a>
      </section>
    </div>
  );
}
