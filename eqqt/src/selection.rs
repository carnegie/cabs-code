use std::ffi::OsString;
use std::error::Error;

use super::Station;
use super::EventRecord;
use super::event_distance;


#[derive(Debug, Clone, Copy)]
pub enum Selection {
    Some,
    More,
    Most
}


impl Selection {
    pub fn from_code(code: &OsString) -> Result<Self, Box<dyn Error>> {
        let mut code = code.clone().into_string().map_err(|_| "invalid event selection code")?;
        code.make_ascii_uppercase();
        match code.as_str() {
            "SOME" => Ok(Self::Some),
            "MORE" => Ok(Self::More),
            "MOST" => Ok(Self::Most),
            _ => Err(format!("unrecognized event selection code '{code}'").into())
        }
    }


    // select catalog events based on magnitude and distance combination
    // TODO this could be amended to also return different phase selections
    pub fn filter_event(&self, station: &Station, event: &EventRecord) -> bool {
        let dist = event_distance(station, event);
        let mag = event.mag;

        match self {
            Self::Some => {
                (dist < 10.0 && mag >= 4.5) || (dist >= 30.0 && mag >= 6.5)
            },
            Self::More => {
                 (dist >= 10.0 && dist < 20.0 && mag >= 5.0)
                || (dist >= 20.0 && dist < 30.0 && mag >= 6.0) 
            },
            Self::Most => {
                dist < 10.0 && mag >= 4.0 ||
                dist >= 10.0 && dist < 20.0 && mag >= 4.5 ||
                dist >= 20.0 && dist < 50.0 && mag >= 4.8 ||
                dist >= 50.0 && mag >= 5.2
            }
        }
    }
}
