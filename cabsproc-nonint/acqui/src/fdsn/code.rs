use std::fmt;


#[macro_export]
macro_rules! code_impl {
    ($t:ty) => (  // must be a constant!!!
        impl $t {
            /// Construct a code from bytes in a fixed length ASCII field.
            pub fn from_bytes(code: &[u8]) -> Result<$t, &'static str> {
                let mut new: $t = Default::default();
                super::check_code2(&mut new.0, code)?;
                Ok(new)
            }

            /// Returns the code as a string slice.
            pub fn code(&self) -> &str {
                super::get_str(&self.0)
            }
        }

        impl std::str::FromStr for $t {
            type Err = &'static str;
            fn from_str(code: &str) -> Result<Self, Self::Err> {
                let mut new: $t = Default::default();
                super::check_code(&mut new.0, code)?;
                Ok(new)
            }
        }

        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "\"{}\"", self.code())
            }
        }


        impl $crate::util::put::Put for $t {
            fn put(&self, buf: &mut [u8], index: usize) {
                assert!(buf.len() >= self.0.len(), "buffer overrun");
                let range = index .. index + self.0.len();
                //println!("[{:?}]", range);
                for (d, s) in (&mut buf[range]).iter_mut().zip(self.0.iter()) {
                    *d = if *s > 0 { *s } else { b' ' };
                }
            }
        }
    )
}


/// FDSN Network Code
///
/// Holds a network identification code comprised of up to two alphanumeric
/// ASCII characters.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct NetworkCode([u8; 2]);

code_impl!(NetworkCode);


/// FDSN Station Code
///
/// Holds a station identification code comprised of up to five uppercase
/// alphanumeric ASCII characters.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct StationCode([u8; 5]);

code_impl!(StationCode);


/// FDSN Location Code
///
/// Holds a location identification code comprised of up to two alphanumeric
/// ASCII characters. String slice parsing differs slightly from other FDSN codes
/// insofar as the special input strings `"-"` and `"--"` are accepted and
/// translated into the empty code `""`.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct LocationCode([u8; 2]);

code_impl!(LocationCode);


/// FDSN Channel Code
///
/// Holds a channel identification code comprised of up to three uppercase
/// alphanumeric ASCII characters.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct ChannelCode([u8; 3]);

code_impl!(ChannelCode);
