use acorn_macros::Validate;

#[derive(Validate)]
struct Invalid {
    #[validate(length(max = 8, unit = "words"))]
    value: String,
}

fn main() {}
