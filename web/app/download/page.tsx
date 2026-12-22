"use client";

import { useEffect, useState } from "react";

const RELEASE_BASE = "https://github.com/techabbayi/revolang/releases/download/v0.1.0";
const WIN_SHA256 = "E5E525A4D4F897E426AE238D71E6D4471E05AF2D7F6286DCE688C7FF9E784A81";

type PlatformId =
  | "win-x64"
  | "win-x86"
  | "linux-x64"
  | "linux-arm64"
  | "mac-arm64"
  | "mac-x64";

interface PlatformItem {
  id: PlatformId;
  os: string;
  arch: string;
  format: string;
  size: string;
  href: string;
  actionLabel: string;
  cmd: string;
  cmdLabel: string;
}

const PLATFORMS: PlatformItem[] = [
  {
    id: "win-x64",
    os: "Windows",
    arch: "x64 (64-bit)",
    format: "Setup Installer (.exe) · includes REVOLANG IDLE",
    size: "6.32 MB",
    href: `${RELEASE_BASE}/REVOLANG-Setup-0.1.0.exe`,
    actionLabel: "Download .exe",
    cmd: WIN_SHA256,
    cmdLabel: "SHA-256",
  },
  {
    id: "win-x86",
    os: "Windows",
    arch: "x86 (32-bit)",
    format: "Archive (.zip)",
    size: "CI Release",
    href: `${RELEASE_BASE}/revolang-i686-pc-windows-msvc.zip`,
    actionLabel: "Download .zip",
    cmd: "rustup target add i686-pc-windows-gnu && cargo build --release --target i686-pc-windows-gnu -p revo-cli -p revo-lsp",
    cmdLabel: "Build from source",
  },
  {
    id: "linux-x64",
    os: "Linux",
    arch: "x86_64 (64-bit)",
    format: "Archive (.tar.gz)",
    size: "CI Release",
    href: `${RELEASE_BASE}/revolang-x86_64-unknown-linux-gnu.tar.gz`,
    actionLabel: "Download .tar.gz",
    cmd: "chmod +x scripts/install.sh && ./scripts/install.sh",
    cmdLabel: "Install script",
  },
  {
    id: "linux-arm64",
    os: "Linux",
    arch: "ARM64 (aarch64)",
    format: "Archive (.tar.gz)",
    size: "CI Release",
    href: `${RELEASE_BASE}/revolang-aarch64-unknown-linux-gnu.tar.gz`,
    actionLabel: "Download .tar.gz",
    cmd: "cargo build --release -p revo-cli -p revo-lsp && ./scripts/install.sh",
    cmdLabel: "Build from source",
  },
  {
    id: "mac-arm64",
    os: "macOS",
    arch: "Apple Silicon (ARM64)",
    format: "Homebrew / .tar.gz",
    size: "CI Release",
    href: `${RELEASE_BASE}/revolang-aarch64-apple-darwin.tar.gz`,
    actionLabel: "Download .tar.gz",
    cmd: "brew install techabbayi/tap/revolang",
    cmdLabel: "Homebrew",
  },
  {
    id: "mac-x64",
    os: "macOS",
    arch: "Intel (x86_64)",
    format: "Homebrew / .tar.gz",
    size: "CI Release",
    href: `${RELEASE_BASE}/revolang-x86_64-apple-darwin.tar.gz`,
    actionLabel: "Download .tar.gz",
    cmd: "brew install techabbayi/tap/revolang",
    cmdLabel: "Homebrew",
  },
];

function detectPlatformId(): PlatformId {
  if (typeof navigator === "undefined") return "win-x64";
  const ua = navigator.userAgent.toLowerCase();
  const plat = (
    (navigator as Navigator & { userAgentData?: { platform?: string } }).userAgentData?.platform ||
    navigator.platform ||
    ""
  ).toLowerCase();
  const isArm = ua.includes("arm64") || ua.includes("aarch64") || plat.includes("arm");
  const is32Win =
    ua.includes("win32") &&
    !ua.includes("win64") &&
    !ua.includes("wow64") &&
    !ua.includes("x64") &&
    !ua.includes("amd64");

  if (plat.includes("mac") || ua.includes("mac os") || ua.includes("macintosh")) {
    return isArm ? "mac-arm64" : "mac-x64";
  }
  if (plat.includes("linux") || ua.includes("linux")) {
    return isArm ? "linux-arm64" : "linux-x64";
  }
  return is32Win ? "win-x86" : "win-x64";
}

