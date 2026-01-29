#![warn(clippy::pedantic)]

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::fs::File;
use std::process;
use std::io::Write;
type IoResult = std::io::Result<()>;

use chrono::{DateTime, Utc, Datelike, Timelike};
use chrono::SecondsFormat;

// EXPERIMENTAL:
mod util;

mod spherical;
mod com_catalog;
mod coverage;
mod calibration;
mod station;
mod selection;
use selection::Selection;

use station::Station;
use calibration::{CalibrationEvent, read_calibrations};
use com_catalog::{EventRecord, read_catalog, Catalog};
use coverage::{Span, read_coverage, Coverage};

use std::collections::Bound::{Included, Unbounded};

use chrono::TimeDelta;
use chrono::{NaiveDate, TimeZone};

// --------------------------------------

fn write_script_header(w: &mut dyn Write, s: &Station) -> IoResult {
    writeln!(w, "#! /bin/bash")?;
    writeln!(w)?;
    writeln!(w, "# Script for generating SAC files for station:")?;
    writeln!(w, "# {} ({})", s.code, s.name)?;
    // TODO: write more info for diagnostics? such as catalog used etc...
    writeln!(w)?;
    writeln!(w, "station=\"{}/{}\"", s.lat, s.lon)?;
    writeln!(w, "qmerge=\"$QMERGE\"")?;
    writeln!(w, "mseed2sac=\"$MSEED2SAC\"")?;
    writeln!(w, "mseed=\"../../output\"")?;
    writeln!(w)?;
    writeln!(w, "channels=(\"LLV\" \"SMV\" \"LMV\" \"SHV\" \"LHV\" \"TIM\" \"LHN\" \"SHN\" \"LMN\" \"SMN\" \"LLN\" \"LLE\" \"LME\" \"SME\" \"LHE\" \"SHE\")")?;
    writeln!(w)
}

fn write_script_footer(w: &mut dyn Write) -> IoResult {
    writeln!(w)?;
    writeln!(w, "phases=\"p,s,P,S,PcP,ScS,SKS,PKP\"")?;
    writeln!(w, "for file in *.*/\x2a.SAC; do")?;
    writeln!(w, "    (set -x; $TAUP setsac --evdpkm --ph $phases $file)")?;
    writeln!(w, "done")
}




// make shorthand description of catalog event type
fn describe_event(event: &EventRecord) -> &str {
    match event.kind.as_str() {
        "earthquake" => "earthquake",
        "nuclear explosion" | "explosion" => "explosion",
        _ => "other"
    }
}


// the "main loop" over all catalog and calibration events
fn make_script(station: &Station, coverage: &Coverage, catalog: &Catalog, calibrations: &Vec<CalibrationEvent>, selection: Selection) -> Result<(), Box<dyn Error>> {
    let mut script = util::create_executable("make_sac.sh")?;
    let mut events_csv = File::create("events.csv")?;

    write_script_header(&mut script, station)?;
    write_csv_header(&mut events_csv)?;
    for event in catalog {
        if !selection.filter_event(station, event) { continue }
        //if !search_overlap(&mut script, coverage, event) { continue }

        if let Some((span, number, interval)) = search_event_overlap(coverage, event) {
            write_script_event(&mut script, station, event, interval, span, number)?;
            write_eq_to_csv(&mut events_csv, event, station, number)?;
        }
    }

    for event in calibrations {
        if let Some((span, number, interval)) = search_calibration_overlap(coverage, event) {
            write_script_calibration(&mut script, station, event, interval, span, number)?;
            write_cal_to_csv(&mut events_csv, event, station, number)?;
        }
    }

    write_script_footer(&mut script)?;

    Ok(())
}


fn event_distance(station: &Station, event: &EventRecord) -> f64 {
    use spherical::{Coord, gc_dist};
    let station_coord = Coord { lat: station.lat, lon: station.lon };
    let event_coord = Coord { lat: event.latitude, lon: event.longitude };
    gc_dist(station_coord, event_coord)
}


fn write_csv_header(output: &mut dyn std::io::Write) -> Result<(), Box<dyn Error>> {
    writeln!(output, "type,time,latitude,longitude,magnitude,distance,span")?;
    Ok(())
}


