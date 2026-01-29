use crate::seed::meta2::*;
use crate::fdsn::ChannelKey;
use std::rc::Rc;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;


// Should one put a Base above Volume ?? -- perhaps... later.
// the question is, whether the Base-entries should be generic?

/// SEED Volume database entry.
pub struct Volume {
    pub def: Rc<VolumeDef>,
    networks: RefCell<BTreeMap<NetworkId, Rc<Network>>>,
}


impl Volume {
    pub fn new(rec_len: usize) -> Rc<Volume> {
        let def = VolumeDef { rec_len };
        let volume = Volume { def: Rc::new(def), networks: Default::default() };
        Rc::new(volume)
    }
}

// ============================================================================================

pub struct Network {
    pub def: Rc<NetworkDef>,
    stations: RefCell<BTreeMap<StationId, Rc<Station>>>,  // certainly NOT public! (but ro to map can be made public)
}


impl Network {
    pub fn new(volume: &Rc<Volume>, id: NetworkId) -> Rc<Network> {
        let def = volume.def.clone();
        volume.networks.borrow_mut().entry(id.clone()).or_insert_with(|| {
            Rc::new(Network {
                def: Rc::new(NetworkDef {
                    id: id.clone(),
                    volume: def,
                }),
                stations: Default::default(),
            })
        }).clone()
    }
}

// ============================================================================================

pub struct Station {
    pub def: Rc<StationDef>,
    // TODO STREAM STUFF IN HERE
    data_streams: RefCell<BTreeMap<ChannelKey, Rc<DataStream>>>,
    log_streams: RefCell<BTreeMap<ChannelKey, Rc<LogStream>>>,
}


pub struct StationBuilder<'a> {
    network: &'a Network,
    def: StationDef,
}


impl<'a> StationBuilder<'a> {
    pub fn new(network: &'a Network, id: StationId) -> StationBuilder<'a> {
        StationBuilder {
            def: StationDef {
                id,
                network: network.def.clone(),
            },
            network,
        }
    }

    pub fn build(self) -> Option<Rc<Station>> {
        let id = self.def.id.clone();
        let def = self.def;

        let intern = |entry: Entry<StationId, Rc<Station>>| {
            match entry {
                Entry::Occupied(entry) => {
                    if *entry.get().def == def { Some(entry.get().clone()) } else { None }
                },
                Entry::Vacant(entry) => {
                    Some(entry.insert(Rc::new(Station {
                        def: Rc::new(def),
                        log_streams: Default::default(),
                        data_streams: Default::default()
                    })).clone())
                }
            }
        };
        intern(self.network.stations.borrow_mut().entry(id))
    }
}



// ============================================================================================

// TODO EXPERIMENTAL
pub enum StreamKind<'a> {
    Data(&'a DataStream),
    Log(&'a LogStream),
}
pub trait IsStream {
    fn kind(&self) -> StreamKind<'_>;
}


use crate::seed::stream::*;

pub struct LogStream {
    pub def: Rc<ChannelSpec>,
}

impl IsStream for LogStream { // TODO EXPERIMENTAL
    fn kind(&self) -> StreamKind<'_> {
        StreamKind::Log(self)
    }
}


pub struct DataStream {
    pub def: Rc<DataChannelSpec>,
}

impl IsStream for DataStream { // TODO EXPERIMENTAL
    fn kind(&self) -> StreamKind<'_> {
        StreamKind::Data(self)
    }
}


// ===

use crate::util::rate::Rate;
use crate::seed::meta::Format;

// -----

// TODO what to do with these tests: ?????????
//use seed::reclen;
//        // FIXME following will test and panic if invalid sublen !!
//        let len = reclen::is_valid_output_sublen(len, stn.def.network.volume.rec_len).unwrap();

pub struct StreamBuilder<'a> {
    def: ChannelSpec,
    station: &'a Station,
}


impl<'a> StreamBuilder<'a> {
    pub fn new(station: &'a Station, id: ChannelKey) -> StreamBuilder<'a> {
        StreamBuilder {
            def: ChannelSpec {
                station: station.def.clone(),
                id: id.clone(),
                rec_len: 12,
            },
            station,
        }
    }


    pub fn set_rec_len(mut self, rec_len: usize) -> StreamBuilder<'a> {
        self.def.rec_len = rec_len;
        self
    }


    pub fn build_data(self, rate: Rate, format: Format) -> Option<Rc<DataStream>> {
        let id = self.def.id.clone();
        let def = DataChannelSpec {
            stream: self.def,
            rate,
            format,
        };
        let intern = |entry: Entry<ChannelKey, Rc<DataStream>>| {
            match entry {
                Entry::Occupied(entry) => {
                    if *entry.get().def == def { Some(entry.get().clone()) } else { None }
                },
                Entry::Vacant(entry) => {
                    Some(entry.insert(Rc::new(DataStream {
                        def: Rc::new(def)
                    })).clone())
                }
            }
        };
        intern(self.station.data_streams.borrow_mut().entry(id))
    }


    pub fn build_log(self) -> Option<Rc<LogStream>> {
        let id = self.def.id.clone();
        let def = self.def;
        let intern = |entry: Entry<ChannelKey, Rc<LogStream>>| {
            match entry {
                Entry::Occupied(entry) => {
                    if *entry.get().def == def { Some(entry.get().clone()) } else { None }
                },
                Entry::Vacant(entry) => {
                    Some(entry.insert(Rc::new(LogStream {
                        def: Rc::new(def)
                    })).clone())
                }
            }
        };
        intern(self.station.log_streams.borrow_mut().entry(id))
    }
}
