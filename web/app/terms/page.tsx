import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Terms of Use",
  description: "Terms of use for REVOLANG software, documentation, and website.",
  alternates: {
    canonical: "/terms",
  },
};

export default function TermsPage() {
  return (
    <div className="mx-auto max-w-3xl px-6 py-16 space-y-6">
      <div>
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
          Legal · Terms
        </span>
        <h1 className="mt-4 text-4xl font-extrabold tracking-tight">Terms of Use</h1>
        <p className="mt-2 text-sm text-[#a0a0b2]">Last updated: December 22, 2026</p>
      </div>

      <section className="rounded-2xl border border-[#262632] bg-[#111116] p-6 space-y-3 text-sm text-[#a0a0b2]">
        <h2 className="text-lg font-bold text-[#f2d472]">1. Open-Source License</h2>
        <p>
          By downloading or using REVOLANG, you agree to the terms of either the{" "}
          <strong className="text-[#f3f3f7]">MIT License</strong> or the{" "}
          <strong className="text-[#f3f3f7]">Apache License 2.0</strong> at your option.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">2. Provided &ldquo;As Is&rdquo; (Beta Software)</h2>
        <p>
          REVOLANG <code className="text-[#f3f3f7]">v0.1.0</code> is provided as a public beta without warranty of any kind,
          express or implied. The authors (techabbayi, Sr Digital Telugu, and{" "}
          <a href="https://github.com/AI-LAB-SCHOOL-INDIA" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">
            AI Lab School India
          </a>) are not liable for
          damages arising from the use of this software.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">3. Running Untrusted Code</h2>
        <p>
          Always execute untrusted or AI-generated <code className="text-[#f3f3f7]">.revo</code> programs with default
          denied capabilities and OS isolation (<code className="text-[#f3f3f7]">revo run file.revo --os-sandbox</code>).
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">4. Trademarks &amp; Attribution</h2>
        <p>
          The name &ldquo;REVOLANG&rdquo; and its logo represent the official project maintained by{" "}
          <strong className="text-[#f3f3f7]">techabbayi</strong> under{" "}
          <strong className="text-[#f3f3f7]">Sr Digital Telugu</strong> (on behalf of{" "}
          <a href="https://github.com/AI-LAB-SCHOOL-INDIA" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">
            AI Lab School India
          </a>). Forks should clearly distinguish themselves from the official distribution.
        </p>
      </section>
    </div>
  );
}