fn write_eq_to_csv(output: &mut dyn std::io::Write, event: &EventRecord, station: &Station, number: u16) -> Result<(), Box<dyn Error>> {
    let kind = describe_event(event);

    let otime = event.time.to_rfc3339_opts(SecondsFormat::Millis, true);
    let mag = event.mag;
    let lat = event.latitude;
    let lon = event.longitude;
    let dist = event_distance(station, event);

    writeln!(output, "{kind:11},{otime},{lat:7.3},{lon:8.3},{mag:3.1},{dist:3.0},{number}")?;
    Ok(())
}


fn write_cal_to_csv(output: &mut dyn std::io::Write, event: &CalibrationEvent, _station: &Station, number: u16) -> Result<(), Box<dyn Error>> {
    let kind = "calibration";
    let otime = event.time.to_rfc3339_opts(SecondsFormat::Millis, true);
    writeln!(output, "{kind:11},{otime},,,,,{number}")?;
    Ok(())
}


// format time for argument passing into mseed2sac
fn format_event_time(event: &EventRecord) -> String {
    let yr = event.time.year();
    let od = event.time.ordinal();
    let hr = event.time.hour();
    let mn = event.time.minute();
    let sc = event.time.second();
    let ms = event.time.nanosecond() / 1_000_000;
    // '2006,123,15:27:08.7/-20.33/-174.03/65.5/Tonga'
    format!("{:04},{:03},{:02}:{:02}:{:02}.{:03}/{}/{}/{}/{}",
        yr, od, hr, mn, sc, ms,
        event.latitude, event.longitude, event.depth, event.place)
}


// helper to make a chrono utc datetime object from year and day number
fn utc_from_yo(year: i32, ordinal: u32) -> DateTime<Utc> {
    let date = NaiveDate::from_yo_opt(year, ordinal).unwrap();
    let datetime = date.and_hms_opt(0, 0, 0).unwrap();
    Utc.from_utc_datetime(&datetime)
}


/// Search the coverage for a span that contains the given event.
/// If successful, return a tuple containing the fitting span along with a span
/// that should be cut out from it.
fn search_event_overlap<'c>(coverage: &'c Coverage, event: &EventRecord) -> Option<(&'c Span, u16, Span)> {
    // select a 2h window starting 15min before origin time
    //let start = event.time - Duration::minutes(15);
    //let end = event.time + Duration::minutes(105);

    // select 1.5h window starting at origin time
    const LENGTH: i64 = 90;

    let start = event.time;
    let end = event.time + TimeDelta::try_minutes(LENGTH).unwrap();

    let interval = Span { start, end };

    let range = coverage.range((Unbounded, Included(&interval)));
    if let Some(candidate) = range.last() {
        if candidate.0.end >= start { return Some((candidate.0, *candidate.1, interval)) } // FIXME
    }
    None
}


/// Search the coverage for a span that contains the given event.
/// If successful, return a tuple containing the fitting span along with a span
/// that should be cut out from it.
fn search_calibration_overlap<'c>(coverage: &'c Coverage, event: &CalibrationEvent) -> Option<(&'c Span, u16, Span)> {
    // select a 2h window starting 15min before origin time
    //let start = event.time - Duration::minutes(15);
    //let end = event.time + Duration::minutes(105);

    // select 1.5h window starting at origin time
    //const LENGTH: i64 = 120;  // 2h for calibration events?!
    const LENGTH: i64 = 30;  // NUKES modification - make shorter

    let start = event.time;
    let end = event.time + TimeDelta::try_minutes(LENGTH).unwrap();

    let interval = Span { start, end };

    let range = coverage.range((Unbounded, Included(&interval)));
    //println!("{start} {range:?}");  // DEBUGGING

    if let Some(candidate) = range.last() {
        if candidate.0.end >= start { return Some((candidate.0, *candidate.1, interval)) }  // FIXME
    }
    None
}


