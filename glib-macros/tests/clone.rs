// Take a look at the license at the top of the repository in the LICENSE file.

use std::{
    pin::pin,
    rc::Rc,
    sync::Arc,
    task::{Context, Poll, Waker},
};

use glib::clone;

#[test]
fn clone() {
    let _ = clone!(move || {});
    let fut = clone!(async move {});
    drop(fut);

    let x = 1;
    let _ = clone!(move || {
        println!("foo {x}");
        1
    });

    let x = 1;
    let y = String::from("123");
    let v = Rc::new(1);
    let _ = clone!(
        #[strong]
        v,
        move || {
            println!("foo {x} {y} {v}");
            1
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[strong(rename_to = y)]
        v,
        move || {
            println!("foo {y}");
            1
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[strong(rename_to = y)]
        Rc::strong_count(&v),
        move || {
            println!("foo {y}");
            1
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[strong]
        v,
        move |a: i32, b: &str| {
            println!("foo {a} {b} {v}");
            1
        }
    );

    let x = 1;
    let y = String::from("123");
    let v = Rc::new(1);
    let fut = clone!(
        #[strong]
        v,
        async move {
            println!("foo {x} {y} {v}");
            1
        }
    );
    drop(fut);

    let v = Rc::new(1);
    let _ = clone!(
        #[weak]
        v,
        move || {
            println!("foo {v}");
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[weak]
        v,
        #[upgrade_or_else]
        || None::<i32>,
        move || {
            println!("foo {v}");
            Some(1)
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[weak]
        v,
        #[upgrade_or]
        None::<i32>,
        move || {
            println!("foo {v}");
            Some(1)
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[weak]
        v,
        #[upgrade_or_default]
        move || {
            println!("foo {v}");
            Some(1)
        }
    );

    let v = Rc::new(1);
    let w = Rc::new(2);
    let x = Rc::new(3);
    let _ = clone!(
        #[weak]
        v,
        #[weak]
        w,
        #[upgrade_or_else]
        || {
            let x: Rc<i32> = x;
            Some(*x)
        },
        move || {
            println!("foo {v} {w}");
            Some(1)
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[weak]
        v,
        #[upgrade_or_panic]
        move || {
            println!("foo {v}");
            Some(1)
        }
    );

    let v = Rc::new(1);
    let _ = clone!(
        #[weak_allow_none]
        v,
        move || {
            println!("foo {}", v.unwrap());
            Some(1)
        }
    );

    let v = "123";
    let _ = clone!(
        #[to_owned]
        v,
        move || {
            println!("foo {v}");
            1
        }
    );
}

#[test]
fn clone_failures() {
    let t = trybuild::TestCases::new();

    t.compile_fail("tests/clone_compiletest/01-clone-empty.rs");
    t.compile_fail("tests/clone_compiletest/02-clone-no-move.rs");
    t.compile_fail("tests/clone_compiletest/03-clone-self-no-rename.rs");
    t.compile_fail("tests/clone_compiletest/04-clone-self-field-no-rename.rs");
    t.compile_fail("tests/clone_compiletest/05-clone-multiple-rename.rs");
    t.compile_fail("tests/clone_compiletest/06-clone-unsupported-property.rs");
    t.compile_fail("tests/clone_compiletest/07-clone-string-rename.rs");
    t.compile_fail("tests/clone_compiletest/08-clone-upgrade-or-else-bool.rs");
    t.compile_fail("tests/clone_compiletest/09-clone-upgrade-or-invalid.rs");
    t.compile_fail("tests/clone_compiletest/10-clone-unsupported-attribute.rs");
    t.compile_fail("tests/clone_compiletest/11-clone-watch.rs");
    t.compile_fail("tests/clone_compiletest/12-clone-duplicate-attribute.rs");
    t.compile_fail("tests/clone_compiletest/13-clone-no-attribute.rs");
    t.compile_fail("tests/clone_compiletest/14-clone-upgrade-or-else-first.rs");
    t.compile_fail("tests/clone_compiletest/15-clone-upgrade-or-else-with-param.rs");
    t.compile_fail("tests/clone_compiletest/16-clone-upgrade-or-else-async.rs");
    t.compile_fail("tests/clone_compiletest/17-clone-upgrade-or-panic-first.rs");
    t.compile_fail("tests/clone_compiletest/18-clone-async-no-move.rs");
    t.compile_fail("tests/clone_compiletest/19-clone-block-no-parens.rs");
    t.compile_fail("tests/clone_compiletest/25-clone-cfg-placement.rs");
}

// Ensures that no warning are emitted if the return value is a unit tuple.
#[test]
fn clone_unit_tuple_return() {
    let t = trybuild::TestCases::new();

    t.pass("tests/clone_compiletest/20-clone-unit-tuple-1.rs");
    t.pass("tests/clone_compiletest/21-clone-unit-tuple-2.rs");
    t.pass("tests/clone_compiletest/22-clone-unit-tuple-3.rs");
    t.pass("tests/clone_compiletest/23-clone-unit-tuple-4.rs");
    t.pass("tests/clone_compiletest/24-clone-unit-tuple-5.rs");
}

#[test]
fn cfg_captures() {
    let number = Rc::new(7);
    let text = String::from("hello");

    macro_rules! capture {
        ($strong:ident, $weak:ident, $optional:ident, $owned:ident; $($body:tt)*) => {
            clone!(
                #[cfg(all())]
                #[cfg(test)]
                #[strong(rename_to = $strong)]
                number,
                #[cfg(all())]
                #[cfg(any())]
                #[strong]
                missing_strong,
                #[cfg(all())]
                #[weak(rename_to = $weak)]
                number,
                #[cfg(any())]
                #[weak]
                missing_weak,
                #[cfg(all())]
                #[weak_allow_none(rename_to = $optional)]
                number,
                #[cfg(any())]
                #[weak_allow_none]
                missing_optional,
                #[cfg(all())]
                #[to_owned(rename_to = $owned)]
                text.as_str(),
                #[cfg(any())]
                #[to_owned(rename_to = missing)]
                missing_text.as_str(),
                #[upgrade_or_default]
                $($body)*,
            )
        };
    }

    let closure = capture!(strong, weak, optional, owned; move || {
        assert!(Rc::ptr_eq(&strong, &weak));
        assert!(Rc::ptr_eq(&strong, &optional.unwrap()));
        owned.clone()
    });
    let future = capture!(strong, weak, optional, owned; async move {
        assert!(Rc::ptr_eq(&strong, &weak));
        assert!(Rc::ptr_eq(&strong, &optional.unwrap()));
        owned
    });

    assert_eq!(closure(), "hello");
    assert_eq!(
        pin!(future).poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(String::from("hello")),
    );
    assert_eq!(Rc::strong_count(&number), 2);
}

#[test]
fn cfg_weak_upgrade_fallbacks() {
    macro_rules! disabled_weak {
        ($($fallback:tt)*) => {
            clone!(
                #[cfg(all())]
                #[cfg(any())]
                #[weak]
                missing,
                #[cfg(any())]
                #[weak]
                also_missing,
                $($fallback)*
                move || 42,
            )
        };
    }

    assert_eq!(disabled_weak!(#[upgrade_or_default])(), 42);
    assert_eq!(
        disabled_weak!(
            #[upgrade_or]
            missing_value,
        )(),
        42
    );
    assert_eq!(
        disabled_weak!(
            #[upgrade_or_else]
            || missing_value,
        )(),
        42
    );
    assert_eq!(disabled_weak!(#[upgrade_or_panic])(), 42);

    let value = Arc::new(42);
    macro_rules! enabled_weak {
        ($($fallback:tt)*) => {
            clone!(
                #[cfg(any())]
                #[weak]
                missing,
                #[cfg(all(),)]
                #[cfg(test)]
                #[weak]
                value,
                $($fallback)*
                move || *value,
            )
        };
    }

    let future = clone!(
        #[cfg(any())]
        #[weak]
        missing,
        #[upgrade_or_default]
        async move {
            42
        },
    );
    assert_eq!(
        pin!(future).poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(42),
    );

    let with_default = enabled_weak!(#[upgrade_or_default]);
    let with_value = enabled_weak!(
        #[upgrade_or]
        1,
    );
    let with_closure = enabled_weak!(
        #[upgrade_or_else]
        || 2,
    );
    let with_panic = enabled_weak!(#[upgrade_or_panic]);
    assert_eq!(with_panic(), 42);
    drop(value);
    assert_eq!(with_default(), 0);
    assert_eq!(with_value(), 1);
    assert_eq!(with_closure(), 2);
    assert!(std::panic::catch_unwind(with_panic).is_err());
}
