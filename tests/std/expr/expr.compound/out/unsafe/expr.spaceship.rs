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
    let mut small: i32 = 3;
    let mut large: i32 = 7;
    let mut order: libcc2rs::StrongOrdering =
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(large)));
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(large), &(small))))))
    );
    assert!(
        (libcc2rs::is_eq((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(small))))))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(large)))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(large), &(small)))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(small)))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let mut low: u32 = 1_u32;
    let mut high: u32 = 4000000000_u32;
    assert!(
        (libcc2rs::is_lt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(low), &(high))))))
    );
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(high), &(low))))))
    );
    let mut negative: i64 = (-5_i32 as i64);
    let mut positive: i64 = 5_i64;
    assert!(
        (libcc2rs::is_lt(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(negative), &(positive))))
        ))
    );
    Ok(())
}
pub unsafe fn test_1() -> Result<(), Exc> {
    let mut small: f64 = 1.5_f64;
    let mut large: f64 = 2.5_f64;
    let mut order: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(small), &(large)));
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_gt(
            (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                &(large),
                &(small)
            )))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                &(small),
                &(small)
            )))
        ))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                    &(small),
                    &(large),
                ))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let mut zero: f64 = 0_f64;
    let mut nan: f64 = ((zero) / (zero));
    let mut unordered: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(nan), &(small)));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((unordered));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_UNORDERED));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (((!(libcc2rs::is_lt((unordered)))) && (!(libcc2rs::is_gt((unordered)))))
            && (!(libcc2rs::is_eq((unordered)))))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                    &(nan),
                    &(nan),
                ))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_UNORDERED));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    Ok(())
}
pub unsafe fn test_2() -> Result<(), Exc> {
    let mut values: [i32; 3] = [10, 20, 30];
    let mut first: *mut i32 = (&mut values[(0) as usize] as *mut i32);
    let mut last: *mut i32 = (&mut values[(2) as usize] as *mut i32);
    let mut order: libcc2rs::StrongOrdering =
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(first), &(last)));
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(last), &(first))))))
    );
    assert!(
        (libcc2rs::is_eq((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(first), &(first))))))
    );
    Ok(())
}
pub unsafe fn as_weak_3(mut lhs: i32, mut rhs: i32) -> Result<libcc2rs::WeakOrdering, Exc> {
    return Ok(libcc2rs::WeakOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(lhs), &(rhs)))),
    ));
}
pub unsafe fn as_partial_4(mut lhs: i32, mut rhs: i32) -> Result<libcc2rs::PartialOrdering, Exc> {
    return Ok(libcc2rs::PartialOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(lhs), &(rhs)))),
    ));
}
pub unsafe fn test_5() -> Result<(), Exc> {
    assert!((libcc2rs::is_lt((as_weak_3(1, 2,)?))));
    assert!((libcc2rs::is_eq((as_weak_3(2, 2,)?))));
    assert!((libcc2rs::is_gt((as_partial_4(3, 2,)?))));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((as_partial_4(2, 2)?));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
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
    test_0()?;
    test_1()?;
    test_2()?;
    test_5()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