/// Script generation for catalog events.
fn write_script_event(w: &mut dyn Write, station: &Station, event: &EventRecord, interval: Span, span: &Span, number: u16) -> IoResult {
    fn format_output_dirname(event: &EventRecord, number: u16) -> String {
        format!("{number:04}.{:04}-{:02}-{:02}.{:02}{:02}{:02}.m{:.1}",
            event.time.year(), event.time.month(), event.time.day(),
            event.time.hour(), event.time.minute(), event.time.second(),
            event.mag)
    }

    let (fs1, fs2) = file_start_times(interval, span.clone());

    let dir = format_output_dirname(event, number);
    let etime = format_event_time(event);
    let q_start = format_qtime(interval.start);
    let q_end = format_qtime(interval.end);

    writeln!(w, "echo \"Working on: {etime}\"")?;
    writeln!(w, "mkdir -p {dir}")?;
    writeln!(w, "( cd {dir}")?;

    // NEW loop over all channels
    writeln!(w, "for channel in ${{channels[@]}}; do")?;
    writeln!(w, "    file1=\"$mseed/{}\"", make_input_path(station.code, number, fs1))?;
    if let Some(fs2) = fs2 {
        writeln!(w, "    file2=\"$mseed/{}\"", make_input_path(station.code, number, fs2))?;
    }
    // test if this channel is there
    writeln!(w, "    if [ -f $file1 ]; then")?;
    write!(w, "        (set -x; $qmerge -T -r -f {q_start} -t {q_end} -o temp.mseed \"$file1\"")?;
    if fs2.is_some() {
        write!(w, " \"$file2\"")?;
    }
    writeln!(w, ")")?;
    writeln!(w, "        (set -x; $mseed2sac -k \"$station\" -E \"{etime}\" temp.mseed)")?;
    writeln!(w, "        rm temp.mseed")?;
    writeln!(w, "    fi")?;
    writeln!(w, "  done")?;
    writeln!(w, ")")?;
    writeln!(w)
}


/// Slightly simplified script generation for calibrations.
fn write_script_calibration(w: &mut dyn Write, station: &Station, event: &CalibrationEvent, interval: Span, span: &Span, number: u16) -> IoResult {
    fn format_output_dirname(event: &CalibrationEvent, number: u16) -> String {
        format!("{number:04}.{:04}-{:02}-{:02}.{:02}{:02}{:02}.calibration",
            event.time.year(), event.time.month(), event.time.day(),
            event.time.hour(), event.time.minute(), event.time.second())
    }

    let (fs1, fs2) = file_start_times(interval, span.clone());

    let dir = format_output_dirname(event, number);
    let q_start = format_qtime(interval.start);
    let q_end = format_qtime(interval.end);

    writeln!(w, "echo \"Working on: calibration\"")?;
    writeln!(w, "mkdir -p {dir}")?;
    writeln!(w, "( cd {dir}")?;

    // NEW loop over all channels
    writeln!(w, "for channel in ${{channels[@]}}; do")?;
    writeln!(w, "    file1=\"$mseed/{}\"", make_input_path(station.code, number, fs1))?;
    if let Some(fs2) = fs2 {
        writeln!(w, "    file2=\"$mseed/{}\"", make_input_path(station.code, number, fs2))?;
    }
    // test if this channel is there
    writeln!(w, "    if [ -f $file1 ]; then")?;
    write!(w, "        (set -x; $qmerge -T -r -f {q_start} -t {q_end} -o temp.mseed \"$file1\"")?;
    if fs2.is_some() {
        write!(w, " \"$file2\"")?;
    }
    writeln!(w, ")")?;
    writeln!(w, "        (set -x; $mseed2sac -k \"$station\" temp.mseed)")?;
    writeln!(w, "        rm temp.mseed")?;
    writeln!(w, "    fi")?;
    writeln!(w, "done")?;
    writeln!(w, ")")?;
    writeln!(w)
}


// NEW 2025-09-23
fn file_start_times(interval: Span, span: Span) -> (DateTime<Utc>, Option<DateTime<Utc>>) {
    // TODO stuff for MiniSEED input file name selection:
    let file_start = if span.start.ordinal() == interval.start.ordinal() {
        span.start
    } else {
        utc_from_yo(interval.start.year(), interval.start.ordinal())
    };

//    println!("AAAAA: {:?} {:?} {}", span.end, file_start, file_start.ordinal());
    let further_file_start = if interval.end.ordinal() != file_start.ordinal() {
        // end is on different day
        // todo: check that span actually ranges into here??? or is it already limited?
        Some(utc_from_yo(interval.end.year(), interval.end.ordinal()))
    } else {
        None
    };
    (file_start, further_file_start)
}


