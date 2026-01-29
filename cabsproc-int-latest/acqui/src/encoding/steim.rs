//! Steim Encoders
//!
//! Currently only includes a Steim-2 encoder. Steim-1 support may be added back in later.


use super::Encode;
use std::collections::VecDeque;


/// Steim-2 Encoder.
///
/// This empty structure provides an `Encode` trait implementation for encoding time series
/// using the Steim-2 first-difference compression algorithm.
pub struct Steim2Encoder;


impl Encode<i32> for Steim2Encoder {
    fn capacity(&self, space: usize) -> usize {
        let frame_count = space / 64;
        (frame_count * 15 - 2) * 7
    }

    fn frame_size(&self) -> usize {
        64
    }

    fn encode(&self, buf: &mut [u8], pre: &mut Option<i32>, data: &mut VecDeque<i32>) -> (usize, usize) {
        // calculate available output space
        let max_frames = buf.len() / 64;
        assert!(max_frames > 0,
                "provided buffer too small to output a single sample");

        // setup data iterator, get first value as fic, or return (0, 0) if no data
        let mut peek = data.pop_front();
        if peek.is_none() {
            return (0, 0);
        }
        let fic = peek.unwrap();

        // setup lookahead buffer for difference values
        let mut d = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);

        // grab previous record's integration constant and setup first sample's difference value
        let mut last = 0;   // FIXME experimental, ugly!

        let mut prev = (*pre).unwrap_or(0);
        // value 0 will lead to d0 = fic   CORRECT
        // value fic will lead to d0 = 0   INCORRECT - BUT WAS USED AT ZACA.2015
        d.0 = get_next(&mut last, &mut prev, fic); // TODO
        //println!("{pre:?} -> {prev:04x} -> d0={}", d.0);

        // setup some counters
        let mut frame_count = 0;
        let mut samples = 0;
        let mut skip = 3;  // first frame special (later ones will start at 1)
        let mut test = 0u32;

        for frame in buf.chunks_mut(64) {
            if test == DONE {
                for p in frame.iter_mut() {
                    *p = 0x0u8;  // fill frame with zeros
                }
                continue;
            }

            // setup internal buffers
            let mut ctrl = 0u32;

            for p in frame.chunks_mut(4).skip(skip) {
                // plus start size...
                if test == DONE {
                    put_u32_be(p, 0);  // fill remainder of frame with zeros...
                    ctrl <<= 2;  // important!!
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.1 = get_next(&mut last, &mut prev, datum);
                    test = get_abs(d.0) | get_abs(d.1);
                } else {
                    test = DONE;
                    last = prev;
                }

                if peek.is_some() && test > 0x1fff_ffff {
                    println!("ALERT: {} {:x}", peek.unwrap(), d.1);
                    panic!("Unable to encode > 30 bits!!!");
                    // TODO better error handling? any workaround?
                    // perhaps, split packet?
                }

                if test > 0x3fff {
                    // encode 1 x 30 bits
                    // println!("1x30");
                    put_u32_be(p, 0x4000_0000u32 | (d.0 & 0x3fff_ffffu32));
                    ctrl <<= 2;
                    ctrl |= 2;
                    samples += 1;
                    d.0 = d.1;
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.2 = get_next(&mut last, &mut prev, datum);
                    test |= get_abs(d.2);
                } else {
                    test = DONE;
                    last=prev;
                }

                if test > 0x1ffu32 {
                    // encode 2 x 15 bits
                    // println!("2x15");
                    put_u32_be(p,
                               0x8000_0000u32 | (d.0 & 0x7fffu32) << 15 | (d.1 & 0x7fffu32));
                    ctrl <<= 2;
                    ctrl |= 2;
                    samples += 2;
                    d.0 = d.2;
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.3 = get_next(&mut last, &mut prev, datum);
                    test |= get_abs(d.3);
                } else {
                    test = DONE;
                    last = prev;
                }

                if test > 0x7fu32 {
                    // encode 3 x 10 bits
                    // println!("3x10");
                    put_u32_be(p,
                               0xc000_0000u32 | (d.0 & 0x3ffu32) << 20 | (d.1 & 0x3ffu32) << 10 |
                               (d.2 & 0x3ffu32));
                    ctrl <<= 2;
                    ctrl |= 2;
                    samples += 3;
                    d.0 = d.3;
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.4 = get_next(&mut last, &mut prev, datum);
                    test |= get_abs(d.4);
                } else {
                    test = DONE;
                    last = prev;
                }

                if test > 0x1fu32 {
                    // encode 4 x 8 bits
                    // println!("4x08");
                    put_u32_be(p,
                               (d.0 & 0xffu32) << 24 | (d.1 & 0xffu32) << 16 |
                               (d.2 & 0xffu32) << 8 |
                               (d.3 & 0xffu32));
                    ctrl <<= 2;
                    ctrl |= 1;
                    samples += 4;
                    d.0 = d.4;
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.5 = get_next(&mut last, &mut prev, datum);
                    test |= get_abs(d.5);
                } else {
                    test = DONE;
                    last = prev;
                }

                if test > 0xfu32 {
                    // encode 5 x 6 bits
                    // println!("5x06");
                    put_u32_be(p,
                               (d.0 & 0x3fu32) << 24 | (d.1 & 0x3fu32) << 18 | (d.2 & 0x3fu32) << 12 |
                               (d.3 & 0x3fu32) << 6 | (d.4 & 0x3fu32));
                    ctrl <<= 2;
                    ctrl |= 3;
                    samples += 5;
                    d.0 = d.5;
                    continue;
                }

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.6 = get_next(&mut last, &mut prev, datum);
                    test |= get_abs(d.6);
                } else {
                    test = DONE;
                    last = prev;
                }

                if test > 0x7u32 {
                    // encode 6 x 5 bits
                    // println!("6x05");
                    put_u32_be(p,
                               0x4000_0000u32 | (d.0 & 0x1fu32) << 25 | (d.1 & 0x1fu32) << 20 |
                               (d.2 & 0x1fu32) << 15 | (d.3 & 0x1fu32) << 10 |
                               (d.4 & 0x1fu32) << 5 | (d.5 & 0x1fu32));
                    ctrl <<= 2;
                    ctrl |= 3;
                    samples += 6;
                    d.0 = d.6;
                    continue;
                }

                // encode 7 x 4 bits
                // println!("7x04");
                put_u32_be(p,
                           0x8000_0000u32 | (d.0 & 0xfu32) << 24 | (d.1 & 0xfu32) << 20 |
                           (d.2 & 0xfu32) << 16 | (d.3 & 0xfu32) << 12 | (d.4 & 0xfu32) << 8 |
                           (d.5 & 0xfu32) << 4 | (d.6 & 0xfu32));
                ctrl <<= 2;
                ctrl |= 3;
                samples += 7;

                peek = data.pop_front();
                if let Some(datum) = peek {
                    d.0 = get_next(&mut last, &mut prev, datum);
                } else {
                    test = DONE;
                    last = prev;
                }
            }

