//! Integer Encoders
//!
//! Currently only includes an Int-32 encoder. Int-16 support may be added back in later.


use super::Encode;
use std::collections::VecDeque;


// ============================================================
// Following is just a test to see how multiplexed data might be handled
pub struct BlahEncoder;
impl Encode<[i32; 3]> for BlahEncoder {
    fn capacity(&self, space: usize) -> usize {
        space / 4
    }

    fn frame_size(&self) -> usize {
        4
    }

    fn encode(&self, buf: &mut [u8], _pre: &mut Option<[i32; 3]>, data: &mut VecDeque<[i32; 3]>) -> (usize, usize) {
        use crate::util::bin::put_i32_be;
        assert!(buf.len() > 4);

        // bail out if no samples given at all???
        //let mut prev = [0, 0, 0];
        let mut samples = 0;

        for p in buf.chunks_mut(12) {
            if let Some(datum) = data.pop_front() {
                put_i32_be(p, datum[0]);
                put_i32_be(&mut p[4..], datum[1]);
                put_i32_be(&mut p[8..], datum[2]);
                //prev = datum;
                samples += 1;
            } else {
                put_i32_be(p, 0);
            }
        }

        //*pre = prev; // HACK TODO
        (samples, samples)
    }
}


// ==========================================================


pub struct Int32Encoder;

impl Encode<i32> for Int32Encoder {
    fn capacity(&self, space: usize) -> usize {
        space / 4
    }

    fn frame_size(&self) -> usize {
        4
    }

    fn encode(&self, buf: &mut [u8], _pre: &mut Option<i32>, data: &mut VecDeque<i32>) -> (usize, usize) {
        use crate::util::bin::put_i32_be;
        assert!(buf.len() > 4);

        // bail out if no samples given at all???
        //let mut prev = 0;
        let mut samples = 0;

        for p in buf.chunks_mut(4) {
            if let Some(datum) = data.pop_front() {
                put_i32_be(p, datum);
                //prev = datum;
                samples += 1;
            } else {
                put_i32_be(p, 0);
            }
        }

        // *pre = prev; HACK TODO
        (samples, samples)
    }
}

// ====================================================

use crate::util::byteorder::ByteOrder;
//use util::byteorder::Msb;
use crate::util::put::PutByteOrderedUnchecked;

pub struct Int32Encoder2<B: ByteOrder> {
    pub _byte_order: ::std::marker::PhantomData<B>
}

impl<B: ByteOrder> Encode<i32> for Int32Encoder2<B> {
    fn capacity(&self, space: usize) -> usize {
        space / 4
    }

    fn frame_size(&self) -> usize {
        4
    }

    fn encode(&self, buf: &mut [u8], _pre: &mut Option<i32>, data: &mut VecDeque<i32>) -> (usize, usize) {
        use crate::util::bin::put_i32_be;
        assert!(buf.len() > 4);

        // bail out if no samples given at all???
        let mut samples = 0;

        for p in buf.chunks_mut(4) {
            if let Some(datum) = data.pop_front() {
                unsafe {
                    datum.put_unchecked::<B>(p, 0);
                }
                samples += 1;
            } else {
                put_i32_be(p, 0);   // get rid of this?? just memfill? or do nothing?
            }
        }

        (samples, samples)
    }
}



// ==============================================
use super::Decode;
pub struct Int32Decoder;

impl Decode for Int32Decoder {
    fn decode(&self, buf: &[u8], _pre: &mut i32, data: &mut Vec<i32>, max_samples: usize) {
        use crate::util::bin::get_i32_be;

        data.clear();
        for (samples, chunk) in buf.chunks(4).enumerate() {
            if samples >= max_samples { break }
            let datum = get_i32_be(chunk, 0);
            data.push(datum);
        }
    }
}
