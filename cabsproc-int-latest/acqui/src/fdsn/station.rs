use super::code::*;
use std::fmt;
use std::str::FromStr;


/// FDSN Station Key.
///
/// Search key identifying a FDSN station. This key only consists of the FDSN
/// network and station codes.
#[derive(Default, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct StationKey {
    pub net_code: NetworkCode,
    pub stn_code: StationCode,
}


impl StationKey {
    pub fn new(net_code: &str, stn_code: &str) -> Result<StationKey, &'static str> {
        Ok(StationKey {
            net_code: NetworkCode::from_str(net_code)?,
            stn_code: StationCode::from_str(stn_code)?
        })
    }

    pub fn from_bytes(net_code: &[u8], stn_code: &[u8]) -> Result<StationKey, &'static str> {
        Ok(StationKey {
            net_code: NetworkCode::from_bytes(net_code)?,
            stn_code: StationCode::from_bytes(stn_code)?
        })
    }
}


pub trait HasStationKey {
    fn net_code(&self) -> &str;
    fn stn_code(&self) -> &str;
}


impl HasStationKey for StationKey {
    #[inline]
    fn net_code(&self) -> &str {
        self.net_code.code()
    }

    #[inline]
    fn stn_code(&self) -> &str {
        self.stn_code.code()
    }
}


impl fmt::Display for StationKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.net_code(), self.stn_code())
    }
}

impl fmt::Debug for StationKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.net_code(), self.stn_code())
    }
}



#[test]
fn station_key() {
    let stn = StationKey::new("BL", "A00").unwrap();
    println!("{:?} {:?}", stn.net_code(), stn.stn_code());
    println!("{}", stn);
    println!("{:#?}", stn);

    let stn = StationKey::from_bytes(b"BX", b"A00  ").unwrap();
    println!("{}", stn);
}