            put_u32_be(frame, ctrl);
            skip = 1;
            frame_count += 1;
        }

        // with deque: at this point can push back peek, if there is any
        if let Some(datum) = peek {
            data.push_front(datum);
        }

        *pre = Some(last);      // YESSS !!!!
        put_i32_be(&mut buf[4..], fic);
        put_i32_be(&mut buf[8..], last);

        (samples, frame_count)
    }
}


// Internal helpers

use crate::util::bin::{put_u32_be, put_i32_be};

#[inline]
fn get_next(last: &mut i32, prev: &mut i32, next: i32) -> u32 {
    let d = (next - *prev) as u32;
    *last = *prev;
    *prev = next;
    d
}

#[inline]
fn get_abs(d: u32) -> u32 {
    d ^ (d as i32 >> 31) as u32
}

const DONE: u32 = !0u32;



// =========================================================================
// Steim1 decoder...

use super::Decode;
pub struct Steim1Decoder;

impl Decode for Steim1Decoder {
    fn decode(&self, buf: &[u8], pre: &mut i32, data: &mut Vec<i32>, max_samples: usize) {
        use crate::util::bin::{get_i32_be, get_u32_be};

        data.clear();
        if max_samples == 0 { return }
        data.reserve(max_samples);

        let mut samples = 0;
        let fic = get_i32_be(buf, 4);
        let ric = get_i32_be(buf, 8);
        let mut v = fic;

        let mut d0 = 0;

        'outer: for frame in buf.chunks(64) {
            let mut cond = get_u32_be(frame, 0);
            cond <<= 2;
            // TODO consistency tests on skippable values of cond?
            // also, pre-shift cond?
            for chunk in frame.chunks(4).skip(1) {

                macro_rules! put {
                    ($i:expr) => ({
                        // TODO OPT unsafe { *data.get_unchecked_mut(samples) = v; }
                        data.push(v);
                        samples += 1;
                        if samples >= max_samples { break 'outer }
                    })
                }

                macro_rules! get {
                   ($i:expr) => ({
                       v = v.wrapping_add($i as i32);
                       put!(v);
                   })
                }

                macro_rules! get_first {
                   ($i:expr) => ({
                       if samples > 0 {
                           get!($i);
                       } else {
                           d0 = $i as i32;
                           put!(v);
                       }
                   })
                }

                // somewhat surprised that this version is even working (sign extension?)
                let c = get_u32_be(chunk, 0);
                match cond >> 30 {
                    1 => {
                        get_first!((c >> 24) as i8);
                        get!((c >> 16 & 0xff) as i8);
                        get!((c >> 8 & 0xff) as i8);
                        get!((c & 0xff) as i8);
                    }
                    2 => {
                        get_first!((c >> 16) as i16);
                        get!((c & 0xffff)as i16);
                    }
                    3 => {
                        get_first!(c);
                    }
                    _ => {}
                }
                cond <<= 2;
            }
        }

        if *pre != 0 && *pre + d0 != fic {
            println!("WARNING: packet discontinuity detected.");
        }
        if ric != v {
            println!("WARNING: packet inconsistency detected.");
        }
        //println!("FIC: {}  RIC: {}  last_val: {}", fic, ric, v);

        // TODO OPT unsafe { data.set_len(samples); }

    }
}



