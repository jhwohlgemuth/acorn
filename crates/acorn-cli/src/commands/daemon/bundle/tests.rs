use super::*;
use flate2::write::GzEncoder;
use flate2::Compression;
use minisign::KeyPair;
use serde_json::json;
use std::fs;
use std::io::{Cursor, Write};
use tar::{Builder, Header};

fn append(builder: &mut Builder<GzEncoder<Vec<u8>>>, name: &str, bytes: &[u8]) {
    let mut header = Header::new_gnu();
    header.as_mut_bytes().get_mut(..name.len()).unwrap().copy_from_slice(name.as_bytes());
    header.set_size(bytes.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    builder.append(&header, bytes).unwrap();
}
fn bundle(version: &str, target: &str, members: &[(&str, &[u8])]) -> Vec<u8> {
    let manifest = json!({
        "formatVersion": 1,
        "version": version,
        "target": target,
        "binaries": members.iter().map(|(name, bytes)| json!({
            "name": name,
            "sha256": HEXLOWER.encode(ring::digest::digest(&SHA256, bytes).as_ref()),
            "size": bytes.len(),
        })).collect::<Vec<_>>(),
    });
    let encoder = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = Builder::new(encoder);
    append(&mut builder, "manifest.json", &serde_json::to_vec(&manifest).unwrap());
    for (name, bytes) in members {
        append(&mut builder, name, bytes);
    }
    builder.into_inner().unwrap().finish().unwrap()
}
fn signed(bytes: &[u8]) -> (PublicKey, String) {
    let keys = KeyPair::generate_unencrypted_keypair().unwrap();
    let public = PublicKey::decode(&keys.pk.to_box().unwrap().into_string()).unwrap();
    let signature = minisign::sign(Some(&keys.pk), &keys.sk, Cursor::new(bytes), Some("ACORN test"), None)
        .unwrap()
        .into_string();
    (public, signature)
}
fn verify(bytes: &[u8], key: &PublicKey, signature: &str, version: &str) -> Result<BundleManifest> {
    verify_with_key(&mut Cursor::new(bytes), signature, version, "x86_64-unknown-linux-musl", key)
}

#[test]
fn test_accepts_signed_complete_bundle() {
    let bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("acorn", b"cli"), ("acornd", b"daemon")]);
    let (key, signature) = signed(&bytes);
    assert_eq!(verify(&bytes, &key, &signature, "0.6.3").unwrap().version, "0.6.3");
}
#[test]
fn test_extracts_from_the_verified_handle_after_path_replacement() {
    let bytes = bundle(
        "0.6.3",
        "x86_64-unknown-linux-musl",
        &[("acorn", b"original cli"), ("acornd", b"original daemon")],
    );
    let (key, signature) = signed(&bytes);
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("bundle.tar.gz");
    fs::write(&path, &bytes).unwrap();
    let mut handle = File::open(&path).unwrap();
    verify_with_key(&mut handle, &signature, "0.6.3", "x86_64-unknown-linux-musl", &key).unwrap();
    fs::rename(&path, temporary.path().join("verified.tar.gz")).unwrap();
    fs::write(&path, b"replacement").unwrap();
    extract_verified(&mut handle, temporary.path()).unwrap();
    assert_eq!(fs::read(temporary.path().join("acorn")).unwrap(), b"original cli");
    assert_eq!(fs::read(temporary.path().join("acornd")).unwrap(), b"original daemon");
}
#[test]
fn test_extracts_windows_binaries_and_rejects_other_target() {
    let bytes = bundle("0.9.0", "x86_64-pc-windows-msvc", &[("acorn.exe", b"cli"), ("acornd.exe", b"daemon")]);
    let (key, signature) = signed(&bytes);
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("bundle.tar.gz");
    fs::write(&path, &bytes).unwrap();
    let mut handle = File::open(&path).unwrap();
    assert!(verify_with_key(&mut handle, &signature, "0.9.0", "x86_64-unknown-linux-musl", &key).is_err());
    verify_with_key(&mut handle, &signature, "0.9.0", "x86_64-pc-windows-msvc", &key).unwrap();
    extract_verified(&mut handle, temporary.path()).unwrap();
    assert_eq!(fs::read(temporary.path().join("acorn.exe")).unwrap(), b"cli");
    assert_eq!(fs::read(temporary.path().join("acornd.exe")).unwrap(), b"daemon");
}
#[test]
fn test_pinned_public_key_parses() {
    assert!(PublicKey::decode(PUBLIC_KEY).is_ok());
}
#[test]
fn test_rejects_missing_member_version_and_target() {
    let bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("acorn", b"cli")]);
    let (key, signature) = signed(&bytes);
    assert!(verify(&bytes, &key, &signature, "0.6.3").is_err());
    let bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("acorn", b"cli"), ("acornd", b"daemon")]);
    let (key, signature) = signed(&bytes);
    assert!(verify(&bytes, &key, &signature, "0.6.4").is_err());
    assert!(verify_with_key(&mut Cursor::new(&bytes), &signature, "0.6.3", "aarch64-unknown-linux-musl", &key).is_err());
}
#[test]
fn test_rejects_signed_path_traversal_and_checksum_mismatch() {
    let bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("../acorn", b"cli"), ("acornd", b"daemon")]);
    let (key, signature) = signed(&bytes);
    assert!(verify(&bytes, &key, &signature, "0.6.3").is_err());
    let mut bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("acorn", b"cli"), ("acornd", b"daemon")]);
    let mut expanded = Vec::new();
    GzDecoder::new(Cursor::new(&bytes)).read_to_end(&mut expanded).unwrap();
    let location = expanded.windows(3).position(|window| window == b"cli").unwrap();
    *expanded.get_mut(location).unwrap() ^= 1;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&expanded).unwrap();
    bytes = encoder.finish().unwrap();
    let (key, signature) = signed(&bytes);
    assert!(verify(&bytes, &key, &signature, "0.6.3").unwrap_err().to_string().contains("checksum"));
}
#[test]
fn test_rejects_wrong_key_and_changed_archive() {
    let bytes = bundle("0.6.3", "x86_64-unknown-linux-musl", &[("acorn", b"cli"), ("acornd", b"daemon")]);
    let (_, signature) = signed(&bytes);
    let (wrong_key, _) = signed(&bytes);
    assert!(verify(&bytes, &wrong_key, &signature, "0.6.3").is_err());
    let (key, signature) = signed(&bytes);
    let mut changed = bytes;
    *changed.get_mut(12).unwrap() ^= 1;
    assert!(verify(&changed, &key, &signature, "0.6.3").is_err());
}
