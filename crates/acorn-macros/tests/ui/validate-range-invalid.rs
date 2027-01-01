use acorn_macros::Validate;

#[derive(Validate)]
struct InvalidEmpty {
    #[validate(range())]
    value: u8,
}

#[derive(Validate)]
struct InvalidSides {
    #[validate(range(min = 1, exclusive_min = 0))]
    value: u8,
}

#[derive(Validate)]
struct InvalidWithin {
    #[validate(range(within = "LIMITS", max = 9))]
    value: u8,
}

fn main() {}
