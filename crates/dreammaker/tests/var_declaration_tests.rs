extern crate dreammaker as dm;

use dm::objtree::ObjectTree;
use dm::{Context, Parser, Preprocessor};

fn with_code<F: FnOnce(Context, ObjectTree)>(code: &'static str, f: F) {
    let context = Context::default();
    let path = std::path::PathBuf::from(r"test.dm");
    let pp = Preprocessor::from_buffer(&context, path, code.trim());
    let mut parser = Parser::new(&context, pp);
    parser.enable_procs();
    let tree = parser.parse_object_tree();
    f(context, tree)
}

#[test]
fn a_var_without_a_value_is_declared_where_it_is_written() {
    // Parsing the last declaration advances to the including file's end.
    let dir = std::env::temp_dir().join(format!("sdmm-var-place-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("world.dme"), "#include \"a.dm\"\n").unwrap();
    std::fs::write(dir.join("a.dm"), "/datum/a\n\tvar/y = 1\n\tvar/x\n").unwrap();
    let context = Context::default();
    let pp = Preprocessor::new(&context, dir.join("world.dme")).unwrap();
    let mut parser = Parser::new(&context, pp);
    parser.enable_procs();
    let tree = parser.parse_object_tree();
    let a = tree.find("/datum/a").unwrap();
    let place = |name: &str| {
        let location = a.get().vars[name].declaration.as_ref().unwrap().location;
        (
            context.file_path(location.file).to_path_buf(),
            location.line,
        )
    };
    let (y, x) = (place("y"), place("x"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(y, (std::path::PathBuf::from("a.dm"), 2));
    assert_eq!(x, (std::path::PathBuf::from("a.dm"), 3));
}

#[test]
fn a_var_declared_twice_on_one_type_is_an_error() {
    with_code(
        "
/client
    var/name2 = 1
/client/var/name2 = 2
/datum/a
    var/v
/datum/a/b
    v = 3
/datum/a/b/var/v
/datum/c/var/w
/datum/c/var/w
/datum/m/var/k
/datum/m/var/k = 1
/client/var/eye
/client/var/eye
/atom/var/tmp/pixel_x
",
        |context, _| {
            let errors = context.errors();
            let duplicates: Vec<String> = errors
                .iter()
                .filter(|e| e.description().starts_with("duplicate definition"))
                .map(|e| {
                    let notes: Vec<u32> = e.notes().iter().map(|n| n.location().line).collect();
                    format!("{}: {} {notes:?}", e.location().line, e.description())
                })
                .collect();
            // Line numbers are relative to the trimmed input. Subtype overrides,
            // subtype redeclarations (which DreamChecker reports), and a single
            // redeclaration of a built-in are allowed.
            assert_eq!(
                duplicates,
                [
                    "3: duplicate definition of var/name2 [2]",
                    "10: duplicate definition of var/w [9]",
                    "12: duplicate definition of var/k [11]",
                    "14: duplicate definition of var/eye [13]",
                ]
            );
        },
    );
}
