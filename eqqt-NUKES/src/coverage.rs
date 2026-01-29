use serde::Deserialize;
use chrono::{DateTime, Utc};
use std::fs::File;
use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;



#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpanRecord {
    #[serde(rename = "span")]
    pub number: u16,
    #[serde(flatten)]
    pub span: Span
}



#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}


pub type Coverage = BTreeMap<Span, u16>;

pub fn read_coverage(path: &OsString) -> Result<Coverage, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut rdr = csv::Reader::from_reader(file);

    let mut coverage = BTreeMap::new();

    for result in rdr.deserialize() {
        let record: SpanRecord = result?;
        //println!("{:?}", record);
        coverage.insert(record.span, record.number);
    }
    Ok(coverage)
}

