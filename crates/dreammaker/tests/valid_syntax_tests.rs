extern crate dreammaker as dm;

use dm::ast::Statement;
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
fn switch_without_cases() {
    with_code(
        "
/proc/test(a)
    switch (a)
    return 1
",
        |context, tree| {
            context.assert_success();
            let proc = tree.root().get_proc("test").unwrap();
            let code = proc.get().code.as_ref().unwrap();
            match &code[0].elem {
                Statement::Switch { cases, default, .. } => {
                    assert!(cases.is_empty());
                    assert!(default.is_none());
                },
                other => panic!("expected Switch, got {other:?}"),
            }
            assert!(matches!(code[1].elem, Statement::Return(Some(_))));
        },
    );
}

#[test]
fn switch_with_cases_leaves_no_indentation_hint() {
    with_code(
        "
/proc/a(x)
    switch(x)
        if(1)
            return
    var/y = = 2
",
        |context, _| {
            let errors = context.errors();
            assert!(!errors.is_empty());
            for error in errors.iter() {
                for note in error.notes() {
                    assert!(
                        !note.description().contains("indentation"),
                        "unexpected note: {}",
                        note.description()
                    );
                }
            }
        },
    );
}

#[test]
fn for_loop_with_mixed_separators() {
    with_code(
        "
/proc/test(a, b)
    for (a = 0; a < 5, a++)
        b++
    for (a = 0, a < 5; a++)
        b++
",
        |context, tree| {
            context.assert_success();
            let proc = tree.root().get_proc("test").unwrap();
            let code = proc.get().code.as_ref().unwrap();
            assert_eq!(code.len(), 2);
            for statement in code.iter() {
                match &statement.elem {
                    Statement::ForLoop {
                        init, test, inc, ..
                    } => assert!(init.is_some() && test.is_some() && inc.is_some()),
                    other => panic!("expected ForLoop, got {other:?}"),
                }
            }
        },
    );
}
