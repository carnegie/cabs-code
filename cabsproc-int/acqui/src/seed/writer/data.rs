#![allow(dead_code)]

use crate::util::time::Time;
use crate::util::rate::Rate;
use super::rate;
use crate::encoding::Encode;  // use this trait!

use crate::seed::meta::Quality;

use crate::seed::log::Event;

use std::cmp;
use std::collections::VecDeque;
use std::io::{self, Write};
use crate::util::bin::*;


#[derive(Debug)]
pub struct RecBuffer {
    buf: Box<[u8]>,
    temp: Box<[u8]>,
    no: usize,
}


impl RecBuffer {
    pub fn new(len: usize, ind: Quality, net: &str, stn: &str, loc: &str, chn: &str) -> RecBuffer {
        // optional: assert len?
        let buf = vec![0u8; 1 << len].into_boxed_slice();
        let mut temp = vec![0u8; 1 << len].into_boxed_slice();
        let _ = write!(&mut temp[6 ..], "{} {:5.5}{:2.2}{:3.3}{:2.2}", ind.code(), stn, loc, chn, net);

        temp[36] = 0; // changed back for POTREX 2;  // FIXME time correction applied (should be definable elsewhere)

        // Always include at least one (B1000) blockette.
        temp[39] = 1;                      // one blockette to start with
        put_u16_be(&mut temp[46..], 48);   // location of first blockette
        put_u16_be(&mut temp[48..], 1000); // B1000
                                          // default format code = 0 (ASCII)
        temp[53] = 1;                      // 1 = big endian (for now fixed)
        temp[54] = len as u8;              // record size exponent (YES, SET HERE)
        RecBuffer { buf, temp, no: 0 }
    }

    pub fn reset(&mut self) {
        self.no = 0;
    }

    pub fn space(&self) -> usize {
        self.buf.len() - 56
    }
}


/// SEED data record.
pub struct Rec<'a> {
    buf: &'a mut [u8],
    samples: usize,
}

impl<'a> Rec<'a> {
    /// Return record bytes, ready to write out.
    pub fn buf(&'a self) -> &'a [u8] { self.buf }

    /// Return number of samples in record.
    pub fn samples(&self) -> usize { self.samples }

    /// Set positive leap second activity flag.
    pub fn set_leap_flag(self) -> Rec<'a> {
        self.buf[36] |= 0x10;
        self
    }
}


/// Record builder.
pub struct RecBuilder<'a> {
    rec: Rec<'a>,
}

impl<'a> RecBuilder<'a> {
    /// Start building new record with specified start time inside `RecBuffer`.
    pub fn new(buf: &'a mut RecBuffer, start: &Time) -> RecBuilder<'a> {
        (*buf.buf).clone_from_slice(&buf.temp);

        buf.no += 1;
        let _ = write!(&mut buf.buf[..], "{:06}", cmp::min(buf.no, 999999));
        let _ = (&mut buf.buf[20 ..]).write_btime(start);

        RecBuilder {
            rec: Rec { buf: &mut buf.buf, samples: 0 }
        }
    }

    /// Set optional clock quality and clock correction information.
    ///
    /// This will affect the following MiniSEED header fields:
    /// - Clock correction field.
    /// - Clock is locked flag.
    /// - Clock is questionable flag.
    /// - If a B1001 is used: its timing quality field.
    pub fn set_clock_info(&mut self, dummy: u8) -> &mut RecBuilder<'a> {
        self.rec.buf[42] = dummy; // FIXME dangerous garbage!!
        self
    }


    /// Set the "clock locked" header flag.
    pub fn set_clock_locked(&mut self, flag: bool) -> &mut RecBuilder<'a> {
        let _ = flag;
        self
    }



    /// Build a LOG record.
    pub fn log_rec(mut self, data: &mut VecDeque<Event>) -> Rec<'a> {

        // The sample rate of LOG channels is undefined and should be set to zero. For maximum
        // compatibility, use rate factor 0 and multiplier 1 (emulating Quanterra LOG files).
        let (fact, mult) = (0, 1);
        put_i16_be(&mut self.rec.buf[32..], fact);
        put_i16_be(&mut self.rec.buf[34..], mult);


        let dstart = 56; // ???  // FIXME    NO NEED TO ALIGN DATA!!! NEED SIZE OF HEADER!
        {
            let buf = &mut self.rec.buf;
            let mut samples = 0;
            while let Some(front) = data.front() {
                let start = dstart + samples;
                let end = start + front.text.len();
                println!("{} {} {}", start, end, buf.len());
                if end > buf.len() {
                    break;
                }
                let buf = &mut buf[start..end];
                buf.clone_from_slice(&front.text);
                samples += front.text.len();

                data.pop_front();
            }

            for c in buf[dstart + samples..].iter_mut() {
                *c = 0;
            }

            put_u16_be(&mut buf[44..], dstart as u16);
            put_u16_be(&mut buf[30..], samples as u16);
            // self.buf[...] = frames;     // into blockette 1001
            let frames = samples;

            assert!(frames > 0); // TODO -- frames any meaning?
        //    println!("frames: {}", frames); // FIXME !!! -- how best to return? (USE SOME TRACKER?)
            // return buffer
            self.rec.samples = samples;
        }
        self.rec   // constructed record!
    }

    /// Convert general record builder into a time series data record builder.
    pub fn data_rec_builder(self, rate: Rate, code: u8, encoder: &'static dyn Encode<i32>) -> DataRecBuilder<'a> {

        let (fact, mult) = rate::rate_to_fact_mult(rate);
        put_i16_be(&mut self.rec.buf[32..], fact);
        put_i16_be(&mut self.rec.buf[34..], mult);
        self.rec.buf[52] = code;

        DataRecBuilder {
            builder: self,
            encoder,    // FIXME format MUST have an encoder?!?!
        }
    }
}

