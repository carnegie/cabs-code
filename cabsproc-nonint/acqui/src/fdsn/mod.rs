//! Metadata that is shared between the FDSN SEED format and other common formats.

mod code;
pub use self::code::{NetworkCode, StationCode, LocationCode, ChannelCode};

// Private helper function for validating and internalizing
// network/station/location/channel code components.
fn check_code(d: &mut [u8], s: &str) -> Result<(), &'static str> {
    let mut s = s.as_bytes().iter();  // may use some as_bytes trait?
    for d in d {
        if let Some(&s) = s.next() {
            if !s.is_ascii_uppercase() && !s.is_ascii_digit() {
                return Err("Invalid FDSN code")
            }
            *d = s;
        } else {
            return Ok(())
        }
    }
    if s.next().is_some() {
        return Err("Invalid FDSN code") // provided code too long for field
    } // iterator must be empty if we got here
    Ok(())
}


// Private helper function for extracting code components.
fn get_str(raw: &[u8]) -> &str {
// fast (?) way:
/*
    let mut len = 0;
    for &c in raw {
        if c == 0 { break }
        len += 1;
    }
    unsafe {
        ::std::str::from_utf8_unchecked(raw.get_unchecked(.. len))
    }
*/
// safe (?) way:

    // get first subslice of printable ASCII characters:
    let sub = raw.split(|&x| !(b' '..=b'~').contains(&x)).next().unwrap_or(b"");
    // safety: we just made sure that sub only contains ASCII characters, which are always valid unicode
    unsafe {
        ::std::str::from_utf8_unchecked(sub)
    }

/*
    let raw = raw.split(|&x| x == 0).next().unwrap();
    assert!(raw.is_ascii()); // only on debug? - or throw out if we do following line?
    ::std::str::from_utf8(raw).unwrap() // dangerous
*/
}


mod station;
mod channel;

pub use self::station::*;
pub use self::channel::*;


// Private helper function for validating and internalizing
// network/station/location/channel code components.
// NEW CONSTRAINT: MUST be left-aligned, space-padded ASCII string
fn check_code2(dst: & mut [u8], s: &[u8]) -> Result<(), &'static str> {
    let mut s = s.iter();  // may use some as_bytes trait?
    let mut end = false;
    for d in dst {
        if let Some(&s) = s.next() {
            if !end {
                if s == b' ' {
                    end = true;
                } else if !s.is_ascii_uppercase() && !s.is_ascii_digit() {
                    return Err("Invalid FDSN code")
                } else {
                    *d = s;
                }
            } else if s != b' ' {
                return Err("Invalid FDSN code")
            }
        } else {
            return Ok(())
        }
    }
    if s.next().is_some() {
        return Err("Invalid FDSN code") // provided code too long for field
    } // iterator must be empty if we got here
    Ok(())
}
