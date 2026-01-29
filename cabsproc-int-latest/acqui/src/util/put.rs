#![allow(clippy::cast_ptr_alignment)]
#![allow(clippy::missing_safety_doc)]

use super::ByteOrder;

pub trait PutUnchecked {
    unsafe fn put_unchecked(&self, buf: &mut [u8], index: usize);
}

impl PutUnchecked for u8 {
    unsafe fn put_unchecked(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index, "buffer overrun");
        unsafe { *buf.get_unchecked_mut(index) = *self; }
    }
}

impl PutUnchecked for i8 {
    unsafe fn put_unchecked(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index, "buffer overrun");
        unsafe { *buf.get_unchecked_mut(index) = *self as u8; }
    }
}

// ---

pub trait Put {
    fn put(&self, buf: &mut [u8], index: usize);
}

impl Put for u8 {
    fn put(&self, buf: &mut [u8], index: usize) {
        assert!(buf.len() > index, "buffer overrun");
        unsafe {
            *buf.get_unchecked_mut(index) = *self;
        }
    }
}

impl Put for i8 {
    fn put(&self, buf: &mut [u8], index: usize) {
        assert!(buf.len() > index, "buffer overrun");
        unsafe {
            *buf.get_unchecked_mut(index) = *self as u8;
        }
    }
}

// ---

#[test]
fn put() {
    use crate::util::byteorder::Msb;
    let buf = &mut [0u8; 4][..];
    let blah = -1i8;
    let val2 = 512u16;
    unsafe {
        42u8.put_unchecked(buf, 0);
        blah.put_unchecked(buf, 1);
        val2.put_unchecked::<Msb>(buf, 2);
    }
    println!("{:?}", buf);
}


// ----------------------------------------

// ----------------------------------------

pub trait PutByteOrderedUnchecked {
    unsafe fn put_unchecked<B: ByteOrder>(&self, buf: &mut [u8], index: usize);
}

impl PutByteOrderedUnchecked for u16 {
    #[inline]
    unsafe fn put_unchecked<B: ByteOrder>(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index + 1, "buffer overrun");
        let val = B::u16_to_output(*self);
        unsafe { *(buf.as_ptr().add(index) as *mut u16) = val; }
    }
}

impl PutByteOrderedUnchecked for i16 {
    #[inline]
    unsafe fn put_unchecked<B: ByteOrder>(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index + 1, "buffer overrun");
        let val = B::u16_to_output(*self as u16); // FIXME
        unsafe { *(buf.as_ptr().add(index) as *mut u16) = val; }
    }
}

impl PutByteOrderedUnchecked for u32 {
    #[inline]
    unsafe fn put_unchecked<B: ByteOrder>(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index + 3, "buffer overrun");
        let val = B::u32_to_output(*self);
        unsafe { *(buf.as_ptr().add(index) as *mut u32) = val; }
    }
}

impl PutByteOrderedUnchecked for i32 {
    #[inline]
    unsafe fn put_unchecked<B: ByteOrder>(&self, buf: &mut [u8], index: usize) {
        debug_assert!(buf.len() > index + 3, "buffer overrun");
        let val = B::u32_to_output(*self as u32); // FIXME
        unsafe { *(buf.as_ptr().add(index) as *mut u32) = val; }
    }
}



/*
impl GetByteOrderedUnchecked for u32 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> u32 {
        debug_assert!(buf.len() > index + 3, "buffer overrun");
        B::u32_from_input(*(buf.as_ptr().offset(index as isize) as *const u32))
    }
}

impl GetByteOrderedUnchecked for i32 {
    #[inline]
    unsafe fn get_unchecked<B: ByteOrder>(buf: &[u8], index: usize) -> i32 {
        debug_assert!(buf.len() > index + 3, "buffer overrun");
        B::i32_from_input(*(buf.as_ptr().offset(index as isize) as *const i32))
    }
}
// -------

pub trait GetByteOrdered {
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> Self;
}

impl GetByteOrdered for u16 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> u16 {
        assert!(buf.len() > index + 1, "buffer overrun");
        unsafe {
            B::u16_from_input(*(buf.as_ptr().offset(index as isize) as *const u16))
        }
    }
}

impl GetByteOrdered for i16 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> i16 {
        assert!(buf.len() > index + 1, "buffer overrun");
        unsafe {
            B::i16_from_input(*(buf.as_ptr().offset(index as isize) as *const i16))
        }
    }
}

impl GetByteOrdered for u32 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> u32 {
        assert!(buf.len() > index + 3, "buffer overrun");
        unsafe {
            B::u32_from_input(*(buf.as_ptr().offset(index as isize) as *const u32))
        }
    }
}

impl GetByteOrdered for i32 {
    #[inline]
    fn get<B: ByteOrder>(buf: &[u8], index: usize) -> i32 {
        assert!(buf.len() > index + 3, "buffer overrun");
        unsafe {
            B::i32_from_input(*(buf.as_ptr().offset(index as isize) as *const i32))
        }
    }
}
*/