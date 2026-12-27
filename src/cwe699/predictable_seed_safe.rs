pub fn session_id() -> [u8; 8] {
    let mut b = [0u8; 8];
    getrandom::getrandom(&mut b).ok();
    b
}
