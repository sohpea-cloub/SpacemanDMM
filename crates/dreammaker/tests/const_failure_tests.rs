extern crate dreammaker as dm;

use dm::Preprocessor;
use dm::objtree::ObjectTree;
use dm::*;

fn with_code<F: FnOnce(Context, ObjectTree)>(code: &'static str, f: F) {
    let context = Context::default();
    let path = std::path::PathBuf::from(r"test.dm");
    let pp = Preprocessor::from_buffer(&context, path, code.trim());
    let mut parser = Parser::new(&context, pp);
    parser.enable_procs();
    let tree = parser.parse_object_tree();
    f(context, tree)
}

fn errors(context: &Context) -> Vec<(u32, String)> {
    context
        .errors()
        .iter()
        .filter(|e| e.severity() == Severity::Error)
        .map(|e| (e.location().line, e.description().to_owned()))
        .collect()
}

fn is_folded(tree: &ObjectTree, ty: &str, var: &str) -> bool {
    let ty = tree.find(ty).unwrap();
    ty.get_value(var).unwrap().constant.is_some()
}

#[test]
fn readers_of_a_failed_constant_report_nothing() {
    with_code(
        "
/datum/a
    var/const/A = sqrt(4)
    var/const/B = A + 1
    var/const/C = A + 2
    var/D = B * 2
/datum/b
    var/const/E = /datum/a::A
",
        |context, tree| {
            assert_eq!(
                errors(&context),
                [(2, "non-constant function call: sqrt".to_owned())]
            );
            for var in ["A", "B", "C", "D"] {
                assert!(!is_folded(&tree, "/datum/a", var), "{var} was folded");
            }
            assert!(!is_folded(&tree, "/datum/b", "E"));
        },
    );
}

#[test]
fn failure_is_reported_where_it_happens() {
    // The reader is evaluated first, so the failing constant is evaluated
    // while the reader is still being evaluated.
    with_code(
        "
/datum/a
    var/const/B = A + 1
    var/const/A = sqrt(4)
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [(3, "non-constant function call: sqrt".to_owned())]
            );
        },
    );
}

#[test]
fn a_reference_cycle_is_reported_once() {
    with_code(
        "
/datum/c
    var/const/X = Y
    var/const/Y = X
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [(3, "recursive constant reference: X".to_owned())]
            );
        },
    );
}

#[test]
fn constants_that_do_not_read_a_failed_one_still_fold() {
    with_code(
        "
/datum/a
    var/const/A = sqrt(4)
    var/const/B = 2
    var/const/C = B + 1
",
        |context, tree| {
            assert_eq!(
                errors(&context),
                [(2, "non-constant function call: sqrt".to_owned())]
            );
            assert!(is_folded(&tree, "/datum/a", "C"));
        },
    );
}

#[test]
fn a_global_with_a_run_time_initializer_is_reported_where_it_is_read() {
    // Globals may be initialized at runtime, so the global itself is valid.
    with_code(
        "
var/G = rand(1, 5)
/datum/a
    var/x = G
    var/y = G
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [
                    (3, "non-constant function call: rand".to_owned()),
                    (4, "non-constant function call: rand".to_owned()),
                ]
            );
        },
    );
}

#[test]
fn a_failure_two_readers_deep_is_reported_once() {
    with_code(
        "
/datum/a
    var/const/C = B
    var/const/B = A
    var/const/A = sqrt(4)
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [(4, "non-constant function call: sqrt".to_owned())]
            );
        },
    );
}

#[test]
fn a_constant_reading_itself_is_reported_once() {
    with_code(
        "
/datum/a
    var/const/Y = Y
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [(2, "recursive constant reference: Y".to_owned())]
            );
        },
    );
}

#[test]
fn a_failed_constant_read_through_a_typed_global_reports_nothing_more() {
    with_code(
        "
/datum/globals/var/const/X = sqrt(4)
/var/datum/globals/GLOB = null
/obj/var/freq = GLOB.X
",
        |context, tree| {
            assert_eq!(
                errors(&context),
                [(1, "non-constant function call: sqrt".to_owned())]
            );
            assert!(!is_folded(&tree, "/obj", "freq"));
        },
    );
}

#[test]
fn a_failed_non_const_var_read_as_a_constant_is_still_not_const() {
    // `X` fails before its reader on a subtype is evaluated. Reading it
    // through a typed global requires a const, and that is reported too.
    with_code(
        "
/datum/globals/var/X = sqrt(4)
/var/datum/globals/GLOB = null
/datum/globals/reader/var/freq = GLOB.X
",
        |context, _| {
            assert_eq!(
                errors(&context),
                [
                    (1, "non-constant function call: sqrt".to_owned()),
                    (3, "non-const variable: X".to_owned()),
                ]
            );
        },
    );
}
