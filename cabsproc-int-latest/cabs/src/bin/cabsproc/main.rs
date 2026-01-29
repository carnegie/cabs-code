use pico_args::Arguments;
//use std::io::WriterPanicked;
use std::process;
use std::ffi::OsString;

use std::io;
use std::fs::File;

use flate2::read::MultiGzDecoder;
use std::io::BufReader;

use cabs::wtmseed;
mod run;
use run::Run;
use cabs::time::PickBuf;

use cabs::interpol;

use cabs::U16Reader;
use acqui::util::Lsb;
use cabs::Source;
use cabs::chunk::Chunk;

use cabs::time::SpanPicks;
use cabs::time::TapeTimescale;
use cabs::report;

fn decode_time_track<'a, 't>(run: &'a Run<'a>, timescale: &TapeTimescale<'t>, disable_bcd: bool) -> io::Result<SpanPicks<'t>> {
    const APPROX_EXPECTED_RATE: usize = 120; // ~120 Hz is quite typical
    // ~50 minutes appears to be minimum, 2h seems robust
    // About ~2h appears to be the minimum for robust results
    //const CHUNK_LEN: usize = 4 * 3600 * APPROX_EXPECTED_RATE; // ~4 hours
    //const CHUNK_LEN: usize = 2 * 3600 * APPROX_EXPECTED_RATE; // ~2 hours
    const CHUNK_LEN: usize = 18 * 3600 * APPROX_EXPECTED_RATE;

    log::info!("PASS 1: Decoding and indexing time signal.");

    //

    //let epoch = run.tape.epoch.clone();
    //let clock = &run.tape.clock;
    let inverted = run.tape.clock.signal_polarity_inverted();

    let time_channel = run.layout.time();
    let path = time_channel.input_path(&run.base_path);
    println!("PATH: {}", path.display());
    let reader = File::open(path)?;
    let reader = BufReader::new(MultiGzDecoder::new(reader));

    let input_len = reader.get_ref().get_ref().metadata().unwrap().len();
    println!("Input file length: {input_len}");

    //    let reader = BufReader::new(reader);

    let mut input = U16Reader::<_, Lsb>::new(reader, inverted);

    //

    let mut buf = PickBuf::new(timescale, run.hint.clone(), run.tears.clone());

    let mut log_input = File::create("input.log")?;
    buf.flank_picker.log_input = Some(&mut log_input);
    let mut flank_picks_log = File::create("flank_picks.log")?;
    buf.flank_picker.log_flank_picks(&mut flank_picks_log);
    let mut pulse_picks_log = File::create("pulse_picks.log")?;
    buf.pulse_picker.log_pulse_picks(&mut pulse_picks_log);
    let mut phase_log = File::create("phase.log")?; // incorporate into pulse picks??
    buf.pulse_picker.log_phase(&mut phase_log);

    let mut minute_picks_log = File::create("minute_picks.log")?;
    buf.minute_picker.log_minute_picks(&mut minute_picks_log);
    // Select whether to ignore BCD decoding for testing:
    buf.minute_picker.disable_bcd(disable_bcd);  // would need to feed in clock info here...?


    for block in 0.. {
        const OVERLAP: usize = 10 * 60 * 150; // ~ 10 minutes of overlap
        //const OVERLAP: usize = 2 * 60 * 150; // ~ 2 minutes of overlap

        log::info!("Processing block {block}: requesting {CHUNK_LEN} samples at position {}", input.offset());
        let offset = input.offset();

        if input.at_eof { break } // HACK

        let chunk = Chunk::new(input.offset(), input.request(CHUNK_LEN)?);

        //const POS: usize = 32616281; <- snippet where mismatches early on occurred
        if true {
//            const POS: usize = 689669242; // <- late example with only one-minute hour markers? 
//            if offset <= POS && offset + CHUNK_LEN > POS {
            if block == 93 {
                buf.set_log_status(Some((block - 1) * (CHUNK_LEN - OVERLAP)));
            } else {
                buf.set_log_status(None);
            }
        }

        //if block > 20 { break } // FIXME HACK debuggin gonly

        let to_consume = if chunk.samples.len() > OVERLAP {
            chunk.samples.len() - OVERLAP
        } else {
            chunk.samples.len()
        };
        if chunk.samples.is_empty() {
            break // reached EOF?! // TODO this necessary?
        }

        // FIXME experimental:
        buf.span_picker.set_end_position(offset + chunk.samples.len());


        { // for borrow checker on: input
            // is this garbage? think this is garbage... don't process if not a minimum # samples in chunk?
            if chunk.samples.len() < 10000 {
                break;
            }

            // Minimalist progress indicator (position is in samples, byte refers to file size)
            println!("  P1 Processing block {block}: at position: {} (byte: {})",
                chunk.position, chunk.position * 2);

            let flanks = buf.flank_picker.pick(&chunk);
            let mark_picks = buf.pulse_picker.pick(&flanks);
            let minute_picks = buf.minute_picker.pick(&mark_picks);
            buf.span_picker.append_minutes(&minute_picks);

                // Get number of samples in chunk that have been fitted, or entire chunk length
                /*if let Some(end_sample) = sp.end_position() {
                    let end_sample = end_sample - chunk.offset; // may need to fold into some method
                    if end_sample + OVERLAP > chunk.samples.len() {
                        to_consume = end_sample - OVERLAP;
                    }
                }*/
        }
        input.consume(to_consume);
    }

    buf.span_picker.prune_spans(5); // optional - throws out very short spans
    buf.span_picker.reduce_gaps(); // do this after prune, but before hints

    //buf.span_picker.apply_hints(false);
    //buf.span_picker.reduce_gaps(); // retry closing gaps after hint application

    // final hint application for pruning:
    buf.span_picker.apply_hints(true); // TODO this should not be necessary?!
    //buf.span_picker.apply_discard_hints();

/*    if let Some(ref mut log_spans) = log_spans {
//        let _ = buf.span_picker.list_spans(log_spans);
        let picks = buf.span_picker.picks();
        let _ = picks.list(log_spans);
    }
    println!("READ TIME COMPLETE");
*/
    let picks = buf.picks();
    Ok(picks)
}

// ================

//#[allow(unused)]
fn resample_and_convert(spans: &SpanPicks, run: &Run, subset: u16) -> io::Result<()> {
    use cabs::integrator::DcBlockParam;
    use cabs::input::U16Reader;

    const RATE: u32 = 100;

    log::info!("PASS 2: Resampling data.");

    for j in 0..16 {
        if subset & (1 << j) == 0 { continue }
        let i = j + 1;
        log::info!("Working on channel #{i}.");
        let channel = run.layout.channel(i);

        let inverted = run.layout.is_time(j) && run.tape.clock.signal_polarity_inverted();

        let path = channel.input_path(&run.base_path);
        log::info!("Attempting to convert: {}", path.display());

        let file = File::open(path)?;
        let reader = BufReader::new(MultiGzDecoder::new(file));
        let mut input = U16Reader::<_, Lsb>::new(reader, inverted);

        // HACK make configurable!
        let param = DcBlockParam::new(75., 1. / 2000.);  // cutoff at ~2000sec

        // let param = DcBlockParam::new(115., 1. / 2000.);  // cutoff at ~2000sec
        let mut integrated = param.build(&mut input);

        // TODO add a way to write only one or a few selected spans?
        for (seq_number, span) in spans.spans.iter().enumerate() {
            let minutes = span.minutes.as_slice();
            //let mut v = interpol::calc(minutes, &mut input, RATE);
            let mut v = interpol::calc(minutes, &mut integrated, RATE);
            if true { // switch off for debug dry run
                wtmseed::write(span, seq_number, run.tape, &channel, &mut v, RATE);
            }
        }

        println!("Done.");
    }
    Ok(())
}



// The actual main program
fn process(args: &Args) -> io::Result<()> {
    use cabs::config::{Layout, Config};

    // Read and parse metadata from parameter file
    let mut config = Config::load(&args.config)?;

    // Pretty-print parameter file if requested
    if args.print {
        print!("{}", config.toml());
        process::exit(0);
    }
    log::info!("Using configuration:\n{}", config.toml());

    // Modify start year if reqeusted via command line option
    // TODO: improve this section; this works, but is's rather 'hacky':
    log::debug!("start_year: {:?}", args.year_override);
    if let Some(start_year) = args.year_override {
        let orig = config.tape.epoch.start_year;
        let orig_leap = config.tape.epoch.is_leap_year();
        println!("Overriding start year: {orig} -> {start_year}");
        config.tape.epoch.start_year = start_year;
        if orig_leap != config.tape.epoch.is_leap_year() {
            eprintln!("Error: original start year {orig} has different leap year characteristic from attempted override {start_year}");
            process::exit(1);
        }
    }

    // Reader/Writer/Processor
    // Processor <- configurations like channel mapping (may hold writer)

    // Rearrange metadata subset required for processing
    let layout = Layout::lookup(&config.digitization.channel_layout).unwrap(); // TODO unwrap
    let run = Run::new(&config.tape, ".", layout, &config.hint, &config.tear);
    // TODO Run should not include Timescale.. but perhaps a channel mapping

    // ------- FIXME yuck!!!!
    let epoch = run.tape.epoch.clone();
    let clock = &run.tape.clock;
    //let timescale = TapeTimescale::new(clock, &epoch);

    TapeTimescale::use_new(clock, &epoch, |timescale| -> io::Result<()> {
        // Processing pass 1: Decode time track
        let spans = decode_time_track(&run, &timescale, args.disable_bcd)?;

        // This one's still TODO -- integrate into buf!
        let mut log_spans: Option<File> = Some(File::create("log_spans")?);
        if let Some(ref mut log_spans) = log_spans {
            let _ = spans.list(&timescale, log_spans);
        }

        // Report time decoding diagnostics:
        let mut out = File::create("rawspans.csv")?;
        report::list_csv_short(&spans.spans, &mut out, &timescale)?;
        let mut out = File::create("effective_rate.dat")?;
        report::list_rate(&spans.spans, &mut out, &timescale)?;

        // Processing pass 2: Resample and convert to miniSEED
        resample_and_convert(&spans, &run, args.subset)?;

        Ok(())
    })?;

    /*
    // Processing pass 1: Decode time track
    let spans = decode_time_track(&run, &timescale, args.disable_bcd)?;

    // This one's still TODO -- integrate into buf!
    let mut log_spans: Option<File> = Some(File::create("log_spans")?);
    if let Some(ref mut log_spans) = log_spans {
        let _ = spans.list(&timescale, log_spans);
    }

    // Report time decoding diagnostics:
    let mut out = File::create("rawspans.csv")?;
    report::list_csv_short(&spans.spans, &mut out, &timescale)?;
    let mut out = File::create("effective_rate.dat")?;
    report::list_rate(&spans.spans, &mut out, &timescale)?;

    // Processing pass 2: Resample and convert to miniSEED
    resample_and_convert(&spans, &run, args.subset)?;
    */

    Ok(())
}

// ========================================================

const HELP: &str = "\
cabsproc (CABS processor) is a tool to pre-processes raw data from digitized
Carnegie Analog Broadband Seismograph (CABS) tapes including timestamping,
resampling, time-integration, and conversion to miniSEED format.

USAGE:
  cabsproc [OPTIONS]
OPTIONS:
  -h, --help                    Prints help information
  -V, --version                 Prints version information

  -c, --config CONFIG           Selects a configuration file with tape metadata.
                                [default: config]
  -b, --bin BIN                 Sets a directory to .bin input files.
                                [default: .]
  -o, --output OUTPUT           Sets a directory for miniSEED output files.
                                [default: output]

  -s, --subset SUBSET           Selects a subset of channels to process.
                                Recognized values: all, time, none
                                [default: all]

  -d, --disable-bcd             Disable BCD decoding, even if BCD time stamps
                                are present; useful decoding robustness testing.

  -y, --year YEAR               Override start year of tape with given value.
                                Specified year must lie within the range 1900..2100 and must
                                match the leapyear/non-leapyear characteristis of whatever start
                                year is specified in the parameter file of the tape.

  -q, --quiet                   Disables warnings
  -p, --print                   Only print parsed metadata file
";


#[derive(Debug)]
struct Args {
    config: OsString,
    #[allow(dead_code)]
    bin: Option<OsString>,
    #[allow(dead_code)]
    output: Option<OsString>,
    subset: u16,
    disable_bcd: bool,
    #[allow(dead_code)]
    quiet: bool,
    print: bool,
    year_override: Option<u16>
}


fn collect_args() -> Result<Args, pico_args::Error> {

    fn parse_year(s: &str) -> Result<u16, String> {
        let year: u16 = s.parse().map_err(|_| format!("invalid year ({s})"))?;
        if !(1900..2100).contains(&year) {
            return Err(format!("invalid year ({s})"));
        }
        Ok(year)
    }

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
        config: input.opt_value_from_str(["-c", "--config"])?.unwrap_or("config".into()),
        bin: input.opt_value_from_str(["-b", "--bin"])?,
        output: input.opt_value_from_str(["-o", "--output"])?,
        subset: input.opt_value_from_fn(["-s", "--subset"], parse_subset)?.unwrap_or(0xffff),
        disable_bcd: input.contains(["-d", "--disbale-bcd"]),
        quiet: input.contains(["-q", "--quiet"]),
        print: input.contains(["-p", "--print"]),
        year_override: input.opt_value_from_fn(["-y", "--year"], parse_year)?
    })
}


