use super::volume::VolumeDef;
use super::volume::{NetworkId, NetworkDef};
use super::volume::{StationId, StationDef};

use std::rc::Rc;
use std::rc::Weak;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::error;
// ==========================

pub struct VolumeStore {
    pub def: VolumeDef,
    pub networks: RefCell<BTreeMap<NetworkId, Weak<NetworkStore>>>,
}


impl VolumeStore {
    pub fn new(def: VolumeDef) -> Rc<VolumeStore> {
        Rc::new(VolumeStore { def, networks: Default::default() })
    }
}


// --------------------------------------------------------------------------------------------

pub struct NetworkStore {
    pub def: NetworkDef,
    pub volume: Rc<VolumeStore>,
    pub stations: RefCell<BTreeMap<StationId, Weak<StationStore>>>,
}


impl NetworkStore {
    pub fn new(volume: &Rc<VolumeStore>, def: NetworkDef) -> Option<Rc<NetworkStore>> {
        let id = def.id.clone();
        let intern = |entry: Entry<NetworkId, Weak<NetworkStore>>| {
            match entry {
                Entry::Occupied(entry) => {
                    let v = entry.get().upgrade().expect("Internal index inconsistency!");
                    if v.def == def { Some(v) } else { None }
                },
                Entry::Vacant(entry) => {
                    let v = Rc::new(NetworkStore { def, volume: volume.clone(), stations: Default::default() });
                    entry.insert(Rc::downgrade(&v));
                    Some(v)
                }
            }
        };
        intern(volume.networks.borrow_mut().entry(id))
    }
}


impl Drop for NetworkStore {
    fn drop(&mut self) {
        self.volume.networks.borrow_mut().remove(&self.def.id);
    }
}


// --------------------------------------------------------------------------------------------

pub struct StationStore {
    pub def: StationDef,
    pub network: Rc<NetworkStore>,
}


impl StationStore {
    pub fn new(network: &Rc<NetworkStore>, def: StationDef) -> error::Result<Rc<StationStore>> {
        let id = def.id.clone();
        let intern = |entry: Entry<StationId, Weak<StationStore>>| {
            match entry {
                Entry::Occupied(entry) => {
                    let v = entry.get().upgrade().expect("Internal index inconsistency!");
                    if v.def == def { Ok(v) } else { Err(error::Error::StationCollision) }
                },
                Entry::Vacant(entry) => {
                    let v = Rc::new(StationStore { def, network: network.clone() });
                    entry.insert(Rc::downgrade(&v));
                    Ok(v)
                }
            }
        };
        intern(network.stations.borrow_mut().entry(id))
    }
}


impl Drop for StationStore {
    fn drop(&mut self) {
        self.network.stations.borrow_mut().remove(&self.def.id);
    }
}
