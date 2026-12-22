//! Supply-chain-safe package manifest, lockfile, and SHA-256 integrity verification for REVOLANG.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

/// Errors emitted by the package manager.
#[derive(Debug, Error)]
pub enum PackageError {
    /// I/O error reading or writing manifest/lockfile/package bytes.
    #[error("package I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization or parsing failure.
    #[error("lockfile format error: {0}")]
    Format(#[from] serde_json::Error),
    /// SHA-256 integrity mismatch (possible tampering or corruption).
    #[error("integrity check failed for `{name}`: expected {expected}, got {actual}")]
    IntegrityMismatch {
        /// Package name.
        name: String,
        /// Expected SHA-256 hex digest.
        expected: String,
        /// Computed SHA-256 hex digest.
        actual: String,
    },
}

/// Package manifest (`revo.toml` model).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageManifest {
    /// Package name.
    pub name: String,
    /// Semantic version string.
    pub version: String,
    /// Entry source file (e.g. `main.revo`).
    pub entry: String,
    /// Direct dependencies (`name -> version requirement`).
    pub dependencies: BTreeMap<String, String>,
}

/// A single pinned dependency inside `revo.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedPackage {
    /// Package name.
    pub name: String,
    /// Pinned exact version.
    pub version: String,
    /// Package source location or registry URL.
    pub source: String,
    /// Lowercase hex SHA-256 digest of the package artifact.
    pub sha256: String,
}

/// Reproducible lockfile (`revo.lock`) pinning exact dependency hashes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lockfile {
    /// Lockfile format version.
    pub lock_version: u32,
    /// Deterministically sorted pinned packages.
    pub packages: BTreeMap<String, LockedPackage>,
}

impl Default for Lockfile {
    fn default() -> Self {
        Self {
            lock_version: 1,
            packages: BTreeMap::new(),
        }
    }
}

/// Compute lowercase hexadecimal SHA-256 digest in pure safe Rust (FIPS 180-4)
/// with zero subprocess shell-outs and zero `unsafe` code.
pub fn compute_sha256(bytes: &[u8]) -> Result<String, PackageError> {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(bytes.len() + 72);
    msg.extend_from_slice(bytes);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.as_chunks::<64>().0 {
        for (i, slot) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *slot = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    Ok(hex)
}

/// Verify package bytes against an expected SHA-256 hex digest.
pub fn verify_package_integrity(
    name: &str,
    bytes: &[u8],
    expected_sha256: &str,
) -> Result<(), PackageError> {
    let actual = compute_sha256(bytes)?;
    if actual.eq_ignore_ascii_case(expected_sha256) {
        Ok(())
    } else {
        Err(PackageError::IntegrityMismatch {
            name: name.to_string(),
            expected: expected_sha256.to_string(),
            actual,
        })
    }
}

impl Lockfile {
    /// Add or update a pinned package entry by hashing its raw bytes via OS SHA-256.
    pub fn pin_package(
        &mut self,
        name: &str,
        version: &str,
        source: &str,
        bytes: &[u8],
    ) -> Result<(), PackageError> {
        let sha256 = compute_sha256(bytes)?;
        self.packages.insert(
            name.to_string(),
            LockedPackage {
                name: name.to_string(),
                version: version.to_string(),
                source: source.to_string(),
                sha256,
            },
        );
        Ok(())
    }

    /// Write the lockfile deterministically as pretty JSON.
    pub fn write_to(&self, path: &Path) -> Result<(), PackageError> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Read a lockfile from disk.
    pub fn read_from(path: &Path) -> Result<Self, PackageError> {
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockfile_roundtrip_and_tamper_detection() {
        let bytes = b"export create a function called hi { show \"hi\" }\n";
        let mut lock = Lockfile::default();
        lock.pin_package("hello-pkg", "0.1.0", "local:hello-pkg", bytes)
            .unwrap();

        let path = std::env::temp_dir().join("revo_lock_test.lock");
        lock.write_to(&path).unwrap();
        let loaded = Lockfile::read_from(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        let expected = &loaded.packages["hello-pkg"].sha256;
        assert!(verify_package_integrity("hello-pkg", bytes, expected).is_ok());

        let tampered = b"export create a function called hi { show \"evil\" }\n";
        let err = verify_package_integrity("hello-pkg", tampered, expected).unwrap_err();
        assert!(matches!(err, PackageError::IntegrityMismatch { .. }));
    }

    #[test]
    fn sha256_matches_nist_fips_180_4_vectors() {
        assert_eq!(
            compute_sha256(b"").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            compute_sha256(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
