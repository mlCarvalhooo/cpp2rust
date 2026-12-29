#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() -> Result<(), Exc> {
    object!(src, (CxxVector<i32>), |src| CxxVector::construct(
        (src.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*src.borrow()).begin()));
    object!(mut dst, (CxxVector<i32>), |dst| CxxVector::construct(
        (dst),
        ((src.as_pointer()).bind_rvalue(),)
    ));
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            == ((dst).element((0_usize))))
    );
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 1)
    );
    Ok(())
}
pub fn test_1() -> Result<(), Exc> {
    object!(src, (CxxVector<i32>), |src| CxxVector::construct(
        (src.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(dst, (CxxVector<i32>), |dst| CxxVector::construct(
        (dst.clone()),
        ()
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*src.borrow()).begin()));
    _ = MoveAssignable::move_assign(
        (dst.as_pointer()).bind_lvalue(),
        (src.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*dst.borrow()).element((0_usize)) }))
    );
    _ = PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 2)
    );
    Ok(())
}
pub fn test_2() -> Result<(), Exc> {
    object!(a, (CxxVector<i32>), |a| CxxVector::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| CxxVector::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it_a: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*a.borrow()).begin()));
    let it_b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*b.borrow()).begin()));
    Swappable::swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!(
        (((Indirection::indirection((it_a.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*b.borrow()).element((0_usize)) }))
    );
    assert!(
        (((Indirection::indirection((it_b.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*a.borrow()).element((0_usize)) }))
    );
    (Indirection::indirection((it_a.as_pointer()).bind_lvalue_const()))
        .as_pointer()
        .write(10);
    assert!(((({ (*b.borrow()).element((0_usize)) }).read()) == 10));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_0()? });
    ({ test_1()? });
    ({ test_2()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
