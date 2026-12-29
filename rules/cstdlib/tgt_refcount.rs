// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(a0: AnyPtr) {
    libcc2rs::c_free(a0)
}

fn f3(a0: usize) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f4(a0: AnyPtr, a1: usize) -> AnyPtr {
    libcc2rs::c_realloc(a0, a1)
}

fn f5(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_calloc(a0, a1)
}

fn f6(a0: Ptr<i8>) -> Ptr<i8> {
    use ::std::os::unix::ffi::OsStrExt;
    match a0.with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name))) {
        Some(__val) => Ptr::alloc_c_str(__val.as_bytes()),
        None => Ptr::null(),
    }
}

fn f9(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<i8> {
    match a0.with_c_os_str(|__path| ::std::fs::canonicalize(__path)) {
        Ok(__p) => {
            let mut __bytes = __p.into_os_string().into_encoded_bytes();
            __bytes.push(0);
            if a1.is_null() {
                Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
            } else {
                a1.write_c_bytes(&__bytes);
                a1
            }
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            Ptr::null()
        }
    }
}

fn f7(
    a0: AnyPtr,
    a1: AnyPtr,
    a2: usize,
    a3: usize,
    a4: FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>,
) -> Result<AnyPtr, Exc> {
    libcc2rs::c_bsearch(a0, a1, a2, a3, a4)
}

fn f8(
    a0: AnyPtr,
    a1: usize,
    a2: usize,
    a3: FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>,
) -> Result<(), Exc> {
    libcc2rs::c_qsort(a0, a1, a2, a3)
}
