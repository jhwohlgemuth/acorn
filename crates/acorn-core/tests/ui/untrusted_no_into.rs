use acorn_core::Untrusted;

fn main() {
    let value: Untrusted = Untrusted::new("text");
    let _: String = value.into();
    let _ = String::from(Untrusted::<String>::new("text"));
}
