#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copyCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static useCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct LifetimeTracked {
    #[offset(0)]
    pub uses: i32,
}
impl LifetimeTracked {
    pub fn reset() -> Result<(), Exc> {
        ctorCount_0.with(|rc| {
            *rc.borrow_mut() = {
                copyCount_1.with(|rc| {
                    *rc.borrow_mut() = {
                        dtorCount_2.with(|rc| {
                            *rc.borrow_mut() = {
                                useCount_3.with(|rc| *rc.borrow_mut() = 0);
                                useCount_3.with(|rc| *rc.borrow())
                            }
                        });
                        dtorCount_2.with(|rc| *rc.borrow())
                    }
                });
                copyCount_1.with(|rc| *rc.borrow())
            }
        });
        Ok(())
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = _a0.const_cast();
        field!(this, uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn use_(this: LvalueRef<Const<Self>>) -> Result<(), Exc> {
        let this = this.const_cast();
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
        Ok(())
    }
}
impl Destructible for LifetimeTracked {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct AssertsDtorCountAtExit {
    #[offset(0)]
    pub expected: i32,
}
impl Destructible for AssertsDtorCountAtExit {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        assert!((dtorCount_2.with(|rc| *rc.borrow()) == this.with(|__s| __s.expected)));
    }
}
pub fn count_4() -> Result<i32, Exc> {
    return Ok((*(*n_6.with(Value::clone).borrow_mut()).prefix_inc()));
}
pub fn count_7() -> Result<i32, Exc> {
    return Ok((*(*n_9.with(Value::clone).borrow_mut()).prefix_inc()));
}
pub fn count_10() -> Result<i32, Exc> {
    return Ok((*(*n_12.with(Value::clone).borrow_mut()).prefix_inc()));
}
thread_local!(
    static t_5: Value<LifetimeTracked> = {
        let __static: Value<LifetimeTracked> = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            LifetimeTracked::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_5.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static n_6: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static t_8: Value<LifetimeTracked> = {
        let __static: Value<LifetimeTracked> = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            LifetimeTracked::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_8.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static n_9: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static t_11: Value<LifetimeTracked> = {
        let __static: Value<LifetimeTracked> = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            LifetimeTracked::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_11.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static n_12: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static check_13: Value<AssertsDtorCountAtExit> = {
        let __static: Value<AssertsDtorCountAtExit> =
            Rc::new(RefCell::new(AssertsDtorCountAtExit { expected: 4 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                check_13.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 0));
    assert!((({ count_4()? }) == 1));
    assert!((({ b_count_local_15()? }) == 1));
    assert!((({ count_4()? }) == 2));
    assert!((({ count_7()? }) == 1));
    assert!((({ b_count_int_16()? }) == 2));
    assert!((({ count_7()? }) == 3));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 3));
    assert!((({ count_10()? }) == 1));
    assert!((({ b_count_long_17()? }) == 2));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 4));
    return Ok(0);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S_14 {}
pub fn count_18() -> Result<i32, Exc> {
    return Ok((*(*n_20.with(Value::clone).borrow_mut()).prefix_inc()));
}
thread_local!(
    static t_19: Value<LifetimeTracked> = {
        let __static: Value<LifetimeTracked> = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            LifetimeTracked::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_19.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static n_20: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn b_count_int_16() -> Result<i32, Exc> {
    return Ok(({ count_7()? }));
}
pub fn b_count_long_17() -> Result<i32, Exc> {
    return Ok(({ count_10()? }));
}
pub fn b_count_local_15() -> Result<i32, Exc> {
    return Ok(({ count_18()? }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S_21 {}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = check_13.with(|_| ());
}
