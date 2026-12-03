//! Downloads. Every address is a constant in the source; nothing read from a page or a file is ever followed.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::i18n::tf;

fn agent() -> ureq::Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(5)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_global(Some(Duration::from_secs(1800)))
        .user_agent("port-gellhorn")
        .tls_config(tls)
        .build()
        .into()
}

/// A small file, whole.
pub fn read(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let failed = |e: ureq::Error| tf("Cannot download {}: {}", &[url, &e.to_string()]);
    let mut answer = agent().get(url).call().map_err(failed)?;
    answer.body_mut().with_config().limit(limit).read_to_vec().map_err(failed)
}

/// A bigger one, into `to`. `progress` gets the bytes so far and the bytes in all (0 when the server does not say).
pub fn save(
    url: &str,
    to: &Path,
    limit: u64,
    mut progress: impl FnMut(u64, u64) -> Result<(), String>,
) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| tf("Cannot download {}: {}", &[url, &e.to_string()]);
    let mut answer = agent().get(url).call().map_err(|e| failed(&e))?;
    let total = answer.body().content_length().unwrap_or(0);
    let mut body = answer.body_mut().with_config().limit(limit).reader();
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| failed(&e))?;
    }
    let mut file = File::create(to).map_err(|e| failed(&e))?;
    let (mut buffer, mut done) = (vec![0; 1 << 16], 0);
    loop {
        let n = body.read(&mut buffer).map_err(|e| failed(&e))?;
        if n == 0 {
            return file.sync_all().map_err(|e| failed(&e));
        }
        file.write_all(&buffer[..n]).map_err(|e| failed(&e))?;
        done += n as u64;
        progress(done, total)?;
    }
}

/// Whether a file is the one it should be.
pub fn is(path: &Path, size: u64, hash: &str) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() == size) && sha256(path).is_ok_and(|h| h == hash)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of a file.
pub fn sha256(path: &Path) -> std::io::Result<String> {
    use sha2::Digest;
    let mut file = File::open(path)?;
    let mut hash = sha2::Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(hex(&hash.finalize())),
            n => hash.update(&buffer[..n]),
        }
    }
}
