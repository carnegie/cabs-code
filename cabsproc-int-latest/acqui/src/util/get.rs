#![allow(clippy::cast_ptr_alignment)]
#![allow(clippy::missing_safety_doc)]



#[inline]
fn get_chunk<T>(buf: &[u8], variable: &mut T, index: usize) {
    let size = std::mem::size_of::<T>();
    assert!(buf.len() >= index + size);
    let src = buf.as_ptr();
    let dst: *mut u8 = std::ptr::from_mut(variable).cast();
    unsafe {
        std::ptr::copy_nonoverlapping(src.add(index), dst, size);
    }
}





use super::ByteOrder;

pub trait GetUnchecked {
    unsafe fn get_unchecked(buf: &[u8], index: usize) -> Self;
}

impl GetUnchecked for u8 {
    unsafe fn get_unchecked(buf: &[u8], index: usize) -> u8 {
        debug_assert!(buf.len() > index, "buffer overrun");
        unsafe { *buf.get_unchecked(index) }
    }
}

impl GetUnchecked for i8 {
    unsafe fn get_unchecked(buf: &[u8], index: usize) -> i8 {
        debug_assert!(buf.len() > index, "buffer overrun");
        unsafe { *buf.get_unchecked(index) as i8 }
    }
}

// ----------------------------------------

pub trait Get {
    fn get(buf: &[u8], index: usize) -> Self;
}

impl Get for u8 {
    fn get(buf: &[u8], index: usize) -> u8 {
        assert!(buf.len() > index, "buffer overrun");
        unsafe {*buf.get_unchecked(index)}
    }
}

impl Get for i8 {
    fn get(buf: &[u8], index: usize) -> i8 {
        assert!(buf.len() > index, "buffer overrun");
        unsafe {*buf.get_unchecked(index) as i8}
    }
}


// ----------
pub trait GetByteOrderedUnchecked {
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> Self;
}

impl GetByteOrderedUnchecked for u16 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> u16 {
        let mut temp: u16 = 0;
        get_chunk(buf, &mut temp, index);
        B::u16_from_input(temp)
    }
}

impl GetByteOrderedUnchecked for i16 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> i16 {
        let mut temp: i16 = 0;
        get_chunk(buf, &mut temp, index);
        B::i16_from_input(temp)
    }
}

impl GetByteOrderedUnchecked for u32 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> u32 {
        let mut temp: u32 = 0;
        get_chunk(buf, &mut temp, index);
        B::u32_from_input(temp)
    }
}

impl GetByteOrderedUnchecked for i32 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> i32 {
        let mut temp: i32 = 0;
        get_chunk(buf, &mut temp, index);
        B::i32_from_input(temp)
    }
}
// -------

pub trait GetByteOrdered {
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> Self;
}


impl GetByteOrdered for u16 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> u16 {
        let mut temp: u16 = 0;
        get_chunk(buf, &mut temp, index);
        B::u16_from_input(temp)
    }
}

impl GetByteOrdered for i16 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> i16 {
        let mut temp: i16 = 0;
        get_chunk(buf, &mut temp, index);
        B::i16_from_input(temp)
    }
}

impl GetByteOrdered for u32 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> u32 {
        let mut temp: u32 = 0;
        get_chunk(buf, &mut temp, index);
        B::u32_from_input(temp)
    }
}

impl GetByteOrdered for i32 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> i32 {
        let mut temp: i32 = 0;
        get_chunk(buf, &mut temp, index);
        B::i32_from_input(temp)
    }
}


// ================ FIXME -> NEW STUFF =======================



pub trait BinDec {
    fn get_u16<B: ByteOrder>(&self, index: usize) -> u16;
}

impl BinDec for &[u8] {
    fn get_u16<B: ByteOrder>(&self, index: usize) -> u16 {
        assert!(self.len() > index + 1, "buffer overrun");
        unsafe {
            B::u16_from_input(*(self.as_ptr().add(index) as *const u16))
        }
    }
}



use super::DecError;
use std::ops::Range;
use std::str::FromStr;


pub trait TextDec<'a> {
    fn get_str(&self, range: Range<usize>) -> Result<&'a str, DecError>;
    fn get_u<T: FromStr>(&self, range: Range<usize>) -> Result<T, DecError>;
    fn get_opt<T: FromStr>(&self, range: Range<usize>) -> Result<Option<T>, DecError>;
}

impl<'a> TextDec<'a> for &'a [u8] {
    fn get_str(&self, range: Range<usize>) -> Result<&'a str, DecError> {
        let buf = &self[range.start .. range.end]; // FIXME may PANIC!
        if let Ok(s) = ::std::str::from_utf8(buf) {
            Ok(s.trim())
        } else {
            Err(DecError::NoMatch)
        }
    }

    // FIXME make this one even better!!!
    fn get_u<T: FromStr>(&self, range: Range<usize>) -> Result<T, DecError> {
        let hmm = self.get_str(range)?; // step 1
        let hmm = T::from_str(hmm);
        if hmm.is_ok() { return Ok(hmm.ok().unwrap()) }
        Err(DecError::NoMatch)
    }

    // FIXME make this one even better!!!
    fn get_opt<T: FromStr>(&self, range: Range<usize>) -> Result<Option<T>, DecError> {
        let hmm = self.get_str(range)?; // step 1
        if hmm.is_empty() { return Ok(None) }
        let hmm = T::from_str(hmm);
        if hmm.is_ok() { return Ok(Some(hmm.ok().unwrap())) }
        Err(DecError::NoMatch)
    }
}
