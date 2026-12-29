// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, Exc, FnPtr, Ptr, sorted_order};

// [alg.c.library]: these functions throw what the comparison throws, so they
// can't be the ones of libc, which expect a comparison that returns an int.

// The index of an element for which compare returns 0. compare(i) is negative
// if the key goes before the element i.
fn binary_search(
    n: usize,
    compare: impl Fn(usize) -> Result<i32, Exc>,
) -> Result<Option<usize>, Exc> {
    let (mut low, mut high) = (0, n);
    while low < high {
        let middle = low + (high - low) / 2;
        let order = compare(middle)?;
        if order == 0 {
            return Ok(Some(middle));
        }
        if order < 0 {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    Ok(None)
}

pub fn c_bsearch(
    key: AnyPtr,
    base: AnyPtr,
    n: usize,
    size: usize,
    compare: FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>,
) -> Result<AnyPtr, Exc> {
    let base = base.reinterpret_cast::<u8>();
    let element = |i: usize| base.offset(i * size).to_any();
    let found = binary_search(n, |i| compare.call(key.clone(), element(i)))?;
    Ok(found.map_or(AnyPtr::default(), element))
}

pub fn c_qsort(
    base: AnyPtr,
    n: usize,
    size: usize,
    compare: FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>,
) -> Result<(), Exc> {
    let base: Ptr<u8> = base.reinterpret_cast();
    let element = |i: usize| base.offset(i * size).to_any();
    let order = sorted_order(n, |i, j| Ok(compare.call(element(i), element(j))? < 0))?;
    let bytes: Vec<u8> = (0..n * size).map(|i| base.offset(i).read()).collect();
    for (to, from) in order.into_iter().enumerate() {
        for i in 0..size {
            base.offset(to * size + i).write(bytes[from * size + i]);
        }
    }
    Ok(())
}

type CompareUnsafe =
    Option<unsafe fn(*const libc::c_void, *const libc::c_void) -> Result<i32, Exc>>;

/// # Safety
/// `base` points to `n` elements of `size` bytes, that `compare` takes.
pub unsafe fn c_bsearch_unsafe(
    key: *const libc::c_void,
    base: *const libc::c_void,
    n: usize,
    size: usize,
    compare: CompareUnsafe,
) -> Result<*mut libc::c_void, Exc> {
    let compare = compare.expect("ub: null fn pointer call");
    let element = |i: usize| unsafe { base.byte_add(i * size) };
    let found = binary_search(n, |i| unsafe { compare(key, element(i)) })?;
    Ok(found.map_or(std::ptr::null_mut(), |i| element(i).cast_mut()))
}

/// # Safety
/// `base` points to `n` elements of `size` bytes, that `compare` takes.
pub unsafe fn c_qsort_unsafe(
    base: *mut libc::c_void,
    n: usize,
    size: usize,
    compare: CompareUnsafe,
) -> Result<(), Exc> {
    let compare = compare.expect("ub: null fn pointer call");
    let element = |i: usize| unsafe { base.byte_add(i * size) };
    let order = sorted_order(
        n,
        |i, j| Ok(unsafe { compare(element(i), element(j)) }? < 0),
    )?;
    let mut sorted: Vec<u8> = Vec::with_capacity(n * size);
    for from in order {
        sorted.extend_from_slice(unsafe {
            std::slice::from_raw_parts(element(from).cast::<u8>(), size)
        });
    }
    unsafe { base.cast::<u8>().copy_from(sorted.as_ptr(), n * size) };
    Ok(())
}
