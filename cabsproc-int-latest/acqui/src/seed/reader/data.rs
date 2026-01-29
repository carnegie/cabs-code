use super::ParseError;
use crate::encoding::Decode;
use crate::util::rate::Rate;
use crate::util::time::Time;

//use seed::meta::Code;
use crate::seed::meta::Format;
use super::bin::Endianess;
use super::error::Result;

use crate::util::{ByteOrder, Msb};


use crate::seed::meta::data::{B0100, B1000, B1001, BlktKind};

// --------------------------------------------------

// IDEA let parser compile a diagnosic (upon error, but also upon
// success for warnings). Have an Issues enum for all sorts of stuff
// that might cause an error or warning.

pub enum CodeDiag<'a> {
    /// [A-Z]
    UpperAlpha(&'a str),
    /// [A-Z][0-9]
    UpperAlphaNum(&'a str),
    /// [A-Z][0-9]_
    UpperAlphaNumWithUnderscore(&'a str),
    /// [A-Z][a-z][0-9]
    AlphaNum(&'a str),
    /// "UNLPS" (P being any ASCII punctuation including underscore)
    /// only format that may contain internal spaces
    GeneralText(&'a str),
    /// Contains any non-alphanumeric or non-ASCII characters
    /// or is improperly aligned
    Invalid(&'a [u8])
}


/// Strips leading and trailing spaces while normalizing any
/// internal whitespace to exactly one character.
// optional warnings (?): did not fit destination/did contain non-ascii input

pub fn norm_whitespace<'b>(input: &str, buf: &'b mut [u8]) -> &'b str {
    let mut space = false;
    let mut p = 0;
    for c in input.bytes() {
        if (b' '..=b'~').contains(&c) {
            if c == b' ' {
                space = true;
            } else {
                if space && p > 0 {
                    if p + 1 > buf.len() { break } // ???
                    buf[p] = b' ';
                    p += 1;
                }
                buf[p] = c;
                p += 1;
                if p > buf.len() { break }
                space = false;
            }
        }
    }
    ::std::str::from_utf8(&buf[.. p]).unwrap()
}

#[test]
fn norm_whitespace2() {
    let mut buf = vec![0u8; 40];
    assert_eq!(norm_whitespace(" ABC DEF   GH ", &mut buf), "ABC DEF GH");
    assert_eq!(norm_whitespace("0123 4567  ~", &mut buf), "0123 4567 ~");
}


// UpperAlphaNumWithUnderline [UN_]
// Used for response identifiers

// UpperAlpha [U]
// AlphaNum [ULN]
// UpperAlphaNum [UN]
// AsciiString [UNLPS]

pub struct HeaderDiagnostic<'a> {
    pub net_code: CodeDiag<'a>,
    pub stn_code: CodeDiag<'a>,
    pub start_time_ok: bool,
}


pub enum Issue {
    /// The SEED standard mandates all channel identifier components
    /// (network, station, location, and channel codes) to be composed
    /// of upper case ASCII letters and digits only. Yet some otherwise
    /// valid SEED files have been found that used lower case letters
    /// within these intentifier components. Most SEED readers will
    /// accept this, but not all. 
    LowerCaseInChannelCode,

    // the following may be part of time parser in particular

    /// A date/time with one or more fields wildly out-of-bounds
    /// was encountered. (Day number 366 and second number 60 are
    /// always allowed, even if a leapyear or leap second did not
    /// occur at that date.)
    InvalidTime,
    /// date/time fields may be out-of-bounds.
    SuspiciousTime,
    /// Two or three-digit year entry encountered.
    Y2KNonCompiantDate,

    /// A time stamp was encountered that lies beyond the end
    /// of the available leap second table.
    LeapSecondTableOutdated
}




// --------------------------------------------------

/*
/// Decoded SEED data header.
pub struct DecDataHead<'a> {
    pub quality: u8, // TODO Quality(!)

    // identifier codes
    pub net: &'a str,
    pub stn: &'a str,
    pub loc: &'a str,
    pub chn: &'a str,

    // start time and number of samples
    start: BTime,    // parsed!   (or RawTime or such...)

    // add field for endianess?

    pub samples: u16,   // count
    pub time_corr: i32,

    // sample rate?  (add decoded rate?!?!)
    pub rate_fact: i16,
    pub rate_mult: i16,

    // some more internal stuff:
    pub blkt_count: u8,
    pub blkt_start: u16,
    pub data_start: u16,

    // flags?
    pub activity_flags: u8,
    pub io_clock_flags: u8,
    pub quality_flags: u8,

    // Essential blockettes (parsed along with header)
    pub b0100: Option<B0100>,
    pub b1000: Option<B1000>,
    pub b1001: Option<B1001>,

    // Other blockettes (not parsed with header, but taken notice of)
    pub has_event_blkt: bool,
    pub has_calibration_blkt: bool,
    pub has_beam_blkt: bool,
    pub has_timing_blkt: bool,
    pub has_opaque_blkt: bool,
    pub has_unrecognized_blkt: bool
}
*/

// --------------------------------------------------

use crate::fdsn::{StationKey, ChannelKey};

/// Decoded SEED data header.
#[derive(Debug)]
pub struct DataHead {
    pub quality: u8, // TODO

    // channel identifier codes
    pub stn: StationKey,
    pub chn: ChannelKey,
//    pub net: Code,
//    pub stn: Code,
//    pub loc: Code,
//    pub chn: Code,

    // start time and number of samples
    start: BTime,    // parsed!

    // add field for endianess?

    pub samples: u16,   // count
    pub time_corr: i32,

    // sample rate?
    pub rate_fact: i16,
    pub rate_mult: i16,
    // some more internal stuff:
    pub blkt_count: u8,
    pub blkt_start: u16,
    pub data_start: u16,

    // flags?
    pub activity_flags: u8,
    pub io_clock_flags: u8,
    pub quality_flags: u8,

    // Essential blockettes (parsed along with header)
    pub b0100: Option<B0100>,
    pub b1000: Option<B1000>,
    pub b1001: Option<B1001>,

    // Other blockettes (not parsed with header, but taken notice of)
    pub has_event_blkt: bool,
    pub has_calibration_blkt: bool,
    pub has_beam_blkt: bool,
    pub has_timing_blkt: bool,
    pub has_opaque_blkt: bool,
    pub has_unrecognized_blkt: bool
}


impl DataHead {

    /*
If Sample rate factor > 0 and Sample rate Multiplier > 0,
Then nominal Sample rate = Sample rate factor X Sample rate multiplier
If Sample rate factor > 0 and Sample rate Multiplier < 0,
Then nominal Sample rate = -1 X Sample rate factor / Sample rate multiplier
If Sample rate factor < 0 and Sample rate Multiplier > 0,
Then nominal Sample rate = -1 X Sample rate multiplier / Sample rate factor
If Sample rate factor < 0 and Sample rate Multiplier < 0,
Then nominal Sample rate = 1/ (Sample rate factor X Sample rate multiplier)
*/
    // why previously private?

    #[allow(clippy::comparison_chain)]
    pub fn rate(&self) -> Option<Rate> {
        // from: rate_fact, rate_mult -> Rate?
        if self.rate_fact > 0 {
            if self.rate_mult > 0 {
                return Some(Rate::new(self.rate_fact as u32 * self.rate_mult as u32, 1))
            } else if self.rate_mult < 0 {
                return Some(Rate::new((-self.rate_fact) as u32, self.rate_mult as u32))
            }
        } else if self.rate_mult > 0 {
            return Some(Rate::new((-self.rate_mult) as u32, self.rate_fact as u32))
        } else if self.rate_mult < 0 {
            return Some(Rate::new(1, (-self.rate_fact) as u32 * (-self.rate_mult) as u32))
        }
        None
    }


    pub fn start(&self) -> Time {
        let s = &self.start;
        Time::from_ymd(u32::from(s.yr), 1, u32::from(s.od))
            .with_hms(s.hr, s.mn, s.sc)
            .with_us(u32::from(s.tc) * 100)
    }

/*
        pub fn dump(&self) {
        println!("Data record: {:06}", self.seq_no);
        println!("  Channel: {}.{}.{}.{}", self.station.net, self.station.stn, self.stream.loc, self.stream.chn);
        println!("  Start: {}", self.start.iso8601());
        println!("  Samples: {}", self.samples);
        if let Some(ref blkt) = self.b1000 { blkt.dump(); }
        if let Some(ref blkt) = self.b1001 { blkt.dump(); }
    }
*/
    /// Return a data decoder if available.
    pub fn decoder(&self) -> Option<&dyn Decode> {
        if let Some(ref b1000) = self.b1000 {
            //println!("FORMAT: {}", b1000.format.desc());
            return b1000.format.decoder()
        }
        None
    }

// -----------------------------

    fn add_b0100(&mut self, blkt: B0100) -> Result<()> {
        if let Some(ref old) = self.b0100 {
            if *old != blkt { return Err(ParseError::BlktCollision.into()) }
        }
        self.b0100 = Some(blkt);
        Ok(())
    }


    fn add_b1000(&mut self, blkt: B1000) -> Result<()> {
        if let Some(ref old) = self.b1000 {
            if *old != blkt { return Err(ParseError::BlktCollision.into()) }
        }
        self.b1000 = Some(blkt);
        Ok(())
    }

    fn add_b1001(&mut self, blkt: B1001) -> Result<()> {
        if let Some(ref old) = self.b1001 {
            if *old != blkt { return Err(ParseError::BlktCollision.into()) }
        }
        self.b1001 = Some(blkt);
        Ok(())
    }



    // Internal header consistency checks
    fn consistent(&self) -> bool {
        if !self.start.consistent() {
            return false
        }
        if self.samples == 0 {
            if self.data_start != 0 {
                return false
            } //?
        } else if self.data_start < 48 {
            return false
        }
        if self.blkt_count == 0 {
            if self.blkt_start != 0 {
                return false
            }
        } else if self.blkt_start < 48 {
            return false
        }
        // The following indicates with extremely high certainty an endianess issue:
        if self.blkt_start > 12287 || self.data_start > 12287 { return false }
        true
    }

    // Swap swappably header bytes
    fn swap_bytes(&mut self) {
        self.start.swap_bytes();
        self.samples = self.samples.swap_bytes();
        self.rate_fact = self.rate_fact.swap_bytes();
        self.rate_mult = self.rate_mult.swap_bytes();
        self.time_corr = self.time_corr.swap_bytes();
        self.data_start = self.data_start.swap_bytes();
        self.blkt_start = self.blkt_start.swap_bytes();
    }


    pub fn from_bytes(quality: u8, buf: &[u8]) -> Result<DataHead> {
        // For data records, continuation flag must not be set
        if buf[7] != b' ' { return Err(ParseError::HeadError.into()) }

        let mut head = DataHead {
            quality,

            stn: StationKey::from_bytes(&buf[18 .. 20], &buf[8 .. 13]).unwrap(), // FIXME
            chn: ChannelKey::from_bytes(&buf[13 .. 15], &buf[15 .. 18]).unwrap(), // FIXME

            start: unsafe { BTime::get_unchecked::<Msb>(buf, 20) },
            samples: u16::get::<Msb>(buf, 30),
            rate_fact: i16::get::<Msb>(buf, 32),
            rate_mult: i16::get::<Msb>(buf, 34),
            activity_flags: u8::get(buf, 36),
            io_clock_flags: u8::get(buf, 37),
            quality_flags: u8::get(buf, 38),
            blkt_count: u8::get(buf, 39),
            time_corr: i32::get::<Msb>(buf, 40),
            data_start: u16::get::<Msb>(buf, 44),
            blkt_start: u16::get::<Msb>(buf, 46),
            b0100: None,
            b1000: None,
            b1001: None,
            has_event_blkt: false,
            has_calibration_blkt: false,
            has_beam_blkt: false,
            has_timing_blkt: false,
            has_opaque_blkt: false,
            has_unrecognized_blkt: false
        };

        if !head.consistent() {
            head.swap_bytes();
            if !head.consistent() {
                return Err(ParseError::HeadError.into())
            }
        }

        // Scan blockettes?!
        let mut pos = head.blkt_start;
        while pos > 0 {
            let buf = &buf[pos as usize ..];
            let (kind, next) = unsafe {
                <(BlktKind, u16)>::get_unchecked::<Msb>(buf, 0)
            };
            let mut _len = kind.min_len();
            if kind == B2000 { _len += 42; unimplemented!(); } // FIXME
            // TODO now do what?
            // TODO only allow forward parsing? No infinite loop possibility...

            use self::BlktKind::*; // FIXME better to place elsewhere?
            match kind {
                B0100 => head.add_b0100(parse_b0100::<Msb>(buf)?)?,
                B0200 | B0201 | B0202 => head.has_event_blkt = true,
                B0300 | B0310 | B0320 | B0390 | B0395 => head.has_calibration_blkt = true,
                B0400 | B0405 => head.has_beam_blkt = true,
                B0500 => head.has_timing_blkt = true,
                B1000 => head.add_b1000(parse_b1000(buf)?)?,
                B1001 => head.add_b1001(parse_b1001(buf)?)?,
                B2000 => head.has_opaque_blkt = true,
                Unrecognized(_) => head.has_unrecognized_blkt = true
            }
            pos = next;
        }

        Ok(head)
    }
}



// ===========================================================================

pub struct Data<'a> {
    pub head: &'a DataHead,
    pub data: &'a Vec<i32>,  // or double? // or dependent on type?
}


impl<'a> Data<'a> {
    pub fn new(head: &'a DataHead, data: &'a mut Vec<i32>, buf: &[u8]) -> Option<Data<'a>> {
        data.clear();
        let samples = head.samples as usize; // return early if zero?

        let buf = &buf[head.data_start as usize ..];

        if let Some(decoder) = head.decoder() {

            let mut pre = 0i32; // TODO?
            decoder.decode(buf, &mut pre, data, samples); // TODO?

            return Some(Data {
                head,
                data
            })
        }
        None
    }
}



