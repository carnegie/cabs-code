// A fixed byte order.
pub trait ByteOrder : ::std::fmt::Debug + Copy + Clone + Sync {
    fn u16_from_input(input: u16) -> u16;
    fn u16_to_output(val: u16) -> u16;
    fn i16_from_input(input: i16) -> i16;
    fn u32_from_input(input: u32) -> u32;
    fn i32_from_input(input: i32) -> i32;

    fn u32_to_output(val: u32) -> u32;
    fn i32_to_output(val: i32) -> i32;
}

// --------

#[derive(Debug, Copy, Clone)]
pub struct Msb;


impl ByteOrder for Msb {
    #[inline]
    fn u16_from_input(input: u16) -> u16 {
        u16::from_be(input)
    }

    #[inline]
    fn u16_to_output(val: u16) -> u16 {
        u16::to_be(val)
    }

    #[inline]
    fn i16_from_input(input: i16) -> i16 {
        i16::from_be(input)
    }

    #[inline]
    fn u32_from_input(input: u32) -> u32 {
        u32::from_be(input)
    }

    #[inline]
    fn i32_from_input(input: i32) -> i32 {
        i32::from_be(input)
    }

    #[inline]
    fn u32_to_output(val: u32) -> u32 {
        u32::to_be(val)
    }

    #[inline]
    fn i32_to_output(val: i32) -> i32 {
        i32::to_be(val)
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Lsb;


impl ByteOrder for Lsb {
    #[inline]
    fn u16_from_input(input: u16) -> u16 {
        u16::from_le(input)
    }

    #[inline]
    fn u16_to_output(val: u16) -> u16 {
        u16::to_le(val)
    }

    #[inline]
    fn i16_from_input(input: i16) -> i16 {
        i16::from_le(input)
    }

    #[inline]
    fn u32_from_input(input: u32) -> u32 {
        u32::from_le(input)
    }

    #[inline]
    fn i32_from_input(input: i32) -> i32 {
        i32::from_le(input)
    }

    #[inline]
    fn u32_to_output(val: u32) -> u32 {
        u32::to_le(val)
    }

    #[inline]
    fn i32_to_output(val: i32) -> i32 {
        i32::to_le(val)
    }
}


#[cfg(test)]
mod tests {
    #[test]
    fn msblsb() {
        use super::ByteOrder;
        use super::Lsb;
        // passing the byteorder as a configurable parameter is not so easy!

        fn ahem<B: ByteOrder>(_bo: &B, val: i32) {
            println!("{}", B::i32_from_input(val));
        }

        let bo = Lsb;
        let a = 42i32;
        ahem(&bo, a);
        assert!(a == 42);
    }
}
