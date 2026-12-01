use acorn_core::Untrusted;

fn length(text: &str) -> usize {
    text.len()
}
fn main() {
    let value: Untrusted = Untrusted::new("text");
    let _ = length(&value);
    let _ = value.len();
    let _: &str = value.as_ref();
}
