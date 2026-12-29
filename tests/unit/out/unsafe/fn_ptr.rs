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
pub unsafe fn my_foo_0(mut p: *mut ::libc::c_void) -> Result<i32, Exc> {
    return Ok((*(p as *mut i32)));
}
pub unsafe fn foo_1(
    mut fn_: Option<unsafe fn(*mut ::libc::c_void) -> Result<i32, Exc>>,
    mut pi: *mut i32,
) -> Result<i32, Exc> {
    return Ok((fn_).unwrap()((pi as *mut ::libc::c_void))?);
}
pub unsafe fn twice_2(mut x: u64) -> Result<u64, Exc> {
    return Ok((x).wrapping_mul(2_u64));
}
pub unsafe fn twice_in_place_3(x: LvalueRef<u64>) -> Result<u64, Exc> {
    let x = (x.as_ptr() as *mut u64);
    (*x) = (*x).wrapping_mul(2_u64);
    return Ok((*x));
}
pub unsafe fn ret_size_4(mut v: i32) -> Result<usize, Exc> {
    return Ok((((v) + (1)) as usize));
}
pub unsafe fn call_fn_5(
    mut f: Option<unsafe fn(i32) -> Result<usize, Exc>>,
    mut v: i32,
) -> Result<usize, Exc> {
    return Ok(((f).unwrap()(v)?).wrapping_mul(2_usize));
}
pub unsafe fn identity_hash_6(mut v: bool) -> Result<usize, Exc> {
    return Ok((v as usize));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct HashHolder_unsigned_long__ptr__bool__ {
    pub h: Option<unsafe fn(bool) -> Result<u64, Exc>>,
}
impl HashHolder_unsigned_long__ptr__bool__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        h: LvalueRef<Const<Option<unsafe fn(bool) -> Result<u64, Exc>>>>,
    ) {
        let h = (h.as_ptr() as *const Option<unsafe fn(bool) -> Result<u64, Exc>>);
        (&raw mut (*this).h).write((*h));
    }
}
pub static mut total_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn add_to_total_8(mut x: i32) -> Result<(), Exc> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)) += x;
    Ok(())
}
pub unsafe fn pair_sum_9(p: ParameterObject<(i32, i32)>) -> Result<i32, Exc> {
    let p = (p.as_ptr() as *mut (i32, i32));
    return Ok((((*p).0) + ((*p).1)));
}
pub unsafe fn string_size_10(s: ParameterObject<Vec<libc::c_char>>) -> Result<usize, Exc> {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    return Ok(((*s).len() - 1));
}
pub unsafe fn vector_sum_11(v: ParameterObject<CxxVector<i32>>) -> Result<i32, Exc> {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    return Ok(((*(*v).element((0_usize))) + (*(*v).element((1_usize)))));
}
pub unsafe fn is_less_12(mut o: libcc2rs::StrongOrdering) -> Result<bool, Exc> {
    return Ok(libcc2rs::is_lt((o)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut fn_: Option<unsafe fn(*mut ::libc::c_void) -> Result<i32, Exc>> = None;
    assert!(((fn_).is_none()));
    assert!(((fn_) != (Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> Result<i32, Exc>))));
    fn_ = Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> Result<i32, Exc>);
    assert!((!((fn_).is_none())));
    assert!(((fn_) == (Some(my_foo_0 as unsafe fn(*mut ::libc::c_void) -> Result<i32, Exc>))));
    let mut a: i32 = 10;
    assert!(((foo_1(fn_, (&mut a as *mut i32),)?) == (a)));
    let mut ul_fn: Option<unsafe fn(u64) -> Result<u64, Exc>> =
        (Some(twice_2 as unsafe fn(u64) -> Result<u64, Exc>));
    let mut n: usize = 21_usize;
    let mut r: usize = ((ul_fn).unwrap()((n as u64))? as usize);
    assert!(((r) == (42_usize)));
    let mut ul_ref_fn: Option<unsafe fn(LvalueRef<u64>) -> Result<u64, Exc>> =
        (Some(twice_in_place_3 as unsafe fn(LvalueRef<u64>) -> Result<u64, Exc>));
    let mut m: usize = 21_usize;
    let mut q: usize =
        ((ul_ref_fn).unwrap()(LvalueRef::bind(&mut *(&raw mut m).cast::<u64>()))? as usize);
    assert!(((q) == (42_usize)));
    assert!(((m) == (42_usize)));
    assert!(
        ((call_fn_5(Some(ret_size_4 as unsafe fn(i32) -> Result<usize, Exc>), 3,)?) == (8_usize))
    );
    object!(hh, (HashHolder_unsigned_long__ptr__bool__), |hh| {
        temporary!(__tmp_0: Option<unsafe fn(bool ,) -> Result<u64 , Exc>> = ZeroInitialization::zero_init());
        HashHolder_unsigned_long__ptr__bool__::constructor_1(
            hh,
            LvalueRef::bind(temporary!(
                __tmp_0 = std::mem::transmute::<
                    Option<unsafe fn(bool) -> Result<usize, Exc>>,
                    Option<unsafe fn(bool) -> Result<u64, Exc>>,
                >(Some(
                    identity_hash_6 as unsafe fn(bool) -> Result<usize, Exc>
                ))
            )),
        )
    });
    assert!((((hh.h).unwrap()(true,)?) == (1_u64)));
    let mut handler: Option<unsafe fn(i32) -> Result<(), Exc>> =
        Some(add_to_total_8 as unsafe fn(i32) -> Result<(), Exc>);
    (handler).unwrap()(2)?;
    (handler).unwrap()(3)?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)) == (5)));
    let mut pf: Option<unsafe fn(ParameterObject<(i32, i32)>) -> Result<i32, Exc>> =
        Some(pair_sum_9 as unsafe fn(ParameterObject<(i32, i32)>) -> Result<i32, Exc>);
    {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (({
                _ = temporary!(__tmp_1 = ((1), (2)));
                (pf).unwrap()(ParameterObject::bind(&mut __tmp_1))?
            }) == (3))
        )
    };
    let mut sf: Option<unsafe fn(ParameterObject<Vec<libc::c_char>>) -> Result<usize, Exc>> =
        Some(string_size_10 as unsafe fn(ParameterObject<Vec<libc::c_char>>) -> Result<usize, Exc>);
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (({
                _ = temporary!(
                    __tmp_2 = std::slice::from_raw_parts(
                        (c"abc".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                (sf).unwrap()(ParameterObject::bind(&mut __tmp_2))?
            }) == (3_usize))
        )
    };
    let mut vf: Option<unsafe fn(ParameterObject<CxxVector<i32>>) -> Result<i32, Exc>> =
        Some(vector_sum_11 as unsafe fn(ParameterObject<CxxVector<i32>>) -> Result<i32, Exc>);
    {
        temporary!(__tmp_3: CxxVector<i32> = ZeroInitialization::zero_init());
        assert!(
            (({
                _ = temporary!(
                    __tmp_3,
                    Constructor::construct(
                        (&raw mut __tmp_3),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                                .bind_parameter_object(),
                        )
                    )
                );
                (vf).unwrap()(ParameterObject::bind(&mut __tmp_3))?
            }) == (3))
        )
    };
    let mut of: Option<unsafe fn(libcc2rs::StrongOrdering) -> Result<bool, Exc>> =
        Some(is_less_12 as unsafe fn(libcc2rs::StrongOrdering) -> Result<bool, Exc>);
    assert!(
        ((of).unwrap()(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(1),
            &(2)
        )),)?)
    );
    assert!(
        (!((of).unwrap()(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(2),
            &(1)
        )),)?))
    );
    let mut o: libcc2rs::StrongOrdering =
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(1), &(2)));
    let mut op: *mut libcc2rs::StrongOrdering = (&mut o as *mut libcc2rs::StrongOrdering);
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((*op));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_7);
}
