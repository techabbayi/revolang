import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Download REVOLANG",
  description:
    "Download REVOLANG v0.1.0 for Windows x64/x86, Linux x86_64/ARM64, and macOS Apple Silicon/Intel. Includes CLI, LSP, VS Code extension, and REVOLANG IDLE.",
  alternates: {
    canonical: "/download",
  },
};

export default function DownloadLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return children;
}
