import type { Metadata } from "next";
import Link from "next/link";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: {
    default: "REVOLANG — Code in English. Think in Logic.",
    template: "%s | REVOLANG",
  },
  description:
    "REVOLANG (.revo) is an independent, open-source, English-first programming language built in Rust with an AST interpreter, Bytecode VM, Cranelift & LLVM -O3 native compilers, OS sandboxing, and REVOLANG IDLE.",
  keywords: [
    "REVOLANG",
    "revo",
    "programming language",
    "English programming language",
    "Rust compiler",
    "Cranelift",
    "LLVM",
    "bytecode VM",
    "REVOLANG IDLE",
    "techabbayi",
  ],
  authors: [{ name: "techabbayi", url: "https://github.com/techabbayi" }],
  openGraph: {
    title: "REVOLANG — Code in English. Think in Logic.",
    description:
      "Independent open-source programming language in Rust with Cranelift & LLVM native compilers, deny-by-default sandboxing, and REVOLANG IDLE.",
    url: "https://github.com/techabbayi/revolang",
    siteName: "REVOLANG",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title: "REVOLANG — Code in English. Think in Logic.",
    description:
      "Independent Rust-powered English-first language with Cranelift & LLVM native compilers, OS sandboxing, and REVOLANG IDLE.",
  },
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html
      lang="en"
      className={`${geistSans.variable} ${geistMono.variable} h-full antialiased`}
    >
      <body className="min-h-full flex flex-col bg-[#08080b] text-[#f3f3f7]">
        <header className="sticky top-0 z-30 border-b border-[#262632] bg-[#08080b]/85 backdrop-blur-md">
          <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-6">
            <Link href="/" className="flex items-center gap-2.5 font-extrabold tracking-widest text-[#d4af37]">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img
                src="/revo-logo.png"
                alt="REVOLANG Logo"
                width={32}
                height={32}
                className="h-8 w-8 object-contain"
              />
              <span className="text-lg">REVOLANG</span>
            </Link>
            <nav className="flex items-center gap-5 text-sm text-[#a0a0b2]">
              <Link href="/guide" className="hover:text-[#f2d472] transition">
                Learn
              </Link>
              <Link href="/download" className="hover:text-[#f2d472] transition">
                Download
              </Link>
              <Link href="/#benchmarks" className="hidden sm:inline hover:text-[#f2d472] transition">
                Benchmarks
              </Link>
              <a
                href="https://github.com/techabbayi/revolang"
                target="_blank"
                rel="noopener noreferrer"
                className="hover:text-[#f2d472] transition"
              >
                GitHub
              </a>
              <Link
                href="/download"
                className="rounded-lg bg-gradient-to-r from-[#f2d472] to-[#d4af37] px-3.5 py-1.5 font-bold text-[#0b0b0d] hover:opacity-95 transition"
              >
                Get v0.1.0
              </Link>
            </nav>
          </div>
        </header>

        <main className="flex-1">{children}</main>

        <footer className="mt-16 border-t border-[#262632] py-8 text-sm text-[#a0a0b2]">
          <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-6">
            <span>
              © 2026 <strong className="text-[#f3f3f7]">REVOLANG</strong> by{" "}
              <a
                href="https://github.com/techabbayi"
                target="_blank"
                rel="noopener noreferrer"
                className="text-[#f2d472] hover:underline"
              >
                techabbayi
              </a>{" "}
              · <strong className="text-[#f3f3f7]">Sr Digital Telugu</strong> (Telugu Developer Community, on behalf of{" "}
              <a
                href="https://github.com/AI-LAB-SCHOOL-INDIA"
                target="_blank"
                rel="noopener noreferrer"
                className="text-[#f2d472] hover:underline"
              >
                AI Lab School India
              </a>
              ) · MIT OR Apache-2.0
            </span>
            <div className="flex flex-wrap gap-5">
              <Link href="/guide" className="hover:text-[#f2d472]">
                Guide
              </Link>
              <Link href="/download" className="hover:text-[#f2d472]">
                Downloads
              </Link>
              <Link href="/license" className="hover:text-[#f2d472]">
                License
              </Link>
              <Link href="/privacy" className="hover:text-[#f2d472]">
                Privacy
              </Link>
              <Link href="/terms" className="hover:text-[#f2d472]">
                Terms
              </Link>
              <Link href="/security" className="hover:text-[#f2d472]">
                Security
              </Link>
              <a
                href="https://github.com/techabbayi/revolang/blob/main/ROADMAP.md"
                target="_blank"
                rel="noopener noreferrer"
                className="hover:text-[#f2d472]"
              >
                Roadmap
              </a>
            </div>
          </div>
        </footer>
      </body>
    </html>
  );
}
