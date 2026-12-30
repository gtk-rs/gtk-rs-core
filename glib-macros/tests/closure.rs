// Take a look at the license at the top of the repository in the LICENSE file.

#[test]
fn closure_failures() {
    let t = trybuild::TestCases::new();

    t.compile_fail("tests/closure_compiletest/01-closure-empty.rs");
    t.compile_fail("tests/closure_compiletest/02-closure-no-move.rs");
    t.compile_fail("tests/closure_compiletest/03-closure-self-no-rename.rs");
    t.compile_fail("tests/closure_compiletest/04-closure-self-field-no-rename.rs");
    t.compile_fail("tests/closure_compiletest/05-closure-multiple-rename.rs");
    t.compile_fail("tests/closure_compiletest/06-closure-unsupported-property.rs");
    t.compile_fail("tests/closure_compiletest/07-closure-string-rename.rs");
    t.compile_fail("tests/closure_compiletest/08-closure-upgrade-or-else-bool.rs");
    t.compile_fail("tests/closure_compiletest/09-closure-upgrade-or-invalid.rs");
    t.compile_fail("tests/closure_compiletest/10-closure-unsupported-attribute.rs");
    t.compile_fail("tests/closure_compiletest/11-closure-multiple-watch.rs");
    t.compile_fail("tests/closure_compiletest/12-closure-duplicate-attribute.rs");
    t.compile_fail("tests/closure_compiletest/13-closure-no-attribute.rs");
    t.compile_fail("tests/closure_compiletest/14-closure-upgrade-or-else-first.rs");
    t.compile_fail("tests/closure_compiletest/15-closure-upgrade-or-else-with-param.rs");
    t.compile_fail("tests/closure_compiletest/16-closure-upgrade-or-else-async.rs");
    t.compile_fail("tests/closure_compiletest/17-closure-upgrade-or-panic-first.rs");
    t.compile_fail("tests/closure_compiletest/18-closure-async-no-move.rs");
    t.compile_fail("tests/closure_compiletest/19-closure-block-no-parens.rs");
    t.compile_fail("tests/closure_compiletest/20-closure-multiple-cfg-watch.rs");
}

#[test]
fn cfg_watch_capture() {
    use glib::{Object, closure, closure_local, prelude::*};

    let closure = closure!(
        #[cfg(any())]
        #[watch(rename_to = watched)]
        missing_object,
        move || 42,
    );
    assert_eq!(closure.invoke::<i32>(&[]), 42);

    let object: Object = Object::new();
    let closure = closure_local!(
        #[cfg(all())]
        #[cfg(test)]
        #[watch(rename_to = watched)]
        object,
        move || watched.type_().name() == "GObject",
    );
    assert!(closure.invoke::<bool>(&[]));
    drop(object);
    assert!(!closure.invoke::<bool>(&[]));
}

#[test]
fn cfg_weak_upgrade_fallback() {
    use std::sync::Arc;

    use glib::closure;

    let disabled = closure!(
        #[cfg(any())]
        #[weak]
        missing,
        #[upgrade_or_default]
        move || 42,
    );
    assert_eq!(disabled.invoke::<i32>(&[]), 42);

    let value = Arc::new(42);
    let enabled = closure!(
        #[cfg(any())]
        #[weak]
        missing,
        #[cfg(all())]
        #[weak(rename_to = captured)]
        value,
        #[upgrade_or_default]
        move || *captured,
    );
    assert_eq!(enabled.invoke::<i32>(&[]), 42);
    drop(value);
    assert_eq!(enabled.invoke::<i32>(&[]), 0);
}
