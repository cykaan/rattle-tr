// rattle-tr: `Box<OsStr>` ve `Box<CStr>` (`library/std/src/ffi/boxed.rt`). Beklenen çıktı rustc'nin.

//! The system's text and C text in a box.

use std::ffi::{CStr, CString, OsStr, OsString};

fn os() {
    let boxed: Box<OsStr> = OsString::from("dosya.txt").into_boxed_os_str();
    println!("{boxed:?} {} {:?}", boxed.len(), boxed.to_str());

    let same = Box::<OsStr>::from(OsStr::new("dosya.txt"));
    let other: Box<OsStr> = OsString::from("b").into();
    println!("{} {} {:?}", boxed == same, boxed < other, other.cmp(&boxed));
    println!("{:?} {:?}", same.clone().into_os_string(), OsString::from(other.clone()));
    println!("{:?}", Box::<OsStr>::default());
}

fn c() {
    let boxed: Box<CStr> = CString::new("merhaba").unwrap().into_boxed_c_str();
    println!("{boxed:?} {:?} {}", boxed.to_bytes(), boxed.count_bytes());

    let same = Box::<CStr>::from(c"merhaba");
    let other: Box<CStr> = CString::new("a").unwrap().into();
    println!("{} {} {:?}", boxed == same, boxed < other, other.cmp(&boxed));
    println!("{:?} {:?}", same.clone().into_c_string(), CString::from(other.clone()));
    println!("{:?}", Box::<CStr>::default());
}

fn main() {
    os();
    c();
}
