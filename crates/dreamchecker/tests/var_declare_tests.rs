use dreamchecker::test_helpers::*;

#[test]
fn var_redec() {
    let code = r##"
/mob
    var/foo

/mob/subtype
    var/foo
"##
    .trim();
    #[rustfmt::skip]
    check_errors_match(code, &[
        (5, 12, "/mob/subtype redeclares var \"foo\""),
    ]);
}

#[rustfmt::skip]
const VAR_FINAL_ERRORS: &[(u32, u16, &str)] = &[
    (5, 9, "/mob/subtype overrides final var \"foo\""),
];

#[test]
fn var_spaceman_final() {
    let code = r##"
/mob
    var/SpacemanDMM_final/foo = 0

/mob/subtype
    foo = 1
"##
    .trim();
    check_errors_match(code, VAR_FINAL_ERRORS);
}

#[test]
fn var_final() {
    let code = r##"
/mob
    var/final/foo = 0

/mob/subtype
    foo = 1
"##
    .trim();
    check_errors_match(code, VAR_FINAL_ERRORS);
}

#[test]
fn var_undecl() {
    let code = r##"
/mob
    var/foo = 0

/mob/proc/test()
    foo++
    bar++
"##
    .trim();
    #[rustfmt::skip]
    check_errors_match(code, &[
        (6, 5, "undefined var: \"bar\""),
    ]);
}

#[test]
fn var_redec_of_newly_declared_builtins() {
    // DreamMaker rejects these with "duplicate definition (conflicts with
    // built-in variable)".
    let code = r##"
/obj/foo/var/override = 1
/atom/movable/bar/var/pixel_step_size = 1
"##
    .trim();
    #[rustfmt::skip]
    check_errors_match(code, &[
        (1, 23, "/obj/foo redeclares var \"override\""),
        (2, 39, "/atom/movable/bar redeclares var \"pixel_step_size\""),
    ]);
}
