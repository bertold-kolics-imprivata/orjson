// SPDX-License-Identifier: MPL-2.0
// Copyright ijl (2024-2026)

use super::DeserializeError;
use super::input::Utf8Buffer;
use crate::ffi::{PyDictRef, PyListRef, PyStrRef};
use core::ptr::NonNull;

#[repr(transparent)]
pub struct Deserializer {
    buffer: Utf8Buffer,
}

impl Deserializer {
    #[inline]
    pub fn from_pyobject(
        ptr: *mut crate::ffi::PyObject,
    ) -> Result<Self, DeserializeError<'static>> {
        let buffer = Utf8Buffer::from_pyobject(ptr)?;
        debug_assert!(!buffer.as_str().is_empty());
        Ok(Self { buffer: buffer })
    }

    #[inline]
    pub fn deserialize(&self) -> Result<NonNull<crate::ffi::PyObject>, DeserializeError<'static>> {
        if self.buffer.len() == 2 {
            cold_path!();
            match self.buffer.as_bytes() {
                b"[]" => return Ok(PyListRef::with_capacity(0).as_non_null_ptr()),
                b"{}" => return Ok(PyDictRef::new().as_non_null_ptr()),
                b"\"\"" => return Ok(PyStrRef::empty().as_non_null_ptr()),
                _ => {}
            }
        }
        crate::deserialize::backend::deserialize(self.buffer.as_str())
    }
}

pub(crate) fn deserialize(
    ptr: *mut crate::ffi::PyObject,
) -> Result<NonNull<crate::ffi::PyObject>, DeserializeError<'static>> {
    let deserializer = Deserializer::from_pyobject(ptr)?;
    // Parsing allocates, which can run Python code on older CPython (a garbage
    // collection finalizer) that releases or resizes the input. Hold an export on it.
    #[cfg(all(CPython, not(Py_GIL_DISABLED)))]
    let _export = export_mutable_input(ptr)?;
    deserializer.deserialize()
}

#[cfg(all(CPython, not(Py_GIL_DISABLED)))]
#[inline]
fn export_mutable_input(
    ptr: *mut crate::ffi::PyObject,
) -> Result<Option<crate::ffi::PyBufferExport>, DeserializeError<'static>> {
    if crate::ffi::PyBytesRef::from_ptr(ptr).is_ok() || PyStrRef::from_ptr(ptr).is_ok() {
        Ok(None)
    } else if let Some(export) = crate::ffi::PyBufferExport::new(ptr) {
        Ok(Some(export))
    } else {
        cold_path!();
        Err(DeserializeError::invalid(std::borrow::Cow::Borrowed(
            super::input::INPUT_TYPE_MESSAGE,
        )))
    }
}
