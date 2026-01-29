use super::code::*;
use std::fmt;
use std::str::FromStr;


/// FDSN Channel Key.
///
/// Search key identifying a FDSN station's channel. This key only consists of
/// location and channel codes.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone, Debug)]
pub struct ChannelKey {
    pub loc_code: LocationCode,
    pub chn_code: ChannelCode
}


impl ChannelKey {
    pub fn new(loc_code: &str, chn_code: &str) -> Result<ChannelKey, &'static str> {
        Ok(ChannelKey {
            loc_code: LocationCode::from_str(loc_code)?,
            chn_code: ChannelCode::from_str(chn_code)?
        })
    }

    pub fn from_bytes(loc_code: &[u8], chn_code: &[u8]) -> Result<ChannelKey, &'static str> {
        Ok(ChannelKey {
            loc_code: LocationCode::from_bytes(loc_code)?,
            chn_code: ChannelCode::from_bytes(chn_code)?
        })
    }
}


pub trait HasChannelKey {
    fn loc_code(&self) -> &str;
    fn chn_code(&self) -> &str;
}


impl HasChannelKey for ChannelKey {
    #[inline]
    fn loc_code(&self) -> &str {
        self.loc_code.code()
    }

    #[inline]
    fn chn_code(&self) -> &str {
        self.chn_code.code()
    }
}


impl fmt::Display for ChannelKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.loc_code(), self.chn_code())
    }
}


#[test]
fn channel_key() {
    let chn = ChannelKey::new("00", "BHZ").unwrap();
    assert_eq!("00", chn.loc_code());
    assert_eq!("BHZ", chn.chn_code());
    assert_eq!("00:BHZ", format!("{}", chn));

    assert!(ChannelKey::new("000", "X").is_err());
    assert!(ChannelKey::new("", "XYZD").is_err());
    assert!(ChannelKey::new("", "Bhz").is_err());
}

// TODO
// May add stuff here to handle standard FDSN channel naming conventions.
// Or stuff for identifying possible multiplexed channel thingies?
