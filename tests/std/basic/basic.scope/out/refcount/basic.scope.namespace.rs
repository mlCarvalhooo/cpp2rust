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
    pub static global_calls_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static inner_calls_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn helper_2() -> Result<i32, Exc> {
    (*global_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return Ok(100);
}
pub fn run_3() -> Result<i32, Exc> {
    return Ok(({ helper_4()? }));
}
pub fn helper_4() -> Result<i32, Exc> {
    (*inner_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
    return Ok(9);
}
pub fn test_5() -> Result<(), Exc> {
    assert!((({ run_3()? }) == 9));
    assert!((inner_calls_1.with(|rc| *rc.borrow()) == 1));
    assert!((global_calls_0.with(|rc| *rc.borrow()) == 0));
    Ok(())
}
thread_local!(
    pub static global_calls_6: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static inner_calls_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn base_8() -> Result<i32, Exc> {
    (*global_calls_6.with(Value::clone).borrow_mut()).prefix_inc();
    return Ok(100);
}
pub fn base_9() -> Result<i32, Exc> {
    (*inner_calls_7.with(Value::clone).borrow_mut()).prefix_inc();
    return Ok(7);
}
pub fn twice_11() -> Result<i32, Exc> {
    return Ok((({ base_9()? }) * 2));
}
thread_local!(
    pub static stored_10: Value<i32> = Rc::new(RefCell::new((({ base_9().unwrap() }) + 1)));
);
pub fn test_12() -> Result<(), Exc> {
    assert!((stored_10.with(|rc| *rc.borrow()) == 8));
    assert!((inner_calls_7.with(|rc| *rc.borrow()) == 1));
    assert!((({ twice_11()? }) == 14));
    assert!((inner_calls_7.with(|rc| *rc.borrow()) == 2));
    assert!((global_calls_6.with(|rc| *rc.borrow()) == 0));
    Ok(())
}
thread_local!(
    pub static count_13: Value<i32> = Rc::new(RefCell::new(4));
);
thread_local!(
    pub static count_14: Value<i32> = Rc::new(RefCell::new(100));
);
pub fn next_15() -> Result<i32, Exc> {
    return Ok((*(*count_13.with(Value::clone).borrow_mut()).prefix_inc()));
}
pub fn test_16() -> Result<(), Exc> {
    assert!((({ next_15()? }) == 5));
    assert!((count_13.with(|rc| *rc.borrow()) == 5));
    assert!((count_14.with(|rc| *rc.borrow()) == 100));
    assert!((count_14.with(|rc| *rc.borrow()) == 100));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_5()? });
    ({ test_12()? });
    ({ test_16()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = global_calls_0.with(|_| ());
    let _ = inner_calls_1.with(|_| ());
    let _ = global_calls_6.with(|_| ());
    let _ = inner_calls_7.with(|_| ());
    let _ = stored_10.with(|_| ());
    let _ = count_13.with(|_| ());
    let _ = count_14.with(|_| ());
}
