//! Encoders

pub mod int;
pub mod steim;

use std::collections::VecDeque;

/// The `Encode` trait allows for encoding a time series into a byte buffer.
///
/// Implementors of the `Encode` trait are referred to as 'Encoders'. The central trait method
/// is `encode`, which performs the actual encoding. The other trait methods are primarily
/// used for properly setting up an output buffer, and for deciding, when to call `encode`
/// to flush an input buffer.
pub trait Encode<T> : Sync {
    /// Maximum number of samples that may fit into a given buffer.
    ///
    /// Returns the maximum number of samples that may be encoded into a buffer of the
    /// specified size, assuming best-case compression for compressed formats.
    fn capacity(&self, space: usize) -> usize;

    /// Encoding specific frame size.
    ///
    /// An encoding's frame size is the smallest output buffer size that may be used to
    /// encode any data. For example, a stream of plain 32-bit integers will have a frame
    /// size of 4 bytes, while Steim-compressed data will have a frame size of 64 bytes.
    ///
    /// The buffer space used for encoding any data will always be an integer multiple of the
    /// frame size. Hence, fully useful output buffers must be sized accordingly to a non-zero
    /// integer multiple of this value. Furthermore, depending on the surrounding container
    /// format, the buffer's location within some larger data structure may need to be
    /// aligned to the frame size.
    fn frame_size(&self) -> usize;

    /// Encodes data into buffer.
    ///
    /// As much of the given data will be encoded, as will fit into the given buffer.
    /// The given `VecDeque` may contain any number of values other than zero. In case
    /// there are not enough input values to fill the output buffer, any unused buffer
    /// space will be zeroed out. Values that were successfully encoded are removed from
    /// the beginning of the `VecDeque`, leaving only values that did not fit into the
    /// buffer.
    ///
    /// The buffer must be large enough to allow encoding at least one sample, and sized as an
    /// integer multiple of the encoding's frame size. Any callee should inquire the frame size
    /// by calling the Trait method `frame_size`, and setup the buffer accordingly.
    ///
    /// The `pre` argument shall point to a single-sample buffer tracking the latest previously
    /// encoded sample for this data stream. This is needed for some encoding formats, such
    /// as the Steim-compressed formats, that include as first value the difference between
    /// a block's first sample and a previous block's last sample. Before returning, this method
    /// will update the value in the `pre` buffer to that of the last encoded sample.
    ///
    /// The method returns a tuple of two values: the first giving the number of samples that
    /// were successfully encoded; the second giving the number of data frames within the buffer
    /// that were used for this.
    ///
    /// # Panics
    ///
    /// Implementations shall panic if the provided output buffer is zero sized, or if its size
    /// is not an integer multiple of the encoding's frame size.
    ///
    /// Implementation shall also panic if the provided input deque is empty. This is to avoid
    /// creating empty data blocks in output files. Many encoding formats do not specify what
    /// to do in this edge case, and at least some third-party readers have been found to cause
    /// serious issues when encountering such files with empty data blocks. Also, feeding an
    /// empty dataset to an encoder should never be necessary, and is typically indicative
    /// of an earlier error.
    fn encode(&self, buf: &mut [u8], pre: &mut Option<T>, data: &mut VecDeque<T>) -> (usize, usize);
}

// =============================

pub trait Decode {
    fn decode(&self, buf: &[u8], pre: &mut i32, data: &mut Vec<i32>, max_samples: usize);
}





#[cfg(test)]
mod test {
    use std::collections::VecDeque;
    use super::{Encode, Decode};


    fn xorshift32(state: &mut u32) -> u32 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *state = x;
        x
    }

    fn setup_zeros(len: usize) -> VecDeque<i32> {
        let mut data = VecDeque::new();
        for _ in 0 .. len {
            data.push_back(0);
        }
        data
    }

    fn setup_saw(len: usize) -> VecDeque<i32> {
        let mut data = VecDeque::new();
        let mut state = 42;
        for _i in 0 .. len {
            let rng = xorshift32(&mut state);
            data.push_back((rng & 0xffffff) as i32 - 0xe00000);
        }
        data
    }

    fn roundtrip(data: VecDeque<i32>, enc: &dyn Encode<i32>, dec: &dyn Decode) {
        let mut input = data.clone();
        let mut output = Vec::new();
        let mut buf = vec![0u8; 4096];
        let mut pre = None;

        let (_, _) = enc.encode(&mut buf, &mut pre, &mut input);
        let mut pre = 0; // HACK
        dec.decode(&buf, &mut pre, &mut output, data.len());

        assert_eq!(data, output);
    }


    #[test]
    fn ahem() {
        const LEN: usize = 64;

        //let data = setup_zeros(LEN);
        let data = setup_saw(LEN);
        let enc = super::steim::Steim2Encoder;
        let dec = super::steim::Steim2Decoder;
        roundtrip(data, &enc, &dec);

        let data = setup_zeros(LEN);
        let enc = super::int::Int32Encoder;
        let dec = super::int::Int32Decoder;
        roundtrip(data, &enc, &dec);


    }
}
