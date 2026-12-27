pub fn make(name: &str) -> &'static str {
    match name { "ping" => "ok", _ => "no" }
}
