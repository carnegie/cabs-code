use std::rc::Rc;


/// SEED Volume definition.
#[derive(PartialEq, Eq)]
pub struct VolumeDef {
    pub rec_len: usize,
}

// ============================================================================================

/// SEED Network.

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NetworkId {
    pub net: String,
}

impl NetworkId {
    pub fn new<S: Into<String>>(net: S) -> NetworkId {
        NetworkId {
            net: net.into(),
        }
    }
}

use std::fmt;
impl fmt::Display for NetworkId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.net)
    }
}
// ----- Network Database functionality -----
#[derive(PartialEq, Eq)]
pub struct NetworkDef {
    pub volume: Rc<VolumeDef>,
    pub id: NetworkId,
}

// ============================================================================================

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StationId {
    pub stn: String,
}

impl StationId {
    pub fn new<S: Into<String>>(stn: S) -> StationId {
        StationId {
            stn: stn.into(),
        }
    }
}


// could call it a VolumeStation ?!
// and a StationChannel etc...

#[derive(PartialEq, Eq)]
pub struct StationDef {
    pub id: StationId,
    pub network: Rc<NetworkDef>,
}
