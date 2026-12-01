//! Compile-time checks that untrusted values have no implicit release paths.
#[test]
fn test_untrusted_rejects_implicit_release() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/untrusted_no_deref.rs");
    cases.compile_fail("tests/ui/untrusted_no_display.rs");
    cases.compile_fail("tests/ui/untrusted_no_into.rs");
}
