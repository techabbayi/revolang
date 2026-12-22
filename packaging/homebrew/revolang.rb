class Revolang < Formula
  desc "English-first, AI-native general-purpose programming language"
  homepage "https://github.com/techabbayi/revolang"
  version "0.1.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/techabbayi/revolang/releases/download/v#{version}/revolang-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_RELEASE_SHA256_ARM64"
    else
      url "https://github.com/techabbayi/revolang/releases/download/v#{version}/revolang-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_RELEASE_SHA256_X64"
    end
  end

  on_linux do
    url "https://github.com/techabbayi/revolang/releases/download/v#{version}/revolang-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "REPLACE_WITH_RELEASE_SHA256_LINUX"
  end

  def install
    bin.install "revo"
    bin.install "revo-lsp"
  end

  test do
    assert_match "REVOLANG", shell_output("#{bin}/revo version")
  end
end