fn make_input_path(station: &str, number: u16, time: DateTime<Utc>) -> String {
    let (y, o, h, m) = (time.year(), time.ordinal(), time.hour(), time.minute());
    format!("span-{number:04}/{y:04}.{o:03}/{station}.$channel.{y:04}.{o:03}.{h:02}.{m:02}.mseed")
    // remaining wildcards are for station and channel
}

// helper: format datetime for argument passing into qmerge
fn format_qtime(time: DateTime<Utc>) -> String {
    format!("{:04},{:03},{:02}:{:02}:{:02}.{:03}", // yyyy,ddd,hh:mm:ss.ffff
        time.year(), time.ordinal(), time.hour(), time.minute(),
        time.second(), time.nanosecond() / 1_000_000)
}


// ==================================================================


const HELP: &str = "\
eqqt (Eartquake quality ?? TO BE RENAMED) is a tool to generate a shell script
that creates SAC files for known Earthquake and calibratione events to
aid quality control of MiniSEED volumes created from digitized
Carnegie Analog Broadband Seismograph (CABS) tapes.

Usage:
  eqqt [OPTIONS] STATION [COVERAGE]

Options:
  -h, --help                    Prints help information
  -V, --version                 Prints version information

  -e EVENTS                     Selects a seismic event (earthquakes, explosions, etc) catalog file

  -c CALIBRATION                Selects file with list of calibration times

  -s SELECTOR                   Select event filtering algorithm (some|more|most)

Station:
  The CABS station code (AKU|KMU|MAT|SWU|TCC)

Coverage:
  An input file listing time spans covered by data. Default \"rawspans.csv\"
";

#[derive(Debug)]
struct Args {
    station: OsString,
    spans: OsString,
    events: Option<OsString>,
    calibrations: Option<OsString>,
    selection: OsString
}


use pico_args::Arguments;

fn collect_args() -> Result<Args, pico_args::Error> {
    let mut input = Arguments::from_env();

    if input.contains(["-h", "--help"]) {
        print!("{HELP}");
        process::exit(0);
    }

    if input.contains(["-V", "--version"]) {
        println!("{}", env!("CARGO_PKG_VERSION"));
        process::exit(0);
    }

    Ok(Args {
        events: input.opt_value_from_str(["-e", "--events"])?,
        calibrations: input.opt_value_from_str(["-c", "--calibrations"])?,
        selection: input.opt_value_from_str(["-s", "--selection"])?.unwrap_or("some".into()),

        station: input.free_from_str()?,
        spans: input.opt_free_from_str()?.unwrap_or("rawspans.csv".into()),
    })
}


fn main() {
    //const VERSION: Option<&'static str> = option_env!("CARGO_PKG_VERSION");
    //const NAME: &'static str = env!("CARGO_PKG_NAME");
    //const DESCRIPTION: &'static str = env!("CARGO_PKG_DESCRIPTION");
    //const AUTHOR: &'static str = env!("CARGO_PKG_AUTHORS");
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    // Init logger...
    //log::info!("Starting eqqt v{VERSION}");
    println!("Starting eqqt v{VERSION}");

    let args = match collect_args() {
        Ok(v) => v,
        Err(e) => {
            //log::error!("Error: {}.", e);
            eprintln!("Error: {e}");
            process::exit(1);
        }
    };

    // Run the actual program:
    if let Err(why) = run(&args) {
        println!("Error: {why}");
        ::std::process::exit(1)
    }
}

// -----

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let station = Station::from_code(&args.station)?;
    let coverage = read_coverage(&args.spans)?;
    let catalog = if let Some(path) = &args.events {
        read_catalog(path)?
    } else {
        Vec::new()
    };
    let calibrations = if let Some(path) = &args.calibrations {
        read_calibrations(path)?
    } else {
        Vec::new()
    };
    let selection = Selection::from_code(&args.selection)?;
    println!("Selection: {selection:?} events selected");

    make_script(&station, &coverage, &catalog, &calibrations, selection)?;
    Ok(())
}