// ==========================================================================
// Get a 'code' string, which must be all alphanumeric uppercase ASCII,
// left-aligned, optionally padded with spaces only.
// FIXME currently unused, but still seems useful?!?! -> move to code!
pub fn get_code(buf: &[u8]) -> Result<&str> {
    use std::str;
    let mut done = false;
    let mut len = 0;
    for c in buf {
        if *c == b' ' {
            done = true;
        } else {
            if ((*c < b'0' || *c > b'9') && (*c < b'A' || *c > b'Z')) || done {
                return Err(ParseError::InvalidCode.into())
            }
            len += 1;
        }
    }
    Ok(unsafe { str::from_utf8_unchecked(&buf[.. len]) })
}
// ==========================================================================


use crate::util::get::Get;
use crate::util::get::GetByteOrdered;

// A private type, not to be exposed as part of SEED API.
#[derive(Debug)]
struct BTime {
    yr: u16, od: u16,
    hr: u8, mn: u8, sc: u8,
    tc: u16
}

use crate::util::get::GetUnchecked;
use crate::util::get::GetByteOrderedUnchecked;

impl GetByteOrderedUnchecked for BTime {
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> BTime {
        debug_assert!(buf.len() > index + 9, "buffer overrun");
        BTime {
            yr: u16::get_unchecked::<B>(buf, index),
            od: u16::get_unchecked::<B>(buf, index + 2),
            hr: u8::get_unchecked(buf, index + 4),
            mn: u8::get_unchecked(buf, index + 5),
            sc: u8::get_unchecked(buf, index + 6),
            // also get 7 -> filler?
            tc: u16::get_unchecked::<B>(buf, index + 8)
        }
    }
}


