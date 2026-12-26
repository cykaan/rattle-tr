use crate::consts;
use core::fmt;
use digest::{
    HashMarker, InvalidOutputSize, Output,
    array::Array,
    block_api::{
        AlgorithmName, Block, BlockSizeUser, Buffer, BufferKindUser, Eager, OutputSizeUser,
        TruncSide, UpdateCore, VariableOutputCore,
    },
    common::hazmat::{DeserializeStateError, SerializableState, SerializedState},
    typenum::{U32, U40, U64, U80, U128, Unsigned},
};

pub use crate::{sha256::compress256, sha512::compress512};

/// Core block-level SHA-256 hasher with variable output size.
///
/// Supports initialization only for 28 and 32 byte output sizes,
/// i.e. 224 and 256 bits respectively.
#[derive(Clone)]
pub struct Sha256VarCore {
    state: consts::State256,
    block_len: u64,
}

impl HashMarker for Sha256VarCore {}

impl BlockSizeUser for Sha256VarCore {
    type BlockSize = U64;
}

impl BufferKindUser for Sha256VarCore {
    type BufferKind = Eager;
}

impl UpdateCore for Sha256VarCore {
    #[inline]
    fn update_blocks(&mut self, blocks: &[Block<Self>]) {
        self.block_len += blocks.len() as u64;
        let blocks = Array::cast_slice_to_core(blocks);
        compress256(&mut self.state, blocks);
    }
}

impl OutputSizeUser for Sha256VarCore {
    type OutputSize = U32;
}

impl VariableOutputCore for Sha256VarCore {
    const TRUNC_SIDE: TruncSide = TruncSide::Left;

    #[inline]
    fn new(output_size: usize) -> Result<Self, InvalidOutputSize> {
        let state = match output_size {
            28 => consts::H256_224,
            32 => consts::H256_256,
            _ => return Err(InvalidOutputSize),
        };
        let block_len = 0;
        Ok(Self { state, block_len })
    }

    #[inline]
    fn finalize_variable_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Output<Self>) {
        let bs = Self::BlockSize::to_u64();
        let bit_len = 8 * (buffer.get_pos() as u64 + bs * self.block_len);
        buffer.len64_padding_be(bit_len, |b| compress256(&mut self.state, &[b.0]));

        let (chunks, tail) = out.as_chunks_mut();
        assert!(tail.is_empty());

        for (chunk, val) in chunks.iter_mut().zip(self.state.iter()) {
            *chunk = val.to_be_bytes();
        }
    }
}

impl AlgorithmName for Sha256VarCore {
    #[inline]
    fn write_alg_name(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha256")
    }
}

impl fmt::Debug for Sha256VarCore {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha256VarCore { ... }")
    }
}

impl Drop for Sha256VarCore {
    fn drop(&mut self) {
        #[cfg(feature = "zeroize")]
        {
            use digest::zeroize::Zeroize;
            self.state.zeroize();
            self.block_len.zeroize();
        }
    }
}

#[cfg(feature = "zeroize")]
impl digest::zeroize::ZeroizeOnDrop for Sha256VarCore {}

impl SerializableState for Sha256VarCore {
    type SerializedStateSize = U40;

    fn serialize(&self) -> SerializedState<Self> {
        let mut res = SerializedState::<Self>::default();
        let (state_dst, len_dst) = res.split_at_mut(32);

        let (chunks, tail) = state_dst.as_chunks_mut();
        assert!(tail.is_empty());
        for (val, chunk) in self.state.iter().zip(chunks.iter_mut()) {
            *chunk = val.to_le_bytes();
        }

        len_dst.copy_from_slice(&self.block_len.to_le_bytes());

        res
    }

    fn deserialize(
        serialized_state: &SerializedState<Self>,
    ) -> Result<Self, DeserializeStateError> {
        let (serialized_state, serialized_block_len) = serialized_state.split::<U32>();

        let (chunks, tail) = serialized_state.as_chunks();
        assert!(tail.is_empty());
        let state = core::array::from_fn(|i| u32::from_le_bytes(chunks[i]));

        // rattle-tr: `as_ref` Rattle'da iki impl'e uyuyor; aynı baytlar açıkça kopyalanır.
        let mut len_bytes = [0u8; 8];
        len_bytes.copy_from_slice(&serialized_block_len[..]);
        let block_len = u64::from_le_bytes(len_bytes);

        Ok(Self { state, block_len })
    }
}

