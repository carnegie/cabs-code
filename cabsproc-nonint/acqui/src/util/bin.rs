#![allow(clippy::cast_ptr_alignment)]
#![allow(clippy::missing_safety_doc)]

/*
/// Strips leading and trailing whitespace. (actual spaces, not tabs?)
/// May or may not normalize internal whitespace??? -- keep separate
/// Stops copying if it encounters a zero byte -- all bytes thereafter must be zero as well.

/// Places a best-effort string into the provided buffer.
/// Return, whether the extraction ran into any problems or not.
///
/// Problems (severity): Definite Non-ASCII characters (<32 or >126)
/// out-of-order null bytes (if a null byte is detected, conversion stops, but remainder of
/// input field is still checked: all remaining bytes must be null as well)
/// Leading and trailing spaces are always allowed (and will always be silently stripped)
///
/// This extraction step only checks validity and range, does not perform any actual conversion.
/// Hence, there is no need to perform any copy, just mark byte range in input. Use this as first
/// step in parsing any text or text-numeric field.
pub fn mark_u8_array2<'a>(buf: &'a [u8], index: usize, size: usize) -> &'a [u8] {
    assert!(buf.len() >= index + size); // or just > ???
    let mut start = index;
    let mut stop = index;
    let mut zero = false;
    let mut content = false;
    for j in index..index + size {
        let c = buf[j]; // opt: use unsafe getter here?
        if c == 0 {
            // flag that we encountered a zero; everything following must be zero as well
            zero = true;
        } else if zero == true {
            // out of order zero detected -> inacceptable parse error!
            return &[];  // this possible?
        } else if c == 32 && !content {
            // trim leading spaces
            start += 1;
        } else if c > 32 && c < 128 {
            // add valid character to output
            content = true;
            stop = j;
        } else {
            // invalif character detected -> inacceptable parse error!
            return &[];  // this possible?
        }
    }
    &buf[start..stop]  // opt: may use unsafe?
}
*/

pub fn test_blank(buf: &[u8], index: usize, size: usize, val: u8) -> bool {
    for &c in &buf[index..index + size] {
        if c != val {
            return false;
        }
    }
    true
}


#[inline]
pub unsafe fn get_u8_unsafe(buf: &[u8], index: usize) -> u8 {
    unsafe { *buf.as_ptr().add(index) }
}

#[inline]
pub fn get_u8(buf: &[u8], index: usize) -> u8 {
    assert!(buf.len() > index);
    unsafe { get_u8_unsafe(buf, index) }
}

#[inline]
pub fn get_i8(buf: &[u8], index: usize) -> i8 {
    assert!(buf.len() > index);
    unsafe { get_u8_unsafe(buf, index) as i8 }
}

#[inline]
pub unsafe fn get_u16_be_unsafe(buf: &[u8], index: usize) -> u16 {
    unsafe { u16::from_be(*(buf.as_ptr().add(index) as *const u16)) }
}

#[inline]
pub fn get_u16_be(buf: &[u8], index: usize) -> u16 {
    assert!(buf.len() > index + 1);
    unsafe { get_u16_be_unsafe(buf, index) }
}

#[inline]
pub fn get_i16_be(buf: &[u8], index: usize) -> i16 {
    assert!(buf.len() > index + 1);
    unsafe { get_u16_be_unsafe(buf, index) as i16 }
}

#[inline]
pub unsafe fn get_u32_be_unsafe(buf: &[u8], index: usize) -> u32 {
    unsafe { u32::from_be(*(buf.as_ptr().add(index) as *const u32)) }
}

#[inline]
pub fn get_u32_be(buf: &[u8], index: usize) -> u32 {
    assert!(buf.len() > index + 3);
    unsafe { get_u32_be_unsafe(buf, index) }
}

#[inline]
pub fn get_i32_be(buf: &[u8], index: usize) -> i32 {
    assert!(buf.len() > index + 3);
    unsafe { get_u32_be_unsafe(buf, index) as i32 }
}


// using to_be ???     (as in byteorder, just perhaps a bit less awkward?!)
#[inline]
pub fn put_u16_be(buf: &mut [u8], val: u16) {
    // and perhaps, assert differently?
    assert!(buf.len() >= 2);
    unsafe {
        *buf.get_unchecked_mut(0) = (val >> 8) as u8;
        *buf.get_unchecked_mut(1) = (val & 0xff) as u8;
        //        let p = buf.as_mut_ptr();
        //        *p = 42;
        //        *p.add(1) = 5;
    }
    //    buf[0] = (val >> 8) as u8;
    //    buf[1] = (val & 0xff) as u8;
}

#[inline]
pub fn put_i16_be(buf: &mut [u8], val: i16) {
    put_u16_be(buf, val as u16);
}

#[inline]
pub fn put_u32_be(buf: &mut [u8], val: u32) {
    // and perhaps, assert differently?
    buf[0] = (val >> 24) as u8;
    buf[1] = (val >> 16 & 0xff) as u8;
    buf[2] = (val >> 8 & 0xff) as u8;
    buf[3] = (val & 0xff) as u8;
}

#[inline]
pub fn put_i32_be(buf: &mut [u8], val: i32) {
    put_u32_be(buf, val as u32);
}


// FOLLOWING: SHAMELESSLY COPIED FROM BYTEORDER AS LEARNING EXERCISE... FIXME!
use std::io::{self, Result};

pub trait WriteBytesExt: io::Write {
    /// Writes an unsigned 8 bit integer to the underlying writer.
    ///
    /// Note that since this writes a single byte, no byte order conversions
    /// are used. It is included for completeness.
    #[inline]
    fn write_u8(&mut self, n: u8) -> Result<()> {
        self.write_all(&[n])
    }

    // Writes a signed 8 bit integer to the underlying writer.
    //
    // Note that since this writes a single byte, no byte order conversions
    // are used. It is included for completeness.
    // #[inline]
    // fn write_i8(&mut self, n: i8) -> Result<()> {
    // write_all(self, &[n as u8])
    // }
    //
    /// Writes an unsigned 16 bit integer to the underlying writer.
    #[inline]
    fn write_u16_be(&mut self, n: u16) -> Result<()> {
        let mut buf = [0; 2];
        put_u16_be(&mut buf, n);
        self.write_all(&buf)
    }
}
