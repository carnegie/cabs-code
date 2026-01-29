//! Digitization meta-data

mod layout;
mod tape;

mod clock;
mod epoch;

pub use tape::Tape;
pub use tape::Hint;
pub use tape::Tear;
pub use layout::Layout;
pub use layout::Channel;
pub use clock::{Clock, MinuteMarkStyle};
pub use epoch::Epoch;
pub use tape::Digitization;

// ------------

use serde::Deserialize;

/// Parsed content of a provided metadata file.
#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "ConfigUnchecked")]
pub struct Config {
    /// Tape specific metadata
    pub tape: Tape,
    /// Digitization specific metadata
    pub digitization: Digitization,
    /// A table of time decoding hints
    pub hint: Option<Vec<Hint>>,
    pub tear: Option<Vec<Tear>>
}

#[derive(Deserialize)]
pub struct ConfigUnchecked {
    /// Tape specific metadata
    pub tape: Tape,
    /// Digitization specific metadata
    pub digitization: Digitization,
    /// A table of time decoding hints
    pub hint: Option<Vec<Hint>>,
    pub tear: Option<Vec<Tear>>
}

impl std::convert::TryFrom<ConfigUnchecked> for Config {
    type Error = &'static str;

    fn try_from(value: ConfigUnchecked) -> Result<Self, Self::Error> {
        Ok(Self {
            tape: value.tape,
            digitization: value.digitization,
            hint: value.hint,
            tear: value.tear
        })
    }
}




// ------------

use std::path::Path;
use std::fs::File;
use std::io::Read;
use std::ffi::OsStr;


impl Config {
    pub fn load(file_name: &OsStr) -> std::io::Result<Config> {
        let mut input = String::new();
        let path = Path::new(file_name);
        let mut file = File::open(path)?;

        let _ = file.read_to_string(&mut input)?;
//                .unwrap_or_else(|err| panic!("Unable to read config file: {err}"));

        log::debug!("Configuration file read:\n{input}");
//        eprintln!("{input}");


        let run: Config = ::toml::from_str(&input).unwrap();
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
    let run: Config = ::toml::from_str(input).unwrap();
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