export default function DownloadPage() {
  const [detectedId, setDetectedId] = useState<PlatformId>("win-x64");
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  useEffect(() => {
    setDetectedId(detectPlatformId());
  }, []);

  const recommended = PLATFORMS.find((p) => p.id === detectedId) ?? PLATFORMS[0];

  const handleCopy = (key: string, text: string) => {
    navigator.clipboard?.writeText(text);
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 1500);
  };

  return (
    <div className="mx-auto max-w-4xl px-6 py-16">
      <div>
        <span className="inline-block rounded-full border border-[#d4af37]/45 bg-[#d4af37]/10 px-3.5 py-1 text-xs font-semibold text-[#f2d472]">
          v0.1.0 Public Beta
        </span>
        <h1 className="mt-4 text-4xl font-extrabold tracking-tight">
          Download REVOLANG
        </h1>
        <p className="mt-2 text-[#a0a0b2]">
          Simple, offline-ready installers for every major operating system.
        </p>
      </div>

      {/* Clean Recommended Banner */}
      <section className="mt-8 rounded-2xl border border-[#d4af37]/50 bg-gradient-to-br from-[#1b170c] via-[#111116] to-[#0d0d12] p-6 sm:p-7">
        <div className="flex flex-col gap-5 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <span className="text-xs font-bold uppercase tracking-wider text-[#f2d472]">
              Recommended for Your System
            </span>
            <h2 className="mt-1.5 text-2xl font-extrabold text-[#f3f3f7]">
              {recommended.os} <span className="text-[#f2d472]">{recommended.arch}</span>
            </h2>
            <p className="mt-1 text-sm text-[#a0a0b2]">
              {recommended.format} · {recommended.size}
            </p>
          </div>
          <a
            href={recommended.href}
            target="_blank"
            rel="noopener noreferrer"
            className="shrink-0 rounded-xl bg-gradient-to-r from-[#f2d472] to-[#d4af37] px-6 py-3 text-center text-sm font-extrabold text-[#0b0b0d] hover:opacity-95 transition whitespace-nowrap"
          >
            {recommended.actionLabel}
          </a>
        </div>
      </section>

      {/* Clean Minimal List */}
      <section className="mt-10">
        <h2 className="text-lg font-bold text-[#f3f3f7]">All Platforms</h2>
        <div className="mt-3 divide-y divide-[#262632] overflow-hidden rounded-2xl border border-[#262632] bg-[#111116]">
          {PLATFORMS.map((p) => {
            const isRec = p.id === detectedId;
            const isOpen = expandedId === p.id;
            return (
              <div
                key={p.id}
                className={`px-5 py-4 transition hover:bg-[#17171f]/50 ${
                  isRec ? "bg-[#d4af37]/[0.04]" : ""
                }`}
              >
                <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="font-bold text-[#f3f3f7]">
                        {p.os} <span className="text-[#f2d472]">{p.arch}</span>
                      </span>
                      {isRec && (
                        <span className="rounded bg-[#d4af37]/15 px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wide text-[#f2d472]">
                          Your System
                        </span>
                      )}
                    </div>
                    <p className="mt-0.5 text-xs text-[#a0a0b2]">
                      {p.format} · {p.size}
                    </p>
                  </div>

                  <div className="flex shrink-0 items-center gap-3">
                    <button
                      onClick={() => setExpandedId(isOpen ? null : p.id)}
                      className="cursor-pointer text-xs font-medium text-[#a0a0b2] hover:text-[#f2d472] transition whitespace-nowrap"
                    >
                      {isOpen ? "Hide details" : `Verify / ${p.cmdLabel}`}
                    </button>
                    <a
                      href={p.href}
                      target="_blank"
                      rel="noopener noreferrer"
                      className={
                        isRec
                          ? "rounded-lg bg-gradient-to-r from-[#f2d472] to-[#d4af37] px-4 py-2 text-sm font-bold text-[#0b0b0d] hover:opacity-95 transition whitespace-nowrap"
                          : "rounded-lg border border-[#262632] bg-[#17171f] px-4 py-2 text-sm font-semibold text-[#f3f3f7] hover:border-[#d4af37] transition whitespace-nowrap"
                      }
                    >
                      {p.actionLabel}
                    </a>
                  </div>
                </div>

                {isOpen && (
                  <div className="mt-3 flex items-center gap-2 rounded-lg border border-[#262632] bg-[#0a0a0e] px-3 py-2">
                    <span className="shrink-0 text-[10px] font-bold uppercase tracking-wider text-[#f2d472]">
                      {p.cmdLabel}:
                    </span>
                    <code className="min-w-0 flex-1 overflow-x-auto text-[11px] text-[#d7e7c8] whitespace-nowrap">
                      {p.cmd}
                    </code>
                    <button
                      onClick={() => handleCopy(p.id, p.cmd)}
                      className="shrink-0 cursor-pointer rounded border border-[#262632] bg-[#17171f] px-2.5 py-1 text-[11px] font-semibold text-[#f2d472] hover:border-[#d4af37] transition"
                    >
                      {copiedKey === p.id ? "Copied!" : "Copy"}
                    </button>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </section>

      <p className="mt-6 text-xs text-[#a0a0b2]">
        Pre-v1.0 beta note: The Windows installer is unsigned. If SmartScreen appears, click{" "}
        <strong className="text-[#f2d472]">More info → Run anyway</strong>. Requires Windows 10/11, Linux (glibc), or macOS 12+ with ~25 MB free disk space.
      </p>
    </div>
  );
}
