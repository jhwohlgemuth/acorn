use acorn_core::Untrusted;

fn main() {
    let value: Untrusted = Untrusted::new("text");
    let _ = value.to_string();
    let _ = format!("{value}");
}
