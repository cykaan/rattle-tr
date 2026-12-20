#![allow(dead_code)]

#[cfg(proc_macro_span)]
pub(crate) mod proc_macro_span;

#[cfg(any(proc_macro_span_file, feature = "rattle"))]
pub(crate) mod proc_macro_span_file;

#[cfg(any(proc_macro_span_location, feature = "rattle"))]
pub(crate) mod proc_macro_span_location;
