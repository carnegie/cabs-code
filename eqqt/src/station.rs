use std::ffi::OsString;
use std::error::Error;

#[derive(Debug)]
pub struct Station {
    pub code: &'static str,
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
}

const AKU: Station = Station {
    code: "AKU",
    name: "Akureyri",
    lat: 65.68596,
    lon: -18.09965
};

const CUZ: Station = Station {
    code: "CUZ",
    name: "Cuzco",
    lat: -13.563,
    lon: -71.877
};

const KMU: Station = Station {
    code: "KMU",
    name: "Kamikineusu",
    lat: 42.238,
    lon: 142.967
};

const MAT: Station = Station {
    code: "MAT",
    name: "Matsushiro",
    lat: 36.54267,
    lon: 138.207
};

const SWU: Station = Station {
    code: "SWU",
    name: "Sawauchi",
    lat: 39.49,
    lon: 140.79
};

const TCC: Station = Station {
    code: "TCC",
    name: "Toconce",
    lat: 22.275,
    lon: 68.172
};

impl Station {
    pub fn from_code(code: &OsString) -> Result<Self, Box<dyn Error>> {
        let mut code = code.clone().into_string().map_err(|_| "invalid station code")?;
        code.make_ascii_uppercase();
        match code.as_str() {
            "AKU" => Ok(AKU),
            "CUZ" => Ok(CUZ),
            "KMU" => Ok(KMU),
            "MAT" => Ok(MAT),
            "SWU" => Ok(SWU),
            "TCC" => Ok(TCC),
            _ => Err(format!("unrecognized station code '{code}'").into())
        }
    }
}

