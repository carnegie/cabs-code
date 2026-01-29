use crate::util::rate::Rate;
use crate::util::time::Time;
use crate::meta::Fragmentlike;
use crate::meta::Serieslike;

use crate::meta::Source;

#[derive(Debug)]
pub struct FragmentBuilder {
    start: Time,
    samples: usize,
    source: Source,
    last_pos: u64,
    blocks: Vec<(u16, u16)>,
}

impl FragmentBuilder {
    pub fn new(start: Time, source: &Source, samples: u16) -> FragmentBuilder {
        let mut builder = FragmentBuilder {
            start,
            samples: samples as usize,
            source: source.clone(),
            last_pos: source.pos(),   // FIXME for what?
            blocks: Vec::new()
        };
        builder.blocks.push((0, samples));
        builder
    }

    pub fn push_block(&mut self, start: Time, source: &Source, samples: u16, rate: Rate) -> bool {

        use crate::util::duration::Duration;
        let end = Duration::from_samples(rate, self.samples).add_to_time(&self.start);

        if end != start { return false }

        assert_eq!(source.path(), self.source.path());
        let (offset, overflow) = source.pos().overflowing_sub(self.last_pos);
        if offset > 0xffffu64 || overflow {
            println!("WARNING: offset overflow occurred!");
            return false
        }
        let offset = offset as u16;  // FIXME handle overflow!
        self.blocks.push((offset, samples));
        self.samples += samples as usize;
        self.last_pos = source.pos();
        true
    }

    pub fn build(self) -> Fragment {
        Fragment {
            start: self.start,
            samples: self.samples,
            source: self.source,
            blocks: self.blocks.into_boxed_slice(),
        }
    }
}



/// A continuous time series segment.
///
/// Segments are continuous pieces of a time series that are recorded in consecutive
/// blocks of a single input file. Segments may be chained together to form longer `Section`s,
/// continuos time series that may span multiple input files.
/// A segment is defined by the stream it belongs to, a start time, and a number of samples,
/// which, together with the sample rate of the parent stream, defines its end time.
/// The start time specified in Segments is the uncorrected raw time found in the input file.
///
/// # Algorithm to build up Segments
///
/// For each newly inspected data block, find the last segment within same stream, that has
/// a start time earlier (not equal) than the new block.
/// Test if the found Fragment's end time (from srate, or cached) matches up with block's
/// start time.
/// If it matches: append block to segment by growing number of contained samples, and,
/// optionally, adding some indexing information.
/// If no previous segment was found, or if the end time does not match up with the block's start
/// time: Create a new Fragment starting with the given block, and insert it into the index.
/// Optional: within segments, may wish to record blocks as (offset, samples) and perhaps a crc?
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fragment {
    pub start: Time,
    pub samples: usize,
    pub source: Source,
    pub blocks: Box<[(u16, u16)]>
}


// FIXME crap ??
use std::borrow::Borrow;
impl Borrow<Time> for Fragment {
    fn borrow(&self) -> &Time {
        &self.start
    }
}



impl Serieslike for Fragment {
    fn start(&self) -> Time { self.start }
    fn samples(&self) -> usize { self.samples }

    fn get_data(&self, buf: &mut Vec<f64>, start: Time, samples: usize, rate: Rate) {
        use crate::util::duration::Difference;
        use std::cmp;

        if self.start() > start && buf.is_empty() { return }
        if buf.len() >= samples { return }

        let start_sample = if self.start() >= start {  // or check if data already in buf
            0
        } else {
            Difference::from_times(&self.start, &start).samples(rate)
        };

        if start_sample >= self.samples { return } // optimization..

        let mut source = SourceFileReader::open(self.source.path());
        let mut packet_buf = Vec::with_capacity(1000); // to hold packet data

        let mut block_start = 0;
        let mut block_pos = self.source.pos();
        for b in self.blocks.iter() {
            block_pos += u64::from(b.0);
            let block_end = block_start + b.1 as usize;

            if block_end >= start_sample {
                let skip = if block_start < start_sample { start_sample - block_start } else { 0 };

                source.get_data_block(&mut packet_buf, block_pos);
                assert_eq!(packet_buf.len(), b.1 as usize);

                let to_copy = cmp::min(packet_buf.len() - skip, samples - buf.len());
                let window = &packet_buf[skip .. skip + to_copy];
                //buf.extend(window.iter().cloned());

                buf.extend(window.iter().map(|x| f64::from(*x)));

                if buf.len() >= samples { break }
            }

            block_start = block_end;
        }
    }
}

impl Fragmentlike for Fragment {}


// =========================================== NEW SOURCE FILE HANDLING
use std::io::BufReader;
use std::fs::File;
use std::path::Path;


pub struct SourceFileReader {
    pub file: BufReader<File>
}

impl SourceFileReader {
    pub fn open<P: AsRef<Path>>(path: P) -> SourceFileReader {
        let display = path.as_ref().display();
        let file = match File::open(path.as_ref()) {
            Err(why) => panic!("Unable to open {}: {}", display, why),
            Ok(file) => BufReader::new(file),
        };

        SourceFileReader {
            file
        }
    }

    // SEED specific!
    pub fn get_data_block(&mut self, data: &mut Vec<i32>, offset: u64) {
        use crate::seed::reader::head::*;

        use std::io::SeekFrom;
        use std::io::{Seek, Read};
//        use reftek::head::PacketHeader;

        data.clear(); // necessary?

        // UGLY:
        self.file.seek(SeekFrom::Start(offset)).expect("READ ERROR");   // FIXME: error handling?

        let mut buf = [0u8; 512];   // FIXME make variable size!!! (reusable buffer?)
        if self.file.read(&mut buf).is_err() { panic!("READ ERROR"); }  // FIXME error handling (1024)

        // MAY NEED TO PRINT A HEXDUMP HERE OR SUCH...

        //println!("{:10} {}", offset, String::from_utf8_lossy(&buf[.. 2]));

        let head = RecHead::from_bytes(&buf[..]).unwrap(); // FIXME error handling

        if let RecKind::Data(ref head) = head.kind {
            // now decode it?!?
            let _ = super::data::Data::new(head, data, &buf[..]);
            // FIXME do something with return value?
        } // else error?
    }
}