/// Core block-level SHA-512 hasher with variable output size.
///
/// Supports initialization only for 28, 32, 48, and 64 byte output sizes,
/// i.e. 224, 256, 384, and 512 bits respectively.
#[derive(Clone)]
pub struct Sha512VarCore {
    state: consts::State512,
    block_len: u128,
}

impl HashMarker for Sha512VarCore {}

impl BlockSizeUser for Sha512VarCore {
    type BlockSize = U128;
}

impl BufferKindUser for Sha512VarCore {
    type BufferKind = Eager;
}

impl UpdateCore for Sha512VarCore {
    #[inline]
    fn update_blocks(&mut self, blocks: &[Block<Self>]) {
        self.block_len += blocks.len() as u128;
        let blocks = Array::cast_slice_to_core(blocks);
        compress512(&mut self.state, blocks);
    }
}

impl OutputSizeUser for Sha512VarCore {
    type OutputSize = U64;
}

impl VariableOutputCore for Sha512VarCore {
    const TRUNC_SIDE: TruncSide = TruncSide::Left;

    #[inline]
    fn new(output_size: usize) -> Result<Self, InvalidOutputSize> {
        let state = match output_size {
            28 => consts::H512_224,
            32 => consts::H512_256,
            48 => consts::H512_384,
            64 => consts::H512_512,
            _ => return Err(InvalidOutputSize),
        };
        let block_len = 0;
        Ok(Self { state, block_len })
    }

    #[inline]
    fn finalize_variable_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Output<Self>) {
        let bs = Self::BlockSize::to_u64() as u128;
        let bit_len = 8 * (buffer.get_pos() as u128 + bs * self.block_len);
        buffer.len128_padding_be(bit_len, |b| compress512(&mut self.state, &[b.0]));

        let (chunks, tail) = out.as_chunks_mut();
        assert!(tail.is_empty());

        for (chunk, val) in chunks.iter_mut().zip(self.state.iter()) {
            *chunk = val.to_be_bytes();
        }
    }
}

impl AlgorithmName for Sha512VarCore {
    #[inline]
    fn write_alg_name(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha512")
    }
}

impl fmt::Debug for Sha512VarCore {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha512VarCore { ... }")
    }
}

impl Drop for Sha512VarCore {
    fn drop(&mut self) {
        #[cfg(feature = "zeroize")]
        {
            use digest::zeroize::Zeroize;
            self.state.zeroize();
            self.block_len.zeroize();
        }
    }
}
#[cfg(feature = "zeroize")]
impl digest::zeroize::ZeroizeOnDrop for Sha512VarCore {}

impl SerializableState for Sha512VarCore {
    type SerializedStateSize = U80;

    fn serialize(&self) -> SerializedState<Self> {
        let mut res = SerializedState::<Self>::default();
        let (state_dst, len_dst) = res.split_at_mut(64);

        let (chunks, tail) = state_dst.as_chunks_mut();
        assert!(tail.is_empty());
        for (val, chunk) in self.state.iter().zip(chunks.iter_mut()) {
            *chunk = val.to_le_bytes();
        }

        len_dst.copy_from_slice(&self.block_len.to_le_bytes());

        res
    }

    fn deserialize(
        serialized_state: &SerializedState<Self>,
    ) -> Result<Self, DeserializeStateError> {
        let (serialized_state, serialized_block_len) = serialized_state.split::<U64>();

        let (chunks, tail) = serialized_state.as_chunks();
        assert!(tail.is_empty());
        let state = core::array::from_fn(|i| u64::from_le_bytes(chunks[i]));

        // rattle-tr: `as_ref` Rattle'da iki impl'e uyuyor; aynı baytlar açıkça kopyalanır.
        let mut len_bytes = [0u8; 16];
        len_bytes.copy_from_slice(&serialized_block_len[..]);
        let block_len = u128::from_le_bytes(len_bytes);

        Ok(Self { state, block_len })
    }
}

