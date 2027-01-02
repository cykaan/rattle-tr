#![allow(unsafe_code)]

use crate::GetDisjointMutError;

#[cfg(not(feature = "rattle"))]
/// Like `slice::get_disjoint_mut`, although we're not dealing with ranges (yet).
// TODO(MSRV 1.86): remove this in favor of the standard library's method.
pub(super) fn get_disjoint_mut<T, const N: usize>(
    entries: &mut [T],
    indices: [usize; N],
) -> Result<[&mut T; N], GetDisjointMutError> {
    // SAFETY: Can't allow duplicate indices as we would return mutable refs to the same data.
    let len = entries.len();
    for i in 0..N {
        let idx = indices[i];
        if idx >= len {
            return Err(GetDisjointMutError::IndexOutOfBounds);
        } else if indices[..i].contains(&idx) {
            return Err(GetDisjointMutError::OverlappingIndices);
        }
    }

    let entries_ptr = entries.as_mut_ptr();
    Ok(indices.map(move |idx| {
        // SAFETY: The base pointer is valid as it comes from a slice and the reference is always
        // in-bounds & unique as we've already checked the indices above.
        unsafe { &mut *(entries_ptr.add(idx)) }
    }))
}

#[cfg(feature = "rattle")]
/// Like `slice::get_disjoint_mut`, although we're not dealing with ranges (yet).
// TODO(MSRV 1.86): remove this in favor of the standard library's method.
pub(super) fn get_disjoint_mut<T, const N: usize>(
    entries: &mut [T],
    indices: [usize; N],
) -> Result<[&mut T; N], GetDisjointMutError> {
    // SAFETY: Can't allow duplicate indices as we would return mutable refs to the same data.
    let len = entries.len();
    for i in 0..N {
        let idx = indices[i];
        if idx >= len {
            return Err(GetDisjointMutError::IndexOutOfBounds);
        } else if indices[..i].contains(&idx) {
            return Err(GetDisjointMutError::OverlappingIndices);
        }
    }

    Ok(r2r_pick(entries, &indices.map(Some)).map(|x| x.expect("the same index twice")))
}

#[cfg(not(feature = "rattle"))]
/// Like `slice::get_disjoint_mut` but with optional indices,
/// allowing for absent keys from the user's original request.
#[track_caller]
pub(super) fn get_disjoint_opt_mut<T, const N: usize>(
    entries: &mut [T],
    indices: [Option<usize>; N],
) -> [Option<&mut T>; N] {
    // SAFETY: Can't allow duplicate indices as we would return mutable refs to the same data.
    let len = entries.len();
    for i in 0..N {
        if let Some(idx) = indices[i] {
            if idx >= len {
                unreachable!("`get_index_of` returned an out-of-bounds index");
            } else if indices[..i].contains(&Some(idx)) {
                panic!("duplicate keys found");
            }
        }
    }

    let entries_ptr = entries.as_mut_ptr();
    indices.map(move |idx_opt| {
        match idx_opt {
            Some(idx) => {
                // SAFETY: The base pointer is valid as it comes from a slice and the reference is always
                // in-bounds & unique as we've already checked the indices above.
                Some(unsafe { &mut *entries_ptr.add(idx) })
            }
            None => None,
        }
    })
}

#[cfg(feature = "rattle")]
/// Like `slice::get_disjoint_mut` but with optional indices,
/// allowing for absent keys from the user's original request.
#[track_caller]
pub(super) fn get_disjoint_opt_mut<T, const N: usize>(
    entries: &mut [T],
    indices: [Option<usize>; N],
) -> [Option<&mut T>; N] {
    // SAFETY: Can't allow duplicate indices as we would return mutable refs to the same data.
    let len = entries.len();
    for i in 0..N {
        if let Some(idx) = indices[i] {
            if idx >= len {
                unreachable!("`get_index_of` returned an out-of-bounds index");
            } else if indices[..i].contains(&Some(idx)) {
                panic!("duplicate keys found");
            }
        }
    }

    r2r_pick(entries, &indices)
}

// rattle-tr: birkaç elemanı birden ödünç verir; ham adres yerine dilim sırayla bölünür (rust2rattle).
#[cfg(feature = "rattle")]
fn r2r_pick<'a, T, const N: usize>(items: &'a mut [T], at: &[Option<usize>; N]) -> [Option<&'a mut T>; N] {
    let mut out: [Option<&'a mut T>; N] = ::core::array::from_fn(|_| None);
    let mut rest = items;
    let mut base = 0;
    loop {
        // Sıradaki en küçük yer.
        let mut next: Option<(usize, usize)> = None;
        for k in 0..N {
            if let Some(i) = at[k] {
                let nearer = match next {
                    None => true,
                    Some((_, n)) => i < n,
                };
                if i >= base && nearer {
                    next = Some((k, i));
                }
            }
        }
        let Some((k, i)) = next else { break };
        let (left, right) = ::core::mem::take(&mut rest).split_at_mut(i - base + 1);
        out[k] = left.last_mut();
        rest = right;
        base = i + 1;
    }
    out
}
