import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Security Policy",
  description: "REVOLANG security architecture, sandboxing, and responsible vulnerability disclosure SLA.",
  alternates: {
    canonical: "/security",
  },
};

export default function SecurityPage() {
  return (
    <div className="mx-auto max-w-3xl px-6 py-16 space-y-6">
      <div>
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
          Security &amp; Disclosure
        </span>
        <h1 className="mt-4 text-4xl font-extrabold tracking-tight">Security Policy</h1>
        <p className="mt-3 text-[#a0a0b2]">
          Security is a core design goal of REVOLANG. Do <strong>not</strong> open public GitHub issues for vulnerabilities.
        </p>
      </div>

      <section className="rounded-2xl border border-[#262632] bg-[#111116] p-6 space-y-3 text-sm text-[#a0a0b2]">
        <h2 className="text-lg font-bold text-[#f2d472]">Reporting a Vulnerability</h2>
        <p>
          Report vulnerabilities privately using{" "}
          <a
            href="https://github.com/techabbayi/revolang/security/advisories/new"
            target="_blank"
            rel="noopener noreferrer"
            className="text-[#f2d472] hover:underline"
          >
            GitHub Security Advisories
          </a>
          . Include a minimal <code className="text-[#f3f3f7]">.revo</code> reproduction, version (<code className="text-[#f3f3f7]">revo version</code>), and OS/arch.
        </p>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">Response SLA</h2>
        <ul className="list-disc pl-5 space-y-1">
          <li><strong className="text-[#f3f3f7]">Acknowledgement:</strong> within 48 hours</li>
          <li><strong className="text-[#f3f3f7]">Initial triage:</strong> within 7 days</li>
          <li><strong className="text-[#f3f3f7]">Patch target:</strong> within 30 days for High/Critical issues</li>
        </ul>

        <h2 className="pt-3 text-lg font-bold text-[#f2d472]">Built-In Security Protections</h2>
        <ul className="list-disc pl-5 space-y-1">
          <li>Deny-by-default capabilities (<code className="text-[#f3f3f7]">fs.read</code>, <code className="text-[#f3f3f7]">fs.write</code>, <code className="text-[#f3f3f7]">env.read</code>, <code className="text-[#f3f3f7]">net.connect</code>)</li>
          <li>SSRF guard blocking non-HTTP(S) schemes, loopback, metadata (<code className="text-[#f3f3f7]">169.254.*</code>), and private IPs</li>
          <li>Windows Job Object OS sandbox (<code className="text-[#f3f3f7]">--os-sandbox</code>)</li>
          <li>Pure-Rust FIPS 180-4 SHA-256 verification (<code className="text-[#f3f3f7]">revo verify-lock</code>)</li>
          <li>Step, recursion-depth, timeout, and heap limits propagated into worker threads</li>
        </ul>
      </section>
    </div>
  );
}
