#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn my_foo_0(mut p: AnyPtr) -> Result<i32, Exc> {
    return Ok((p.reinterpret_cast::<i32>().read()));
}
pub fn foo_1(mut fn_: FnPtr<fn(AnyPtr) -> Result<i32, Exc>>, mut pi: Ptr<i32>) -> Result<i32, Exc> {
    return Ok(({ fn_.call((pi).to_any())? }));
}
pub fn twice_2(mut x: u64) -> Result<u64, Exc> {
    return Ok((x).wrapping_mul(2_u64));
}
pub fn twice_in_place_3(x: LvalueRef<u64>) -> Result<u64, Exc> {
    let x = x.as_pointer();
    x.write({ (x.read()).wrapping_mul(2_u64) });
    return Ok((x.read()));
}
pub fn ret_size_4(mut v: i32) -> Result<usize, Exc> {
    return Ok(((v + 1) as usize));
}
pub fn call_fn_5(mut f: FnPtr<fn(i32) -> Result<usize, Exc>>, mut v: i32) -> Result<usize, Exc> {
    return Ok(({ f.call(v)? }).wrapping_mul(2_usize));
}
pub fn identity_hash_6(mut v: bool) -> Result<usize, Exc> {
    return Ok((v as usize));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct HashHolder_unsigned_long__ptr__bool__ {
    #[offset(0)]
    #[byte_size(8)]
    pub h: FnPtr<fn(bool) -> Result<u64, Exc>>,
}
impl HashHolder_unsigned_long__ptr__bool__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        h: LvalueRef<Const<FnPtr<fn(bool) -> Result<u64, Exc>>>>,
    ) {
        let h = h.const_cast();
        field!(this, h).write((h.read()));
    }
}
thread_local!(
    pub static total_7: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn add_to_total_8(mut x: i32) -> Result<(), Exc> {
    total_7.with(|rc| *rc.borrow_mut() += x);
    Ok(())
}
pub fn pair_sum_9(p: ParameterObject<(Value<i32>, Value<i32>)>) -> Result<i32, Exc> {
    let p = p.as_pointer();
    return Ok(((*(*p.upgrade().deref()).0.borrow()) + (*(*p.upgrade().deref()).1.borrow())));
}
pub fn string_size_10(s: ParameterObject<Vec<i8>>) -> Result<usize, Exc> {
    let s = s.as_pointer();
    return Ok(((*s.upgrade().deref()).len() - 1));
}
pub fn vector_sum_11(v: ParameterObject<CxxVector<i32>>) -> Result<i32, Exc> {
    let v = v.as_pointer();
    return Ok(((({ (*v.upgrade().deref()).element((0_usize)) }).read())
        + (({ (*v.upgrade().deref()).element((1_usize)) }).read())));
}
pub fn is_less_12(o: libcc2rs::StrongOrdering) -> Result<bool, Exc> {
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(o));
    return Ok(libcc2rs::is_lt(({ (*o.borrow()) })));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut fn_: FnPtr<fn(AnyPtr) -> Result<i32, Exc>> =
        FnPtr::<fn(AnyPtr) -> Result<i32, Exc>>::null();
    assert!(((fn_).is_null()));
    assert!(({ (fn_).clone() } != { FnPtr::<fn(AnyPtr) -> Result<i32, Exc>>::new(my_foo_0) }));
    fn_ = FnPtr::<fn(AnyPtr) -> Result<i32, Exc>>::new(my_foo_0);
    assert!((!((fn_).is_null())));
    assert!(({ (fn_).clone() } == { FnPtr::<fn(AnyPtr) -> Result<i32, Exc>>::new(my_foo_0) }));
    let a: Value<i32> = Rc::new(RefCell::new(10));
    assert!(({ ({ ({ foo_1((fn_).clone(), (a.as_pointer()),)? }) } == { (*a.borrow()) }) }));
    let mut ul_fn: FnPtr<fn(u64) -> Result<u64, Exc>> =
        (FnPtr::<fn(u64) -> Result<u64, Exc>>::new(twice_2));
    let mut n: usize = 21_usize;
    let mut r: usize = (({ ul_fn.call((n as u64))? }) as usize);
    assert!((r == 42_usize));
    let mut ul_ref_fn: FnPtr<fn(LvalueRef<u64>) -> Result<u64, Exc>> =
        (FnPtr::<fn(LvalueRef<u64>) -> Result<u64, Exc>>::new(twice_in_place_3));
    let m: Value<usize> = Rc::new(RefCell::new(21_usize));
    let mut q: usize =
        (({ ul_ref_fn.call(LvalueRef::bind((m.as_pointer()).reinterpret_cast::<u64>()))? })
            as usize);
    assert!((q == 42_usize));
    assert!(({ ((*m.borrow()) == 42_usize) }));
    assert!(
        (({ call_fn_5(FnPtr::<fn(i32) -> Result<usize, Exc>>::new(ret_size_4), 3,)? }) == 8_usize)
    );
    object!(hh, (HashHolder_unsigned_long__ptr__bool__), |hh| {
        temporary!(__tmp_0: Value<FnPtr<fn(bool ,) -> Result<u64 , Exc>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        HashHolder_unsigned_long__ptr__bool__::constructor_1(
            hh.clone(),
            LvalueRef::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    (FnPtr::<fn(bool) -> Result<usize, Exc>>::new(identity_hash_6)).cast::<fn(
                        bool,
                    )
                        -> Result<
                        u64,
                        Exc,
                    >>(
                    )
                ))
            )),
        )
    });
    assert!((({ { (*hh.borrow()).h.clone() }.call(true,)? }) == 1_u64));
    let mut handler: FnPtr<fn(i32) -> Result<(), Exc>> =
        FnPtr::<fn(i32) -> Result<(), Exc>>::new(add_to_total_8);
    ({ handler.call(2)? });
    ({ handler.call(3)? });
    assert!((total_7.with(|rc| *rc.borrow()) == 5));
    let mut pf: FnPtr<fn(ParameterObject<(Value<i32>, Value<i32>)>) -> Result<i32, Exc>> =
        FnPtr::<fn(ParameterObject<(Value<i32>, Value<i32>)>) -> Result<i32, Exc>>::new(pair_sum_9);
    {
        temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                _ = temporary!(
                    __tmp_1 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((1))),
                        Rc::new(RefCell::new((2)))
                    )))
                );
                pf.call(ParameterObject::bind(__tmp_1.as_pointer()))?
            }) == 3)
        )
    };
    let mut sf: FnPtr<fn(ParameterObject<Vec<i8>>) -> Result<usize, Exc>> =
        FnPtr::<fn(ParameterObject<Vec<i8>>) -> Result<usize, Exc>>::new(string_size_10);
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                _ = temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                sf.call(ParameterObject::bind(__tmp_2.as_pointer()))?
            }) == 3_usize)
        )
    };
    let mut vf: FnPtr<fn(ParameterObject<CxxVector<i32>>) -> Result<i32, Exc>> =
        FnPtr::<fn(ParameterObject<CxxVector<i32>>) -> Result<i32, Exc>>::new(vector_sum_11);
    {
        temporary!(__tmp_3: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                _ = temporary!(
                    __tmp_3,
                    CxxVector::construct(
                        (__tmp_3.as_pointer()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
                            2
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                vf.call(ParameterObject::bind(__tmp_3.as_pointer()))?
            }) == 3)
        )
    };
    let mut of: FnPtr<fn(libcc2rs::StrongOrdering) -> Result<bool, Exc>> =
        FnPtr::<fn(libcc2rs::StrongOrdering) -> Result<bool, Exc>>::new(is_less_12);
    assert!(
        ({
            of.call(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(1),
                &(2),
            )))?
        })
    );
    assert!(
        (!({
            of.call(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(2),
                &(1),
            )))?
        }))
    );
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
        std::cmp::Ord::cmp(&(1), &(2)),
    )));
    let mut op: Ptr<libcc2rs::StrongOrdering> = (o.as_pointer());
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*op.upgrade().deref()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = total_7.with(|_| ());
}
