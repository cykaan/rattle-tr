        #[cfg(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"))]
        use libc::__errno as errno_location;
        #[cfg(all(any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx")))))]
        use libc::__errno_location as errno_location;
        #[cfg(all(target_os = "illumos", not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly")))))]
        use libc::___errno as errno_location;
        #[cfg(all(target_os = "freebsd", not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos"))))]
        use libc::__error as errno_location;
        #[cfg(all(target_os = "haiku", not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd"))))]
        use libc::_errnop as errno_location;
        #[cfg(all(any (target_os = "nto" , target_os = "qnx"), not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd", target_os = "haiku"))))]
        use libc::__get_errno_ptr as errno_location;
        #[cfg(all(any (all (target_os = "horizon" , target_arch = "arm") , target_os = "vita"), not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd", target_os = "haiku", any (target_os = "nto" , target_os = "qnx")))))]
        unsafe extern "C" {
            // Not provided by libc: https://github.com/rust-lang/libc/issues/1995
            fn __errno() -> *mut libc::c_int;
        }
        #[cfg(all(any (all (target_os = "horizon" , target_arch = "arm") , target_os = "vita"), not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd", target_os = "haiku", any (target_os = "nto" , target_os = "qnx")))))]
        use __errno as errno_location;
        #[cfg(all(target_os = "aix", not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd", target_os = "haiku", any (target_os = "nto" , target_os = "qnx"), any (all (target_os = "horizon" , target_arch = "arm") , target_os = "vita")))))]
        use libc::_Errno as errno_location;
        #[cfg(not(any(any (target_os = "netbsd" , target_os = "openbsd" , target_os = "android" , target_os = "cygwin" , target_os = "nuttx"), any (target_os = "linux" , target_os = "emscripten" , target_os = "hurd" , target_os = "redox" , target_os = "dragonfly"), target_os = "illumos", target_os = "freebsd", target_os = "haiku", any (target_os = "nto" , target_os = "qnx"), any (all (target_os = "horizon" , target_arch = "arm") , target_os = "vita"), target_os = "aix")))]
        compile_error!("errno_location is not provided for the target");

pub(crate) fn get_errno() -> libc::c_int {
    unsafe { core::ptr::read(errno_location()) }
}