// =========================================================================
// Steim2 decoder...

pub struct Steim2Decoder;

impl Decode for Steim2Decoder {
    fn decode(&self, buf: &[u8], pre: &mut i32, data: &mut Vec<i32>, max_samples: usize) {
        use crate::util::bin::{get_i32_be, get_u32_be};

        data.clear();
        if max_samples == 0 { return }
        data.reserve(max_samples);

        let mut samples = 0;
        let fic = get_i32_be(buf, 4);
        let ric = get_i32_be(buf, 8);
        //eprintln!("FIC: {} RIC: {}", fic, ric);
        let mut v = fic;

        let mut d0 = 0;

        'outer: for frame in buf.chunks(64) {
            let mut cond = get_u32_be(frame, 0);
            cond <<= 2;
            // TODO consistency tests on skippable values of cond?
            // also, pre-shift cond?
            for chunk in frame.chunks(4).skip(1) {

                macro_rules! put {
                    ($i:expr) => ({
                        // TODO OPT unsafe { *data.get_unchecked_mut(samples) = v; }
                        data.push(v);
                        samples += 1;
                        if samples >= max_samples { break 'outer }
                    })
                }

                macro_rules! get {
                   ($i:expr, $b:expr) => ({
                       v = v.wrapping_add(($i as i32) >> (32 - $b));
                       put!(v);
                   })
                }

                macro_rules! get_first {
                   ($i:expr, $b:expr) => ({
                       if samples > 0 {
                           get!($i, $b);
                       } else {
                           d0 = ($i as i32) >> (32 - $b);
                           put!(v);
                       }
                   })
                }


                // somewhat surprised that this version is even working (sign extension?)
                let c = get_u32_be(chunk, 0);
                match cond >> 30 {
                    1 => { // 4 x 8 bits (as in Steim1)
                        get_first!(c, 8);
                        get!(c << 8, 8);
                        get!(c << 16, 8);
                        get!(c << 24, 8);
                    }
                    2 => {
                        match c >> 30 {
                            1 => { // 1 x 30 bits
                                get_first!(c << 2, 30);
                            }
                            2 => { // 2 x 15 bits
                                get_first!(c << 2, 15);
                                get!(c << 17, 15);
                            }
                            3 => { // 3 x 10 bits
                                get_first!(c << 2, 10);
                                get!(c << 12, 10);
                                get!(c << 22, 10);
                            }
                            _ => {
                                //panic!(); // ??
                            }
                        }
                    }
                    3 => {
                        match c >> 30 {
                            0 => { // 5 x 6 bits
                                get_first!(c << 2, 6);
                                get!(c << 8, 6);
                                get!(c << 14, 6);
                                get!(c << 20, 6);
                                get!(c << 26, 6);
                            }
                            1 => { // 6 x 5 bits
                                get_first!(c << 2, 5);
                                get!(c << 7, 5);
                                get!(c << 12, 5);
                                get!(c << 17, 5);
                                get!(c << 22, 5);
                                get!(c << 27, 5);
                            }
                            2 => { // 7 x 4 bits
                                get_first!(c << 4, 4);
                                get!(c << 8, 4);
                                get!(c << 12, 4);
                                get!(c << 16, 4);
                                get!(c << 20, 4);
                                get!(c << 24, 4);
                                get!(c << 28, 4);
                            }
                            _ => {
                                //panic!(); // ??
                            }
                        }
                    }
                    _ => {}
                }
                cond <<= 2;
            }
        }

        if *pre != 0 && *pre + d0 != fic {
            println!("WARNING: packet discontinuity detected.");
        }
        if ric != v {
            println!("WARNING: packet inconsistency detected.");
        }
        //println!("FIC: {}  RIC: {}  last_val: {}", fic, ric, v);

        // TODO OPT unsafe { data.set_len(samples); }

    }
}