impl BTime {
    fn consistent(&self) -> bool {
        if self.yr > 9999 { return false }
        if self.od == 0 || self.od > 366 { return false }
        if self.hr > 23 || self.mn > 59 || self.sc > 60 { return false }
        if self.tc > 9999 { return false }
        true
    }

    // TODO add in a decent BTime to Time conversion...

    fn swap_bytes(&mut self) {
        self.yr = self.yr.swap_bytes();
        self.od = self.od.swap_bytes();
        self.tc = self.tc.swap_bytes();
    }
}


// ==================================================================



fn parse_b0100<B: ByteOrder>(_buf: &[u8]) -> Result<B0100> {
    let rate = B::u32_from_input(0); // FIXME placeholder code
    let rate = f64::from(rate);
    Ok(B0100 {
        rate
    })
}



fn parse_b1000(buf: &[u8]) -> Result<B1000> {
    let (format, endianess, rec_len) = {
        (u8::get(buf, 4), u8::get(buf, 5), u8::get(buf, 6))
    };
    // ignore byte 7 (reserved/padding)

    let endianess = match endianess {
        0 => Endianess::Lsb,
        1 => Endianess::Msb,
        _ => return Err(ParseError::BlktError.into())
    };

    if !(8..=16).contains(&rec_len) {
        return Err(ParseError::BlktError.into())
    }

    Ok(B1000 {
        format: Format::from_code(format),
        endianess,
        rec_len
    })
}