fn parse_subset(s: &str) -> Result<u16, String> {
    let subset = match s {
        "all" => 0xffff,
        "time" => 0x0020,
        "none" => 0x0000,
        _ => return Err(format!("unrecognized subset value ({s})")),
    };
    Ok(subset)
}

// ------------------------------------


fn main() {
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    //const NAME: &str = env!("CARGO_PKG_NAME");
    //const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");
    //const AUTHOR: &str = env!("CARGO_PKG_AUTHORS");

    // Setup logger
    env_logger::init();

    log::info!("Starting cabsproc v{VERSION}");

    let args = match collect_args() {
        Ok(v) => v,
        Err(e) => {
            log::error!("Error: {e}.");
            process::exit(1);
        }
    };

    // Run the actual program:
    if let Err(why) = process(&args) {
        println!("Some error... {why}");
        ::std::process::exit(1)
    }
}


// =========================================
/*
/// A minimalist stderr logger for use with crate 'log'.
struct Logger;
impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::LevelFilter::Info
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let target = if record.target().is_empty() {
                record.module_path().unwrap_or_default()
            } else {
                record.target()
            };

            let line = record.line().unwrap_or(0);

            match record.level() {
                log::Level::Error => eprintln!("Error (in {}:{}): {}", target, line, record.args()),
                log::Level::Warn  => eprintln!("Warning (in {}:{}): {}", target, line, record.args()),
                log::Level::Info  => eprintln!("INFO: {}", record.args()),
                log::Level::Debug => eprintln!("Debug (in {}:{}): {}", target, line, record.args()),
                log::Level::Trace => eprintln!("Trace (in {}:{}): {}", target, line, record.args()),
            }
        }
    }

    fn flush(&self) {}
}*/
