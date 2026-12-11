// SPDX-License-Identifier: (Apache-2.0 OR MIT)
// Copyright ijl (2021-2026), Baul (2020)

use crate::ffi::{Py_buffer, Py_hash_t, Py_ssize_t, PyObject, PyVarObject};
use core::ffi::c_int;

#[repr(C)]
pub(crate) struct _PyManagedBufferObject {
    pub ob_base: *mut PyObject,
    pub flags: c_int,
    pub exports: Py_ssize_t,
    pub master: *mut Py_buffer,
}

#[repr(C)]
pub(crate) struct PyMemoryViewObject {
    pub ob_base: PyVarObject,
    pub mbuf: *mut _PyManagedBufferObject,
    pub hash: Py_hash_t,
    pub flags: c_int,
    pub exports: Py_ssize_t,
    pub view: Py_buffer,
    pub weakreflist: *mut PyObject,
    pub ob_array: [Py_ssize_t; 1],
}

#[allow(non_snake_case)]
#[inline(always)]
pub(crate) unsafe fn PyMemoryView_GET_BUFFER(op: *mut PyObject) -> *const Py_buffer {
    unsafe { &raw const (*op.cast::<PyMemoryViewObject>()).view }
}

// _Py_MEMORYVIEW_RELEASED in CPython's Objects/memoryobject.c
const MEMORYVIEW_RELEASED: c_int = 0x001;

#[allow(non_snake_case)]
#[inline(always)]
pub(crate) unsafe fn PyMemoryView_IsReleased(op: *mut PyObject) -> bool {
    unsafe { (*op.cast::<PyMemoryViewObject>()).flags & MEMORYVIEW_RELEASED != 0 }
}

/// A buffer export held on a bytearray or memoryview. While it is held, the
/// exporter cannot be resized or released, even if Python code runs, so the
/// borrowed `&'static str` over its memory stays valid.
pub(crate) struct PyBufferExport {
    view: Py_buffer,
}

impl PyBufferExport {
    #[inline]
    pub(crate) fn new(ptr: *mut PyObject) -> Option<Self> {
        unsafe {
            let mut view = core::mem::MaybeUninit::<Py_buffer>::uninit();
            if crate::ffi::PyObject_GetBuffer(ptr, view.as_mut_ptr(), crate::ffi::PyBUF_SIMPLE) != 0
            {
                cold_path!();
                crate::ffi::PyErr_Clear();
                None
            } else {
                Some(Self {
                    view: view.assume_init(),
                })
            }
        }
    }
}

impl Drop for PyBufferExport {
    fn drop(&mut self) {
        unsafe { crate::ffi::PyBuffer_Release(&raw mut self.view) }
    }
}
