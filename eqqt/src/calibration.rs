//! Calibration events

use chrono::{DateTime, Utc};
use serde::Deserialize;

use std::fs::File;
use std::error::Error;
use std::ffi::OsString;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CalibrationEvent {
    /// The time (potentially just approximate) of the event.
    pub time: DateTime<Utc>
}

pub fn read_calibrations(path: &OsString) -> Result<Vec<CalibrationEvent>, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut rdr = csv::Reader::from_reader(file);

    let mut events = Vec::new();

    for parse_result in rdr.deserialize() {
        let event: CalibrationEvent = parse_result?;
        //println!("{:?}", record);
        events.push(event);
    }
    println!("Calibrations: {path:?} -> {} events", events.len());
    Ok(events)
}
