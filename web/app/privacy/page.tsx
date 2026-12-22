import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Privacy Policy",
  description: "REVOLANG privacy policy — offline-first, zero telemetry, zero tracking cookies.",
  alternates: {
    canonical: "/privacy",
  },
};

export default function PrivacyPage() {
  return (
    <div className="mx-auto max-w-3xl px-6 py-16 space-y-6">
      <div>
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
          Legal · Privacy
        </span>
        <h1 className="mt-4 text-4xl font-extrabold tracking-tight">Privacy Policy</h1>
        <p className="mt-2 text-sm text-[#a0a0b2]">Last updated: December 22, 2026</p>
      </div>

      <section className="rounded-2xl border border-[#262632] bg-[#111116] p-6 space-y-3 text-sm text-[#a0a0b2]">
        <h2 className="text-lg font-bold text-[#f2d472]">1. Zero Telemetry in REVOLANG</h2>
        <p>
          The <code className="text-[#f3f3f7]">revo</code> CLI, interpreter, bytecode VM, native compiler backends,
          <code className="text-[#f3f3f7]">revo-lsp</code>, and <strong className="text-[#f3f3f7]">REVOLANG IDLE</strong>{" "}
          run completely offline and collect <strong>no telemetry, analytics, or personal data</strong>.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">2. Website &amp; Downloads</h2>
        <p>
          This website does not set advertising cookies or sell visitor data. OS/architecture detection on the{" "}
          <code className="text-[#f3f3f7]">/download</code> page runs strictly inside your browser and never leaves your device.
          Downloads hosted on GitHub Releases are governed by GitHub&apos;s privacy policy.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">3. Optional AI Integrations</h2>
        <p>
          REVOLANG does not require any AI service at runtime. If you voluntarily configure an external provider via{" "}
          <code className="text-[#f3f3f7]">revo-ai</code> using your own API key environment variable, requests go directly
          from your machine to that provider under their privacy terms.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">4. Contact</h2>
        <p>
          Questions may be directed to <strong className="text-[#f3f3f7]">techabbayi</strong> at{" "}
          <a href="https://github.com/techabbayi/revolang/discussions" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">
            GitHub Discussions
          </a>{" "}
          (Sr Digital Telugu — Telugu Developer Community, on behalf of{" "}
          <a href="https://github.com/AI-LAB-SCHOOL-INDIA" target="_blank" rel="noopener noreferrer" className="text-[#f2d472] hover:underline">
            AI Lab School India
          </a>).
        </p>
      </section>
    </div>
  );
}
