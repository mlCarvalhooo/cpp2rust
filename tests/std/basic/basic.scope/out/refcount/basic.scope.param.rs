#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    #[offset(0)]
    pub amount: i32,
}
impl p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    pub fn constructor_1(this: Ptr<Self>, mut amount: i32) {
        field!(this, amount).write((amount + 1));
        amount += 10;
        assert!((amount == 14));
        assert!((this.with(|__s| __s.amount) == 5));
    }
    pub fn add(this: LvalueRef<Const<Self>>, mut amount: i32) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok((this.with(|__s| __s.amount) + amount));
    }
}
pub fn test_0() -> Result<(), Exc> {
    object!(
        object,
        p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter::constructor_1(4)
    );
    assert!(({ (*object.borrow()).amount } == 5));
    assert!(
        (({
            p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter::add(
                LvalueRef::bind(object.as_pointer()),
                20,
            )?
        }) == 25)
    );
    assert!(({ (*object.borrow()).amount } == 5));
    Ok(())
}
thread_local!(
    pub static rate_1: Value<i32> = Rc::new(RefCell::new(3));
);
pub fn scale_2(mut rate: i32) -> Result<i32, Exc> {
    rate *= 2;
    return Ok(rate);
}
pub fn read_rate_3() -> Result<i32, Exc> {
    return Ok(rate_1.with(|rc| *rc.borrow()));
}
pub fn test_4() -> Result<(), Exc> {
    assert!((({ scale_2(5,)? }) == 10));
    assert!((rate_1.with(|rc| *rc.borrow()) == 3));
    assert!((({ read_rate_3()? }) == 3));
    Ok(())
}
pub fn test_5() -> Result<(), Exc> {
    let mut amount: i32 = 6;
    let total: Value<i32> = Rc::new(RefCell::new(0));
    let add_doubled: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
        {
            let total: Ptr<i32> = total.as_pointer();
        },
        |mut amount: i32| -> Result<i32, Exc> {
            amount *= 2;
            {
                total.with_mut(|__v| *__v = *__v + amount)
            };
            return Ok(amount);
        }
    )));
    assert!(({ (({ (*add_doubled.borrow()).call(4,)? }) == 8) }));
    assert!(({ ((*total.borrow()) == 8) }));
    assert!((amount == 6));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_0()? });
    ({ test_4()? });
    ({ test_5()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = rate_1.with(|_| ());
}
