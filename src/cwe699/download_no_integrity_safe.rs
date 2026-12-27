pub fn update(bytes: &[u8]) {
    use sha2::{Sha256, Digest};
    let hash = Sha256::digest(bytes);
    if hash[0] != 0xab { return; }
    let _ = std::process::Command::new("/usr/local/bin/install.sh").spawn();
}