fn parse_b1001(buf: &[u8]) -> Result<B1001> {

    let (quality, us, frame_count) = {
        (u8::get(buf, 4), i8::get(buf, 5), u8::get(buf, 7))
    };
    // ignoring byte 6 (reserved/padding)

    // TODO improve following checks:
    if quality > 100 { // suspicious, but really disallowed?
        return Err(ParseError::BlktError.into())
    }
    if !(-50..=99).contains(&us) { // suspicious, but really disallowed?
        return Err(ParseError::BlktError.into())
    }
    //if frame_count as usize * 64 > rec_len { return None } // suspicious

    Ok(B1001 {
        quality,
        us,
        frame_count
    })
}


impl GetByteOrderedUnchecked for (BlktKind, u16) {
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> (BlktKind, u16) {
        debug_assert!(buf.len() > index + 3);
        let code = u16::get_unchecked::<B>(buf, index);
        let next = u16::get_unchecked::<B>(buf, index + 2);
        (BlktKind::from_code(code), next)
    }
}

/*
fn parse_blkt_head<B: ByteOrder>(buf: &[u8]) -> Result<(BlktKind, u16)> {

    let code = u16::get::<B>(buf, 0);
    let next = u16::get::<B>(buf, 2);

    let kind = BlktKind::from_code(code);
    Ok((kind, next))
}
*/