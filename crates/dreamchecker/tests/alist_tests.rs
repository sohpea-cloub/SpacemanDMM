extern crate dreamchecker as dc;

use dc::test_helpers::check_errors_match;

#[test]
fn alist_has_the_alist_type() {
    let code = r##"
/proc/test()
    alist("a" = 1).NoSuchProc()
"##
    .trim();
    check_errors_match(code, &[(2, 19, "undefined proc: \"NoSuchProc\" on /alist")]);
}
