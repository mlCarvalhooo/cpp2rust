#![deny(unused_must_use)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut x: i32 = (*(v).element((1_usize)));
    assert!(((x) == (2)));
    Ok(())
}
pub unsafe fn test_1() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(a, (CxxAllocator<i32>), |a| Constructor::construct(
        (a),
        ((v).get_allocator(),)
    ));
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (
            (2_usize),
            (&mut (5)).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )
    ));
    assert!(((((w).size()) == (2_usize)) && ((*(w).element((1_usize))) == (5))));
    Ok(())
}
pub unsafe fn test_2() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *mut i32 = (v).data();
    (*p) = 7;
    assert!(((*(v).element((0_usize))) == (7)));
    p.prefix_inc();
    assert!(((*p) == (2)));
    Ok(())
}
pub unsafe fn test_3() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *const i32 = (v).data();
    assert!((((*p.offset((0) as isize)) == (1)) && ((*p.offset((2) as isize)) == (3))));
    Ok(())
}
pub unsafe fn test_4() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let r: *mut i32 = &mut (*(v).element((1_usize)));
    (*r) = 8;
    assert!(((*(v).element((1_usize))) == (8)));
    (*(v).element((1_usize))) = 9;
    assert!(((*r) == (9)));
    Ok(())
}
pub unsafe fn test_5() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let r: *const i32 = &(*(v).element((2_usize)));
    assert!(((*r) == (3)));
    (*(v).element((2_usize))) = 6;
    assert!(((*r) == (6)));
    Ok(())
}
pub unsafe fn test_6() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut n: usize = (v).size();
    assert!(((n) == (3_usize)));
    n = 0_usize;
    n.prefix_dec();
    assert!(((n) > ((v).size())));
    Ok(())
}
pub unsafe fn test_7() -> Result<(), Exc> {
    let mut d: isize = 0_isize;
    d.prefix_dec();
    assert!(((d) < (0_isize)));
    d = 3_isize;
    assert!(((d) == (3_isize)));
    Ok(())
}
pub unsafe fn test_8() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut it: RandomAccessIterator<i32> = (v).begin();
    (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)) = 5;
    assert!(((*(v).element((0_usize))) == (5)));
    _ = PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (2))
    );
    _ = AdditionAssignment::addition_assignment(
        (&mut it).bind_lvalue(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr();
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut ((v).end())).bind_lvalue_const()
        ))
    );
    Ok(())
}
pub unsafe fn test_9() -> Result<(), Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut it: RandomAccessIterator<i32> = (v).begin();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *const i32))
            == (1))
    );
    _ = PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *const i32))
            == (2))
    );
    _ = AdditionAssignment::addition_assignment(
        (&mut it).bind_lvalue(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr();
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut ((v).end())).bind_lvalue_const()
        ))
    );
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_0()?;
    test_1()?;
    test_2()?;
    test_3()?;
    test_4()?;
    test_5()?;
    test_6()?;
    test_7()?;
    test_8()?;
    test_9()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
