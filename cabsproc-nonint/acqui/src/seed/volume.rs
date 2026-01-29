use super::error;
use super::internal::VolumeStore;

use std::rc::Rc;
use std::fmt;

// --------------------------------------------------------------------------------------------



/// SEED Volume definition.
#[derive(PartialEq, Eq)]
pub struct VolumeDef {
    pub rec_len: usize,
}


/// Indexed SEED Volume.
pub struct Volume {
    store: Rc<VolumeStore>,
}


impl Volume {
    /// Create new SEED Volume in index.
    pub fn new(def: VolumeDef) -> Volume {
        Volume {
            store: VolumeStore::new(def)
        }
    }

    /// Returns volume definition.
    pub fn def(&self) -> &VolumeDef {
        &self.store.def
    }
}


// --------------------------------------------------------------------------------------------

use super::internal::NetworkStore;

/// SEED Network identifier.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NetworkId {
    pub net: String,
}


impl NetworkId {
    pub fn new<S>(net: S) -> NetworkId where S: Into<String> {
        NetworkId {
            net: net.into(),
        }
    }
}

impl fmt::Display for NetworkId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.net)
    }
}


/// SEED Network definition.
#[derive(PartialEq)]
pub struct NetworkDef {
    pub id: NetworkId,
}


/// Indexed SEED Network.
pub struct Network {
    store: Rc<NetworkStore>,
}


impl Network {
    /// Create new network index entry.
    pub fn new(volume: &Volume, def: NetworkDef) -> Network {
        let store = NetworkStore::new(&volume.store, def).unwrap(); // TODO Option !!
        Network { store }
    }

    /// Returns network definition.
    pub fn def(&self) -> &NetworkDef {
        &self.store.def
    }
}



// Same station could occur under different codes in multiple networks. This means
// that the station key should not be part of a station definition - it is a key!
// same might go for channel keys (perhaps...)
// Stream... Flow... Group...
// on Reftek, channels and streams are separate things - a stream would bundle
// different channels... it's a diamond pattern where the actual data channel is
// a group of stuff... Track Trace Flow
// bah
// StationChannel???


// --------------------------------------------------------------------------------------------

use super::internal::StationStore;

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

impl fmt::Display for StationId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.stn)
    }
}



#[derive(PartialEq, Eq)]
pub struct StationDef {
    pub id: StationId,
}


pub struct Station {
    store: Rc<StationStore>,
}


impl Station {
    pub fn new(network: &Network, def: StationDef) -> error::Result<Station> {
        let store = StationStore::new(&network.store, def)?;
        Ok(Station { store })
    }

    pub fn def(&self) -> &StationDef {
        &self.store.def
    }
}
