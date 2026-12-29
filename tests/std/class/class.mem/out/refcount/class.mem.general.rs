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
    pub static stock_0: Value<i32> = Rc::new(RefCell::new(100));
);
pub fn minimum_1() -> Result<i32, Exc> {
    return Ok(50);
}
pub type anon_2 = u32;
pub const anon_2_reserve: anon_2 = 30;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p7_1_function_body_names_later_member_HasLaterMembers {
    #[offset(0)]
    pub stock: i32,
}
impl p7_1_function_body_names_later_member_HasLaterMembers {
    pub fn take(this: LvalueRef<Self>, mut amount: i32) -> Result<i32, Exc> {
        let this = this.as_pointer();
        {
            field!(this, stock).with_mut(|__v| *__v = *__v - amount)
        };
        return Ok(((this.with(|__s| __s.stock)
            + ({
                p7_1_function_body_names_later_member_HasLaterMembers::minimum(LvalueRef::bind(
                    this.clone(),
                ))?
            }))
            + (anon_2_reserve as i32)));
    }
    pub fn minimum(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok(2);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p7_1_function_body_names_later_member_HasLaterMembers {
    fn default() -> Self {
        { p7_1_function_body_names_later_member_HasLaterMembers { stock: 9 } }
    }
}
pub fn test_3() -> Result<(), Exc> {
    let object: Value<p7_1_function_body_names_later_member_HasLaterMembers> = Rc::new(
        RefCell::new(<p7_1_function_body_names_later_member_HasLaterMembers>::default()),
    );
    assert!(
        (({
            p7_1_function_body_names_later_member_HasLaterMembers::take(
                LvalueRef::bind(object.as_pointer()),
                3,
            )?
        }) == 38)
    );
    assert!(({ (*object.borrow()).stock } == 6));
    assert!((stock_0.with(|rc| *rc.borrow()) == 100));
    Ok(())
}
thread_local!(
    pub static step_4: Value<i32> = Rc::new(RefCell::new(100));
);
thread_local!(
    pub static step_5: Value<i32> = Rc::new(RefCell::new(4));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p7_2_default_argument_names_later_member_HasLaterStaticStep {
    #[offset(0)]
    pub total: i32,
}
impl p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub fn advance(this: LvalueRef<Self>, mut amount: i32) -> Result<i32, Exc> {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return Ok(this.with(|__s| __s.total));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p7_2_default_argument_names_later_member_HasLaterStaticStep {
    fn default() -> Self {
        { p7_2_default_argument_names_later_member_HasLaterStaticStep { total: 1 } }
    }
}
pub fn test_6() -> Result<(), Exc> {
    let object: Value<p7_2_default_argument_names_later_member_HasLaterStaticStep> = Rc::new(
        RefCell::new(<p7_2_default_argument_names_later_member_HasLaterStaticStep>::default()),
    );
    assert!(
        (({
            p7_2_default_argument_names_later_member_HasLaterStaticStep::advance(
                LvalueRef::bind(object.as_pointer()),
                step_5.with(|rc| *rc.borrow()),
            )?
        }) == 5)
    );
    assert!(
        (({
            p7_2_default_argument_names_later_member_HasLaterStaticStep::advance(
                LvalueRef::bind(object.as_pointer()),
                2,
            )?
        }) == 7)
    );
    assert!((step_4.with(|rc| *rc.borrow()) == 100));
    Ok(())
}
thread_local!(
    pub static member_calls_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static base_8: Value<i32> = Rc::new(RefCell::new(100));
);
pub fn scaled_9(mut amount: i32) -> Result<i32, Exc> {
    return Ok((amount * 1000));
}
thread_local!(
    pub static base_10: Value<i32> = Rc::new(RefCell::new(4));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    pub fn scaled(this: LvalueRef<Const<Self>>, mut amount: i32) -> Result<i32, Exc> {
        let this = this.const_cast();
        (*member_calls_7.with(Value::clone).borrow_mut()).prefix_inc();
        return Ok((amount * 10));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, first).write((base_10.with(|rc| *rc.borrow()) + 1));
        field!(this, second).write(( { p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands :: scaled ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . first ) , ) .expect("unsupported exception") } ) );
    }
}
pub fn test_11() -> Result<(), Exc> {
    object!(object, p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands::constructor_1());
    assert!(({ (*object.borrow()).first } == 5));
    assert!(({ (*object.borrow()).second } == 50));
    assert!((member_calls_7.with(|rc| *rc.borrow()) == 1));
    assert!((base_8.with(|rc| *rc.borrow()) == 100));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_3()? });
    ({ test_6()? });
    ({ test_11()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = stock_0.with(|_| ());
    let _ = step_4.with(|_| ());
    let _ = step_5.with(|_| ());
    let _ = member_calls_7.with(|_| ());
    let _ = base_8.with(|_| ());
    let _ = base_10.with(|_| ());
}
