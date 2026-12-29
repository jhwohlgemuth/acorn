struct Widget { size: u8 }
enum Mode { A, B }
fn q(x: Result<u8, E>) -> Result<u8, E> { let v = x?; Ok(v) }
fn early(x: u8) -> u8 { if x > 1 { return 0; } x }
fn tail(x: u8) -> u8 { return x; }
fn tail2(x: u8) -> u8 { let y = x; return y }
fn closure() { let f = |x: u8| { if x > 0 { return 1; } 2 }; }
fn letelse(x: Option<u8>) -> u8 { let Some(v) = x else { return 0 }; v }
fn cond(a: bool, b: bool) -> u8 {
    if a
        && b
    {
        1
    } else if let Some(x) = Some(1)
        && b
    {
        x
    } else { 0 }
}
fn scrut(a: Option<u8>) -> u8 {
    match a
        .map(|v| v + 1)
    {
        | Some(1) => 1,
        | Some(x)
            if x > 3
                && x < 9 => x,
        | Some(2) => {
            2
        }
        | Some(3) =>
            3,
        | _ => 0,
    }
}
fn errs(r: Result<u8, u8>) -> u8 {
    match r {
        | Err(e) if e > 1 => e,
        | Err(e) => e,
        | Ok(v) => v,
    }
}
fn errs_ok(r: Result<u8, u8>) -> u8 {
    match r {
        | Ok(v) => v,
        | Err(1) => 1,
        | Err(e) => e,
    }
}
fn errs_wild(r: Result<u8, u8>) -> u8 {
    match r {
        | Err(1) => 1,
        | _ => 0,
    }
}
fn grow(widget: &Widget) -> u8 { widget.size }
fn grow_mut(widget: &mut Widget) { widget.size += 1; }
fn by_mode(mode: Mode) -> u8 { 0 }
fn foreign(text: &String) -> usize { text.len() }
#[component]
fn Card(widget: Widget) -> Element { todo!() }
fn main() {}
impl Widget { fn size(&self) -> u8 { self.size } fn helper(widget: &Widget) -> u8 { widget.size } }
fn wrap(x: u8) -> u8 { inner(x) }
fn wrap_into(x: u8) -> u64 { inner(x).into() }
fn wrap_path(x: &u8) -> u8 { crate::util::inner(x) }
fn wrap_method(w: &Widget) -> u8 { w.compute() }
fn not_wrap(x: u8) -> u8 { inner(x + 1) }
fn chain(xs: &[u8]) -> Vec<u8> { xs.iter().map(|x| x + 1).collect() }
const fn new_wrap(x: u8) -> Widget { make(x) }
impl From<u8> for Widget { fn from(x: u8) -> Self { make(x) } }
#[wasm_bindgen]
pub fn exported(x: u8) -> u8 { inner(x) }
fn alternatives(mode: Mode) -> u8 {
    match mode {
        | Mode::A
        | Mode::B => 1,
    }
}
fn tuple_pattern(pair: (Mode, u8)) -> u8 {
    match pair {
        | (
            Mode::A,
            1,
        ) => 1,
        | _ => 0,
    }
}
fn nested(xs: &[u8]) -> u8 { xs.iter().map(|x| { let f = || { if *x > 1 { return 0; } 1 }; f() }).sum() }
fn unwraps(x: Option<u8>) -> u8 { x.unwrap() + x.unwrap_or(0) }
fn danger() { unsafe { work() } }
unsafe fn raw() {}
fn quit() { std::process::exit(1) }
fn named_quit() { std::process::exit(exitcode::OK) }
fn shout() { println!("status"); }
#[cfg(test)]
mod tests;
fn after_tests() {}
#[cfg(test)]
mod inline_tests {
    #[test]
    fn test_ok() { let v = Some(1).unwrap(); let r: Result<u8, u8> = Ok(1); r?; println!("{v}"); }
}
#[derive(Default)]
enum DefaultLast {
    A,
    #[default]
    B,
}
#[derive(Default)]
enum DefaultFirst { #[default] B, A }
fn shadow_items(items: Vec<u8>) -> Vec<u8> { let items = items.into_iter().map(|item| item + 1).collect(); items }
fn shadow_value(value: Option<u8>) -> u8 { let value = value.map(|value| { value + 1 }).unwrap_or(0); value }
fn not_shadow(data: Vec<u8>) -> usize { let data = data; let count = data.len(); count }
fn shadow_parameter(text: &str) -> Option<&str> { let name = Some(text.trim()).filter(|name| !name.is_empty()); name }
