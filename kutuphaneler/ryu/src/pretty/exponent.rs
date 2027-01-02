use crate::digit_table::DIGIT_TABLE;
use core::ptr;

#[cfg(not(feature = "rattle"))]
#[cfg_attr(feature = "no-panic", inline)]
pub unsafe fn write_exponent3(mut k: isize, mut result: *mut u8) -> usize {
    let sign = k < 0;
    if sign {
        *result = b'-';
        result = result.add(1);
        k = -k;
    }

    debug_assert!(k < 1000);
    if k >= 100 {
        *result = b'0' + (k / 100) as u8;
        k %= 100;
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result.add(1), 2);
        sign as usize + 3
    } else if k >= 10 {
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result, 2);
        sign as usize + 2
    } else {
        *result = b'0' + k as u8;
        sign as usize + 1
    }
}

#[cfg(feature = "rattle")]
#[cfg_attr(feature = "no-panic", inline)]
pub  fn write_exponent3(mut k: isize, result_buf: &mut [u8], mut result: usize) -> usize {
    let sign = k < 0;
    if sign {
        result_buf[result] = b'-';
        result = (result + (1));
        k = -k;
    }

    debug_assert!(k < 1000);
    if k >= 100 {
        result_buf[result] = b'0' + (k / 100) as u8;
        k %= 100;
        let d = &DIGIT_TABLE[(k * 2) as usize..];
        { let (r2r_at, r2r_n) = ((result + (1)), 2); result_buf[r2r_at..r2r_at + r2r_n].copy_from_slice(&d[..r2r_n]); };
        sign as usize + 3
    } else if k >= 10 {
        let d = &DIGIT_TABLE[(k * 2) as usize..];
        { let (r2r_at, r2r_n) = (result, 2); result_buf[r2r_at..r2r_at + r2r_n].copy_from_slice(&d[..r2r_n]); };
        sign as usize + 2
    } else {
        result_buf[result] = b'0' + k as u8;
        sign as usize + 1
    }
}

#[cfg(not(feature = "rattle"))]
#[cfg_attr(feature = "no-panic", inline)]
pub unsafe fn write_exponent2(mut k: isize, mut result: *mut u8) -> usize {
    let sign = k < 0;
    if sign {
        *result = b'-';
        result = result.add(1);
        k = -k;
    }

    debug_assert!(k < 100);
    if k >= 10 {
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result, 2);
        sign as usize + 2
    } else {
        *result = b'0' + k as u8;
        sign as usize + 1
    }
}

#[cfg(feature = "rattle")]
#[cfg_attr(feature = "no-panic", inline)]
pub  fn write_exponent2(mut k: isize, result_buf: &mut [u8], mut result: usize) -> usize {
    let sign = k < 0;
    if sign {
        result_buf[result] = b'-';
        result = (result + (1));
        k = -k;
    }

    debug_assert!(k < 100);
    if k >= 10 {
        let d = &DIGIT_TABLE[(k * 2) as usize..];
        { let (r2r_at, r2r_n) = (result, 2); result_buf[r2r_at..r2r_at + r2r_n].copy_from_slice(&d[..r2r_n]); };
        sign as usize + 2
    } else {
        result_buf[result] = b'0' + k as u8;
        sign as usize + 1
    }
}
