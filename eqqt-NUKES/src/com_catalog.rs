//! ANSS Comprehensive Earthquake Catalog (ComCat) Support
//!
//! See <https://earthquake.usgs.gov/data/comcat/> for details.

use chrono::{DateTime, Utc};
use serde::Deserialize;

use std::fs::File;
use std::error::Error;
use std::ffi::OsString;


#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct EventRecord {
    /// The origin time of the event.
    pub time: DateTime<Utc>,
    /// The latitude of the event.
    pub latitude: f64,
    /// The longitude of the event.
    pub longitude: f64,
    /// The depth of the event in kilometers.
    pub depth: f64,
    /// The preferred magnitude for the event.
    pub mag: f64,
    /// The method or algorithm used to calculate the preferred magnitude for the event.
    /// Typical values: "Md", "Ml", "Ms", "Mw", "Me", "Mi", "Mb", "MLg".
    #[serde(rename = "magType")]
    pub mag_kind: String,
    /// The total number of seismic stations used to determine the event location.
    pub nst: Option<u32>,
    /// The largest azimuthal gap between azimuthally adjacent stations
    /// (in degrees).
    pub gap: Option<f64>,
    /// Horizontal distance from the epicenter to the nearest station
    /// (in degrees).
    pub dmin: Option<f64>,
    /// The root-mean-square (RMS) travel time residual, in sec, using
    /// all weights.
    pub rms: Option<f64>,
    /// The ID of a data contributor. Identifies the network considered
    /// to be the preferred source of information for this event.
    pub net: String,
    /// A unique identifier for the event. This is the current preferred
    /// id for the event, and may change over time.
    pub id: String,
    /// Time when the event was most recently updated.
    pub updated: DateTime<Utc>,
    /// Textual description of named geographic region near to the event.
    /// This may be a city name, or a Flinn-Engdahl Region name.
    pub place: String,
    /// Kind of seismic event. ("earthquake", "quarry", ...)
    #[serde(rename = "type")]
    pub kind: String,
    /// Uncertainty of reported location of the event in kilometers.
    pub horizontal_error: Option<f64>,
    /// Uncertainty of reported depth of the event in kilometers.
    pub depth_error: Option<f64>,
    /// Uncertainty of reported magnitude.
    pub mag_error: Option<f64>,
    /// The total number of seismic stations used to calculate the
    /// magnitude for this earthquake
    pub mag_nst: Option<u32>,
    /// Indicates whether the event has been reviewed by a human.
    /// Typical values: "automatic", "reviewed", "deleted"
    pub status: String,
    /// The network that originally authored the reported location of this event.
    pub location_source: String,
    /// Network that originally authored the reported magnitude for this event.
    pub mag_source: String
}

pub type Catalog = Vec<EventRecord>;

pub fn read_catalog(path: &OsString) -> Result<Catalog, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut rdr = csv::Reader::from_reader(file);

    let mut events = Vec::new();

    for result in rdr.deserialize() {
        let record: EventRecord = result?;
        //println!("{:?}", record);
        events.push(record);
    }
    println!("Event catalog: {path:?} -> {} events", events.len());
    Ok(events)
}
