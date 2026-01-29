//! Station structures go here

use crate::fdsn::ChannelKey;
use crate::fdsn::StationKey;

use std::collections::BTreeMap;
use std::cell::RefCell;
use std::cell::Ref;
use std::rc::Rc;


pub struct StationConfig {
    pub dummy: usize // HACK
}

// --------------




pub struct Volume {
    stations: RefCell<BTreeMap<StationKey, Rc<VolumeStation>>>
}


impl Volume {
    pub fn new() -> Rc<Volume> {
        Rc::new(Volume {
            stations: RefCell::new(BTreeMap::new())
        })   // TODO: into() ?
    }

    // the following is MESSY
    pub fn stations(&self) -> Ref<'_, BTreeMap<StationKey, Rc<VolumeStation>>> {
        self.stations.borrow()
    }
}


impl VolumeStation {
    pub fn new(volume: Rc<Volume>, key: StationKey, config: StationConfig) -> Rc<VolumeStation> {
        let station = Rc::new(VolumeStation {
            volume, //.clone(),
            config,
            channels: RefCell::new(BTreeMap::new())
        });
        station.volume.stations.borrow_mut().insert(key, station.clone());
        // TODO error checking on duplicate entries?!?!
        station
    }
}



pub type Result<T> = ::std::result::Result<Rc<T>, &'static str>;


// ALT: (StationConfig could be also considered a builder here...)

pub trait AddStation {
    fn add_station(self, key: StationKey, cfg: StationConfig) -> Result<VolumeStation>;
}

impl AddStation for Rc<Volume> {
    fn add_station(self, _key: StationKey, cfg: StationConfig) -> Result<VolumeStation> {
        let station = Rc::new(VolumeStation {
            volume: self.clone(),
            config: cfg,
            channels: RefCell::new(BTreeMap::new())
        });

/*
        match self.stations.borrow_mut().entry(key) {
            Vacant(entry) => entry.insert(station.clone()),
            Occupied(entry) => Err("duplicate entry!!!"), // also return original???
        };
*/


  //      let mut entry = self.stations.borrow_mut().entry(key);
        //if map.get(key)
        //map.insert(key, station.clone());
        //self.stations.borrow_mut().insert(key, station.clone());
        // TODO error checking on duplicate entries?!?!
        Ok(station)
    }
}



impl StationConfig {
    pub fn reg(self, volume: Rc<Volume>, key: StationKey) -> Rc<VolumeStation> {
        let station = Rc::new(VolumeStation {
            volume: volume.clone(),
            config: self,
            channels: RefCell::new(BTreeMap::new())
        });
        volume.stations.borrow_mut().insert(key, station.clone());
        // TODO error checking on duplicate entries?!?!
        station
    }
}







pub struct VolumeStation {
    pub volume: Rc<Volume>,
    pub config: StationConfig,
    pub channels: RefCell<BTreeMap<ChannelKey, usize>>
}










/*

use util::rate::Rate;
use std::rc::Rc;


// ==================================================================
// File may get split here (config and index/binder?)
// ==================================================================


use std::collections::BTreeMap;

pub struct Volume {
	pub stations: BTreeMap<StationKey, Station>
}

impl Volume {
	pub fn new() -> Volume {
		Volume {
			stations: BTreeMap::new()
		}
	}

	pub fn add_station<'b>(&mut self, key: StationKey) -> &mut Station {
		self.stations.entry(key).or_insert_with(|| {
			Station::new()
		})
	}

	pub fn list(&self) {
		for (key, station) in self.stations.iter() {
			println!("  Station: {}.{}", key.net, key.stn);
			station.list();
		}
	}


    /// Attempt to apply any time corrections if necesary.
    /// TODO this whole part currently sucks!
    pub fn preproc(&mut self) {
        for (_, station) in self.stations.iter_mut() {
            for (stream_key, stream) in station.streams.iter_mut() {
            	//if let Some(rate) = stream_key.rate {
            	//	stream.build_segments(rate);
            	//}
            }
        }
    }
}

// ---------------------------------------------------------------

pub struct Station {
	pub streams: BTreeMap<ChannelKey, Stream>
}


// ====
pub struct StationBinder {
	pub configs: BTreeMap<Time, Option<StationConfig>>,
	pub channels: BTreeMap<ChannelKey, ChannelBinder>
}

pub struct StationConfig {
	pub byteorder: bool
}

pub struct ChannelBinder {
	pub configs: BTreeMap<Time, Option<ChannelConfig>>
}


// perhaps have something like ChannelBasics, referenced from MiniSEED?
// can be replaced by full channel config once known!
pub struct ChannelConfig {
	pub spec: ChannelSpec,   // most basic specification (rate, format, etc.)
}
type Format = i32;

pub struct ChannelSpec {
	pub rate: Option<Rate>,
	pub format: Option<Format>,
}



/*

pub struct ChannelSpec {
	pub rate: Option<Rate>,  // specified only for time-series channels
	pub format: Option<i32>, // B1000 format specification !
	pub byteorder: i32       // byteorder-information from actual data records
}


pub struct ChannelBasics {}
pub struct ChannelExt {}
*/

// Okay, when encountering new channel... need to look up station/channel stuff...
// Then confirm that non-key data elements (format/rate/byteorder and that's it)
// are consistent with what's on file... (and fixup if necessary?)
// Finally add record-data to index.

// ====



impl Station {
	pub fn new() -> Station {
		Station {
			streams: BTreeMap::new()
		}
	}

	pub fn add_stream(&mut self, key: ChannelKey) -> &mut Stream {
		self.streams.entry(key).or_insert_with(|| {
			Stream::new()
		})
	}

	pub fn list(&self) {
		for (key, stream) in self.streams.iter() {
			print!("    Stream: {}.{}", key.loc, key.chn);
		    //if let Some(rate) = key.rate { print!(" ({})", rate); }
		    println!();
			stream.list();
		}
	}
}

// --------------------------------

use super::fragment::*;
use std::collections::BTreeSet;
use util::time::Time;
use meta::Origin;
use meta::Segment;

pub struct Stream {
	pub fragments: BTreeSet<Rc<Fragment>>,
    pub builder: Option<FragmentBuilder>,
    pub segments: BTreeMap<Time, Segment<Fragment>>,
}

impl Stream {
	pub fn new() -> Stream {
		Stream {
			fragments: Default::default(), builder: Default::default(),
			segments: Default::default()
		}
	}

	pub fn list(&self) {
		use meta::Serieslike;
		for f in self.fragments.iter() {
			println!("      {} ({})", f.start().iso8601(), f.samples());
		}
	}


	pub fn index(&mut self, rate: Rate, start: &Time, origin: &Origin, samples: u16) {
        if let Some(ref mut builder) = self.builder {
            if builder.push_block(*start, origin, samples, rate) {
                return
            }
        }
        self.finalize();
        self.builder = Some(FragmentBuilder::new(*start, origin, samples));
    }


    pub fn finalize(&mut self) {
        if let Some(builder) = self.builder.take() {
            self.fragments.insert(Rc::new(builder.build()));
        }
    }

    pub fn build_segments(&mut self, rate: Rate) {
        self.segments = Segment::build(rate, &self.fragments);
    }
}


// =============================================================

#[test]
fn test_binders() {
	let mut volume = Volume::new();
{
	let station_key = StationKey::new("XX", "OR052");
	let station = volume.add_station(station_key);
	let stream_key = ChannelKey::new("00", "BHZ", None);
	station.add_stream(stream_key);
}
	volume.list();
}

*/