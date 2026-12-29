#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(__return: Ptr<Vec<i8>>, v: ParameterObject<Vec<i8>>) -> Result<(), Exc> {
    let v = v.as_pointer();
    __return.write({
        let mut r = ({ (*v.upgrade().deref()).clone() });
        r.pop();
        (Ptr::<i8>::from_string_literal(b" str")).with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        r
    });
    return Ok(());
}
pub fn fn2_1(v: LvalueRef<Const<Vec<i8>>>) -> Result<LvalueRef<Const<Vec<i8>>>, Exc> {
    let v = v.const_cast();
    return Ok(LvalueRef::bind((v).clone()));
}
pub fn log_to_2(
    mut out: Ptr<CFile>,
    mut fmt: Ptr<i8>,
    mut args_2: Ptr<i8>,
    mut args_3: i32,
) -> Result<(), Exc> {
    _ = libcc2rs::fprintf(
        ((out).clone()),
        ((fmt).clone()),
        &Box::<[VaArg]>::from([((args_2).clone()).into(), (args_3).into()]),
    );
    Ok(())
}
pub fn log_to_3(mut out: Ptr<CFile>, mut fmt: Ptr<i8>, mut args: i32) -> Result<(), Exc> {
    _ = libcc2rs::fprintf(
        ((out).clone()),
        ((fmt).clone()),
        &Box::<[VaArg]>::from([(args).into()]),
    );
    Ok(())
}
pub fn log_fmt_4(mut fmt: Ptr<i8>, mut v: i32) -> Result<(), Exc> {
    _ = libcc2rs::fprintf(
        libcc2rs::c_stdout(),
        ((fmt).clone()),
        &Box::<[VaArg]>::from([(v).into()]),
    );
    Ok(())
}
pub fn put_5(out: LvalueRef<CFile>, mut s: Ptr<i8>) -> Result<(), Exc> {
    let out = out.as_pointer();
    _ = {
        let mut __tmp_0 = { (out).clone() };
        match (s)
            .with_c_bytes(|__bytes| (__tmp_0).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        }
    };
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    _ = fprintf!(
        libcc2rs::c_stdout(),
        b"%s\n",
        Ptr::<i8>::from_string_literal(b"fprintf stdout")
    );
    _ = fprintf!(libcc2rs::c_stdout(), b"%d %u %ld\n", 1, 2_u32, 3_i64);
    _ = fprintf!(libcc2rs::c_stdout(), b"hello world");
    let mut in_: Ptr<CFile> = libcc2rs::c_stdin();
    assert!((!((in_).is_null())));
    _ = printf!(b"%s\n", Ptr::<i8>::from_string_literal(b"printf"));
    _ = printf!(b"hello world");
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a string")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    _ = printf!(b"%s\n", (s.decay()));
    _ = {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s\n",
            (temporary!(
                __tmp_1,
                ({
                    _ = temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"foo")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    fn_0(
                        __tmp_1.as_pointer(),
                        ParameterObject::bind(__tmp_2.as_pointer()),
                    )?
                })
            )
            .decay())
        )
    };
    _ = printf!(
        b"%s\n",
        (({ fn2_1(LvalueRef::bind(s.as_pointer()),)? })
            .const_cast()
            .decay())
    );
    ({
        log_to_2(
            libcc2rs::c_stdout(),
            Ptr::<i8>::from_string_literal(b"%s %d\n"),
            Ptr::<i8>::from_string_literal(b"runtime"),
            4,
        )?
    });
    ({
        log_to_3(
            libcc2rs::c_stderr(),
            Ptr::<i8>::from_string_literal(b"%d\n"),
            5,
        )?
    });
    ({ log_fmt_4(Ptr::<i8>::from_string_literal(b"%d\n"), 6)? });
    _ = printf!(b"{} %ju %jd\n", 5_u64, (-6_i32 as i64));
    let mut fp: Ptr<CFile> = libcc2rs::c_stdout();
    ({
        put_5(
            LvalueRef::bind((fp).clone()),
            Ptr::<i8>::from_string_literal(b"value\n"),
        )?
    });
    let mut bytes: Ptr<i8> = Ptr::<i8>::from_string_literal(b"\xe9\xc3\xa9");
    _ = printf!(
        b"\xff%s|%c|%.1s|%5s\n",
        (bytes).clone(),
        ((elem!(bytes, 0).read()) as i32),
        bytes.offset((1) as isize),
        (bytes).clone()
    );
    _ = fprintf!(libcc2rs::c_stderr(), b"\xff%s\n", (bytes).clone());
    _ = printf!(b"no newline, ");
    ({
        put_5(
            LvalueRef::bind((fp).clone()),
            Ptr::<i8>::from_string_literal(b"then fputs\n"),
        )?
    });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