//////////////////

/// Time series data record builder.
pub struct DataRecBuilder<'a> {
    pub builder: RecBuilder<'a>,
    encoder: &'static dyn Encode<i32>,
}


impl<'a> DataRecBuilder<'a> {
    /// Build a time series data record.
    pub fn data_rec(mut self, data: &mut VecDeque<i32>, pre: &mut Option<i32>) -> Rec<'a> {
        self.builder.rec.samples = {
            let buf = &mut self.builder.rec.buf;
            let encoder = self.encoder;

            // let align = encoder.frame_sizeData(); FIXME
            let dstart = 64;  // FIXME

            let (samples, frames) = encoder.encode(&mut buf[dstart..], pre, data);

            put_u16_be(&mut buf[44..], dstart as u16);
            put_u16_be(&mut buf[30..], samples as u16);

            // self.buf[...] = frames;     // into blockette 1001
            assert!(frames > 0); // TODO
            samples
        };
        self.builder.rec
    }
}


// MiniSEED data record template.
//
// A lot of the setup work required for encoding MiniSEED data records can be optimized by
// doing it only once per channel. For example, many of a data record's fixed header fields
// tend to remain unchanged across all records belonging to a single channel. Also, for maximum
// compatibility, it is advisable to leave certain output configuration options, such as the
// selected encoding format, unchanged, once selected for a particular channel.
//
//
//
// Set bit 1 of the data record's activity flags: "time corrections applied"
// Set to true (default), this flag indicates that any time corrections reported in
// the data record headers have already been applied to the start times of the respective
// record; if set to false, any reported time corrections are mere suggestions, that
// have not yet been applied.
// pub fn set_clock_corrections_applied(&mut self, flag: bool) {
// let mut flags = 0u8;
// if flag { flags |= 0x2u8; }
// self.buf[36] = flags;
// }

// ////////////
//
// TODO merge this info somewhere else?
//
// An overview of all data blockettes:
//
// B0100 Sample Rate                    D  DataStream Level
// B0200 Generic Event Detection        D  Event
// B0201 Murdock Event Detection        D  Event
// B0202 (reserved)                     -  -
// B0300 Step Calibration               D  Cal
// B0310 Sine Calibration               D  Cal
// B0320 Pseudo-random Calibration      D  Cal
// B0390 Generic Calibration            D  Cal
// B0395 Calibration Abort              D  Cal
// B0400 Beam                           -  ?
// B0405 Beam Delay                     -  ?
// B0500 Timing                         T  Content
// B1000 Data Only SEED                 *  DataStream Level - Mandatory
// B1001 Data Extension                 D? DataStream Level
// B2000 Variable Length Opaque Data    O  Content
//
// The presence of 'DataStream Level' Blockettes should be selected once for each channel and then
// left unchanged, i.e. it should be set in `DRecTemplate`. The inclusion of B1000 is so
// important and standard, that it is made mandatory for all output files. The use of B1001
// and B100 on the other hand is optional.
//
// Some users, such as ..., consider B1001 dangerous, given that its clock quality field,
// fillable by a non-standardized percentage measure, may be misleading. However, if one
// requires a timestamp resolution of 1 µs as opposed to the SEED standard 100 µs, the B1001
// ... field is the way to go.
//
// B100 is only useful if the actual sampling rate of a data stream differs in a known way
// from its nominal value; in that special case, however, its presence may be invaluable.
//
//
//
// MiniSEED data record builder.
//
// This structure is used for building up a valid MiniSEED data record in a given output
// buffer. It it initialized with a `DRecTemplate` and a mutable `[u8]` buffer, the latter of
// which it takes ownership of for the duration of its, typically short, lifetime.
// pub struct DRecBuilder<'a> {
// buf: &'a mut [u8],
// encoder: &'a Encode,
// }
//
// impl<'a> DRecBuilder<'a> {
// pub fn new(buf: &'a mut [u8], temp: &DRecTemplate, mut n: usize, start: &Time)
//     -> DRecBuilder<'a> {
// assert!(buf.len() == temp.rec_len, "buffer size does not match with template");
// let mut builder = DRecBuilder {
// buf: buf,
// encoder: temp.encoder,
// };
// copy in template:
// (&mut builder.buf[..64]).clone_from_slice(&temp.buf);
// set some minimum mandatory fields
// if n > 999999 { n = 999999; }
// write!(&mut builder.buf[..], "{:06}", n).unwrap();
// (&mut builder.buf[20..]).write_btime(start).unwrap();
//
// builder
// }
//
// Optional settings that could be added later:
// set data start
// set data end
// other flags...
// calibration information?
// what about actual sampling (drift) rate? -- or should a reusable builder be used for this?
//

impl<W: io::Write + ?Sized> WriteBytesExt for W {}

pub trait WriteBinTimeExt: io::Write {
    fn write_btime(&mut self, t: &Time) -> io::Result<()> {
        use crate::util::time::FRACS_PER_SECOND;

        let (yr, od) = t.yo();
        let (hr, mn, sc) = t.hms();
        let usec = t.usec % FRACS_PER_SECOND;
        let ticks = (usec / (FRACS_PER_SECOND / 10000)) as u16;  // 1 tick = 100 us = 1/10_000 s

        self.write_u16_be(yr as u16).unwrap();
        self.write_u16_be(od as u16).unwrap();
        self.write_u8(hr).unwrap();
        self.write_u8(mn).unwrap();
        self.write_u8(sc).unwrap();
        self.write_u8(0u8).unwrap();
        self.write_u16_be(ticks).unwrap();
        Ok(())
        // self.write_all(&[n]).map_err(From::from)
    }
}
impl<W: io::Write + ?Sized> WriteBinTimeExt for W {}
