use acorn_macros::Validate;

#[derive(Validate)]
struct InvalidField {
    #[validate(unique)]
    value: String,
}

#[derive(Validate)]
struct InvalidSome {
    #[validate(unique(some))]
    values: Vec<String>,
}

fn main() {}
