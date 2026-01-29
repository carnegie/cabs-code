// Time zone offset
//
// Most Carnegie Broadband Seismograph station clocks were set to UTC, but
// there are a number of exceptions, where station clocks were set to local
// civil time instead - either on a permanent, per station basis, or
// temporarily due to operator error. Therefore, a tape's applicable time
// offset must be provided as meta-data for proper time code interpretation.
//
// A time offset is defined as "an amount of time subtracted from or added to
// Coordinated Universal Time (UTC) time to get the current civil time,
// whether it is standard time or daylight saving time (DST)" (Wikipedia).
// This means that to get from civil time back to UTC, one needs to *subtract*
// the time offset from the civil time.
//
// Note that time offset removal just represents a remapping of station time
// stamps into another time zone; it does not yet represent a station clock
// correction, as the resulting time stamps are still one-to-one tied to the
// raw station clock readings.

// Time offsets, one may encounter with this dataset:
// Peru (CUS, TRU)          -05:00 (no DST, except in 1986/87)
// Chile, continental (TCC) -04:00 (varying DST rules, in most years)
// Papua New Guinea (PMG)   +10:00 (no DST)
// Iceland (AKU)            +00:00 (no DST)
// Japan (KMU, MAT, SWU)    +09:00 (no DST)
// US, eastern (DTM)        -05:00 (DST rules all the time)

use serde::Deserialize;
use serde::Serialize;
use crate::time::Epoch;
use super::Clock;

/// Parsed content of a provided metadata file.
#[derive(Clone, Deserialize, Debug)]
pub struct Metadata {
    /// Tape specific metadata
    pub tape: Tape,
    /// Digitization specific metadata
    #[serde(alias = "config")]
    pub digitization: Digitization,
    /// A table of time decoding hints
    pub hint: Option<Vec<Hint>>,
    pub tear: Option<Vec<Tear>>
}

use std::path::Path;
use std::fs::File;
use std::io::Read;
use std::ffi::OsStr;


impl Metadata {
    pub fn load(file_name: &OsStr) -> std::io::Result<Metadata> {
        let mut input = String::new();
        let path = Path::new(file_name);
        let mut file = File::open(path)?;

        let _ = file.read_to_string(&mut input)?;
//                .unwrap_or_else(|err| panic!("Unable to read config file: {err}"));

        log::debug!("Configuration file read.");
        eprintln!("{input}");


        let run: Metadata = ::toml::from_str(&input).unwrap();
        log::debug!("Configuration file parsed.");
        Ok(run)
    }

    pub fn toml(&self) -> String {
        let mut s = "# CABS tape digitization metadata\n\n".to_owned();
        //s.push_str(&::toml::to_string(self).unwrap());
        s.push_str("# unimplemented...");
        s
    }
}


/// Metadata configuration
///
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Digitization {
    /// Playback head used. Used to populate location code.
    #[serde(alias = "head")]
    pub playback_head: String,
    /// Layout specification
    #[serde(alias = "layout")]
    pub channel_layout: String,
    /// Location of tape raw data
    #[serde(alias = "source")]
    pub raw_data: Option<String>
}


/// Tape description
///
/// This is tape-specific meta-data that cannot be derived from the tape's
/// content, but should be found written on its label.
#[derive(Clone, Deserialize, Debug)]
pub struct Tape {
    /// Catalog number
    #[serde(alias = "number")]
    pub catalog_number: u16,
    /// Station code
    #[serde(alias = "station")]
    pub station_code: String,
    /// Reel number
    #[serde(alias = "reel")]
    pub reel_number: u16,
    /// Clock configuration (hardware generation and signal shape parameters)
    pub clock: Clock,
    /// Epoch information (start year, start month, optional utc_offset)
    pub epoch: Epoch
}


/// Time decoding hint
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Hint {
    pub position: usize,
    pub day: Option<u16>,
    pub cycle: Option<Cycle>,
    pub hour: Option<u16>,
    pub minute: Option<u16>,
    pub prune: Option<u32>,
    pub discard: Option<bool>
}

/// Known tear
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Tear {
    pub position: usize,
}



#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[repr(u32)]
pub enum Cycle {
    AM = 0, PM = 1
}


// ===================


#[test]
pub fn tape() {
    let input = r#"
        # CABS tape digitization metadata

        [tape]
        catalog_number = 184
        station_code = "CUZ"
        reel_number = 41

        [tape.epoch]
        start_year = 1974
        start_month = 9
        time_zone_offset = 0

        [tape.clock.generation_2]
        signal_polarity_inverted = false

        [digitization]
        playback_head = "NG"
        channel_layout = "Standard_NG_16_Channels"
        raw_data = "CUZ/184_CUZ041_NG_20170710.tpc5"
    "#;
    let run: Metadata = ::toml::from_str(input).unwrap();
    assert_eq!(run.tape.catalog_number, 184);
    assert_eq!(run.tape.station_code, "CUZ");
    assert_eq!(run.tape.reel_number, 41); // FIXME
    assert_eq!(run.tape.epoch.start_year, 1974);
    assert_eq!(run.digitization.playback_head, "NG");
    assert_eq!(run.digitization.channel_layout, "Standard_NG_16_Channels");

    println!("{:#?}", run);

    println!("------------------------");
    print!("{}", run.toml());
    println!("------------------------");

}
