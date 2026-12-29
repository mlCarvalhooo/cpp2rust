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
pub unsafe fn test_expect_0() -> Result<(), Exc> {
    let mut x: i32 = 42;
    assert!((((((x) == (42)) as i32) as i64) != 0));
    Ok(())
}
pub unsafe fn test_ctz_1() -> Result<(), Exc> {
    assert!((((8_u32).trailing_zeros() as i32) == (3)));
    assert!((((1_u32).trailing_zeros() as i32) == (0)));
    Ok(())
}
pub unsafe fn test_clz_2() -> Result<(), Exc> {
    assert!((((1_u32).leading_zeros() as i32) == (31)));
    assert!((((2147483648_u32).leading_zeros() as i32) == (0)));
    Ok(())
}
pub unsafe fn test_bswap16_3() -> Result<(), Exc> {
    assert!(((((4660 as u16).swap_bytes()) as i32) == (13330)));
    Ok(())
}
pub unsafe fn test_bswap32_4() -> Result<(), Exc> {
    assert!((((305419896_u32).swap_bytes()) == (2018915346_u32)));
    Ok(())
}
pub unsafe fn test_bswap64_5() -> Result<(), Exc> {
    assert!((((81985529216486895_u64).swap_bytes()) == (17279655951921914625_u64)));
    Ok(())
}
pub unsafe fn test_ctzl_6() -> Result<(), Exc> {
    assert!((((8_u64).trailing_zeros() as i32) == (3)));
    assert!((((1_u64).trailing_zeros() as i32) == (0)));
    Ok(())
}
pub unsafe fn test_popcountl_7() -> Result<(), Exc> {
    assert!((((0_u64).count_ones() as i32) == (0)));
    assert!((((255_u64).count_ones() as i32) == (8)));
    Ok(())
}
pub unsafe fn test_clzl_8() -> Result<(), Exc> {
    assert!((((1_u64).leading_zeros() as i32) == (63)));
    assert!((((9223372036854775808_u64).leading_zeros() as i32) == (0)));
    Ok(())
}
pub unsafe fn test_inff_9() -> Result<(), Exc> {
    let mut inf: f32 = f32::INFINITY;
    assert!(((inf) > (0_f32)));
    assert!(((inf) == ((inf) * (2_f32))));
    assert!((((1_f32) / (inf)) == (0_f32)));
    Ok(())
}
pub unsafe fn test_nanf_10() -> Result<(), Exc> {
    let mut nan: f32 = f32::NAN;
    assert!(((nan) != (nan)));
    assert!((!((nan) < (0_f32))));
    assert!((!((nan) > (0_f32))));
    Ok(())
}
pub unsafe fn test_mul_overflow_long_11() -> Result<(), Exc> {
    let mut r: i64 = 0_i64;
    assert!(
        (!({
            let (val, ovf) = (3_i64).overflowing_mul((7_i64));
            *(&mut r as *mut i64) = val;
            ovf
        }))
    );
    assert!(((r) == (21_i64)));
    assert!(
        ({
            let (val, ovf) = (9223372036854775807_i64).overflowing_mul((2_i64));
            *(&mut r as *mut i64) = val;
            ovf
        })
    );
    Ok(())
}
pub unsafe fn test_mul_overflow_long_long_12() -> Result<(), Exc> {
    let mut r: i64 = 0_i64;
    assert!(
        (!({
            let (val, ovf) = (1000_i64).overflowing_mul((1000_i64));
            *(&mut r as *mut i64) = val;
            ovf
        }))
    );
    assert!(((r) == (1000000_i64)));
    assert!(
        ({
            let (val, ovf) = (9223372036854775807_i64).overflowing_mul((2_i64));
            *(&mut r as *mut i64) = val;
            ovf
        })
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
    test_expect_0()?;
    test_ctz_1()?;
    test_clz_2()?;
    test_bswap16_3()?;
    test_bswap32_4()?;
    test_bswap64_5()?;
    test_ctzl_6()?;
    test_popcountl_7()?;
    test_clzl_8()?;
    test_inff_9()?;
    test_nanf_10()?;
    test_mul_overflow_long_11()?;
    test_mul_overflow_long_long_12()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
