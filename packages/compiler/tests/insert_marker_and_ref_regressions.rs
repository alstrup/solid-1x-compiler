// Integration tests link the rlib, whose Node-API registration constructors
// have no host to resolve against.
#![cfg(not(feature = "node"))]

//! Regressions found by running a large Solid 1.9 application's render tests
//! against this compiler. Both produced output that compiled and ran, but
//! rendered differently from the Babel compiler's.

use dom_expressions_compiler::{compile, CompileOptions};

fn options() -> CompileOptions {
    CompileOptions {
        module_name: "r-dom".into(),
        filename: Some("regression.tsx".into()),
        built_ins: vec!["For".into(), "Show".into()],
        ..CompileOptions::default()
    }
}

fn compiled(source: &str) -> String {
    compile(source, &options()).expect("the source compiles").code
}

/// Two dynamic children in front of one static node share that node as their
/// insert marker. The marker has to be the node captured before any insert
/// runs: re-walking `parent.firstChild` for the second insert finds the first
/// insert's node and puts the second child in front of the first.
#[test]
fn insert_marker_is_the_cached_node_not_a_fresh_walk() {
    let code = compiled("const view = <div>{a()}{b()}<b>x</b></div>;");
    assert!(
        !code.contains(".firstChild)") && !code.contains(".nextSibling)"),
        "an insert marker re-walks the DOM:\n{code}"
    );
    assert_eq!(
        code.matches(", _el$2)").count(),
        2,
        "both inserts take the static node's own id as marker:\n{code}"
    );

    let code = compiled("const view = <div><i>y</i>{a()}{b()}<b>x</b>{c()}</div>;");
    assert!(
        !code.contains(".firstChild)") && !code.contains(".nextSibling)"),
        "an insert marker re-walks the DOM:\n{code}"
    );
}

/// Babel strips `as` and non-null wrappers before classifying a ref, on
/// components as on native elements. A wrapped ref used to be dropped from
/// the component's props.
#[test]
fn component_ref_survives_typescript_wrappers() {
    for source in [
        "let el; const view = <Comp ref={el as any} />;",
        "let el; const view = <Comp ref={el!} />;",
        "const setRef = (node) => {}; const view = <Comp ref={setRef as any} />;",
    ] {
        let code = compiled(source);
        assert!(code.contains("ref"), "the ref prop is dropped for `{source}`:\n{code}");
    }
}