/// rattle-tr: `CtOutWrapper<VarCore, N>` yerine her SHA-2 türü için somut, sabit çıktılı çekirdek.
/// Rattle, genel sarmalayıcıdaki ilişkili tipleri üst trait sınırından gelenle eşleyemediği için
/// aynı işi somut tiplerle yapar; davranış `CtOutWrapper` ile birebir aynıdır (SHA-2'de kesme soldan).
#[cfg(feature = "rattle")]
macro_rules! sabit_cekirdek {
    ($(#[$doc:meta])* $name:ident, $var:ident, $bs:ty, $out:ty, $n:literal, $ser:ty) => {
        $(#[$doc])*
        #[derive(Clone)]
        pub struct $name {
            inner: $var,
        }

        impl HashMarker for $name {}

        impl BlockSizeUser for $name {
            type BlockSize = $bs;
        }

        impl BufferKindUser for $name {
            type BufferKind = Eager;
        }

        impl OutputSizeUser for $name {
            type OutputSize = $out;
        }

        impl UpdateCore for $name {
            #[inline]
            fn update_blocks(&mut self, blocks: &[Block<Self>]) {
                UpdateCore::update_blocks(&mut self.inner, blocks);
            }
        }

        impl digest::block_api::FixedOutputCore for $name {
            #[inline]
            fn finalize_fixed_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Output<Self>) {
                let mut full_res: Output<$var> = Default::default();
                VariableOutputCore::finalize_variable_core(&mut self.inner, buffer, &mut full_res);
                out.copy_from_slice(&full_res[..$n]);
            }
        }

        impl Default for $name {
            #[inline]
            fn default() -> Self {
                match <$var as VariableOutputCore>::new($n) {
                    Ok(inner) => Self { inner },
                    Err(_) => unreachable!(),
                }
            }
        }

        impl digest::Reset for $name {
            #[inline]
            fn reset(&mut self) {
                *self = Default::default();
            }
        }

        impl AlgorithmName for $name {
            fn write_alg_name(f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <$var as AlgorithmName>::write_alg_name(f)?;
                f.write_str("_")?;
                write!(f, "{}", $n)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <Self as AlgorithmName>::write_alg_name(f)
            }
        }

        #[cfg(feature = "zeroize")]
        impl digest::zeroize::ZeroizeOnDrop for $name {}

        impl SerializableState for $name {
            type SerializedStateSize = $ser;

            fn serialize(&self) -> SerializedState<Self> {
                self.inner.serialize()
            }

            fn deserialize(
                serialized_state: &SerializedState<Self>,
            ) -> Result<Self, DeserializeStateError> {
                <$var as SerializableState>::deserialize(serialized_state).map(|inner| Self { inner })
            }
        }
    };
}

#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-224 çekirdeği.
    Sha224Core, Sha256VarCore, U64, digest::typenum::U28, 28, U40
);
#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-256 çekirdeği.
    Sha256Core, Sha256VarCore, U64, U32, 32, U40
);
#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-384 çekirdeği.
    Sha384Core, Sha512VarCore, U128, digest::typenum::U48, 48, U80
);
#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-512 çekirdeği.
    Sha512Core, Sha512VarCore, U128, U64, 64, U80
);
#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-512/224 çekirdeği.
    Sha512_224Core, Sha512VarCore, U128, digest::typenum::U28, 28, U80
);
#[cfg(feature = "rattle")]
sabit_cekirdek!(
    /// SHA-512/256 çekirdeği.
    Sha512_256Core, Sha512VarCore, U128, U32, 32, U80
);

/// Sabit çıktılı çekirdekler (Rust'ta `CtOutWrapper`).
#[cfg(not(feature = "rattle"))]
mod sabit {
    use digest::{block_api::CtOutWrapper, consts::{U28, U32, U48, U64}};
    use super::{Sha256VarCore, Sha512VarCore};
    /// SHA-224 çekirdeği.
    pub type Sha224Core = CtOutWrapper<Sha256VarCore, U28>;
    /// SHA-256 çekirdeği.
    pub type Sha256Core = CtOutWrapper<Sha256VarCore, U32>;
    /// SHA-384 çekirdeği.
    pub type Sha384Core = CtOutWrapper<Sha512VarCore, U48>;
    /// SHA-512 çekirdeği.
    pub type Sha512Core = CtOutWrapper<Sha512VarCore, U64>;
    /// SHA-512/224 çekirdeği.
    pub type Sha512_224Core = CtOutWrapper<Sha512VarCore, U28>;
    /// SHA-512/256 çekirdeği.
    pub type Sha512_256Core = CtOutWrapper<Sha512VarCore, U32>;
}
#[cfg(not(feature = "rattle"))]
pub use sabit::*;
