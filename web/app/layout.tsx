import type { Metadata } from "next";
import Link from "next/link";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";

const SITE_URL = "https://revolang.srdigitaltelugu.in";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: "REVOLANG — Code in English. Think in Logic.",
    template: "%s | REVOLANG",
  },
  description:
    "REVOLANG (.revo) is an independent, open-source, English-first programming language built in Rust with an AST interpreter, Bytecode VM, Cranelift & LLVM -O3 native compilers, OS sandboxing, and REVOLANG IDLE.",
  keywords: [
    "REVOLANG",
    "revo",
    "REVOLANG programming language",
    "English programming language",
    "English-first programming language",
    "Rust compiler",
    "Cranelift",
    "LLVM",
    "bytecode VM",
    "REVOLANG IDLE",
    "AI-native programming language",
    "techabbayi",
    "Sr Digital Telugu",
    "AI Lab School India",
  ],
  authors: [{ name: "techabbayi", url: "https://github.com/techabbayi" }],
  creator: "techabbayi",
  publisher: "Sr Digital Telugu (on behalf of AI Lab School India)",
  category: "technology",
  alternates: {
    canonical: "/",
  },
  robots: {
    index: true,
    follow: true,
    googleBot: {
      index: true,
      follow: true,
      "max-video-preview": -1,
      "max-image-preview": "large",
      "max-snippet": -1,
    },
  },
  openGraph: {
    title: "REVOLANG — Code in English. Think in Logic.",
    description:
      "Independent open-source programming language built in Rust with Cranelift & LLVM native compilers, deny-by-default sandboxing, and REVOLANG IDLE.",
    url: SITE_URL,
    siteName: "REVOLANG",
    locale: "en_US",
    type: "website",
    images: [
      {
        url: "/revo-idle-editor.png",
        width: 1658,
        height: 1069,
        alt: "REVOLANG IDLE — Obsidian & Gold Desktop IDE",
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    title: "REVOLANG — Code in English. Think in Logic.",
    description:
      "Independent Rust-powered English-first programming language with Cranelift & LLVM native compilers, OS sandboxing, and REVOLANG IDLE.",
    images: ["/revo-idle-editor.png"],
  },
};

const jsonLd = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "WebSite",
      "@id": `${SITE_URL}/#website`,
      url: SITE_URL,
      name: "REVOLANG",
      description:
        "Official website, learning guide, and multi-platform downloads for REVOLANG (.revo).",
      inLanguage: "en",
    },
    {
      "@type": "Organization",
      "@id": `${SITE_URL}/#organization`,
      name: "Sr Digital Telugu",
      url: SITE_URL,
      logo: `${SITE_URL}/revo-logo.png`,
      description:
        "Telugu Developer Community building open-source tools and education on behalf of AI Lab School India.",
      sameAs: [
        "https://github.com/techabbayi/revolang",
        "https://github.com/techabbayi",
        "https://github.com/AI-LAB-SCHOOL-INDIA",
      ],
    },
    {
      "@type": "SoftwareApplication",
      "@id": `${SITE_URL}/#software`,
      name: "REVOLANG",
      applicationCategory: "DeveloperApplication",
      operatingSystem: "Windows, Linux, macOS",
      softwareVersion: "0.1.0",
      isAccessibleForFree: true,
      license: "https://opensource.org/licenses/MIT",
      url: SITE_URL,
      downloadUrl: `${SITE_URL}/download`,
      screenshot: `${SITE_URL}/revo-idle-editor.png`,
      image: `${SITE_URL}/revo-logo.png`,
      offers: {
        "@type": "Offer",
        price: "0",
        priceCurrency: "USD",
      },
      author: {
        "@type": "Person",
        name: "techabbayi",
        url: "https://github.com/techabbayi",
      },
      publisher: {
        "@id": `${SITE_URL}/#organization`,
      },
      description:
        "An independent, open-source, English-first programming language built in Rust with an AST interpreter, Bytecode VM, Cranelift & LLVM -O3 native compilers, deny-by-default sandboxing, and REVOLANG IDLE.",
    },
  ],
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
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
        />

        <header className="sticky top-0 z-30 border-b border-[#262632] bg-[#08080b]/85 backdrop-blur-md">
          <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-6">
            <Link
              href="/"
              className="flex items-center gap-2.5 font-extrabold tracking-widest text-[#d4af37]"
            >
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
              <Link
                href="/#benchmarks"
                className="hidden sm:inline hover:text-[#f2d472] transition"
              >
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
