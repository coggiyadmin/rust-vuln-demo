pub fn make(type_name: &str) -> String {
    // CWE-470 — user-selected type name
    format!("load {}", type_name)
}
