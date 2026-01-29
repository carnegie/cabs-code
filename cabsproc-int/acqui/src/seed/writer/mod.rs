//! SEED writing functionality.

pub mod filename;     // REALLY??
mod data;             // private
mod rate;
pub mod format;
pub use self::format::WritableFormat;

use super::writer::filename::NamingConfig;  // only the trait
use super::writer::data::{RecBuffer, RecBuilder};

use std::fs::{File, create_dir_all};
use std::path::PathBuf;
use std::collections::VecDeque;
use super::stream::{ChannelSpec, DataChannelSpec};
use crate::util::time::{Time, FRACS_PER_SECOND};
use crate::util::duration::Duration;
use std::io::{self, Write};
use super::log::Event;

use crate::encoding::Encode;

use super::meta::Quality;

// ================
use std::rc::Rc;
use super::base::StreamBuilder;
use crate::util::rate::Rate;


pub struct OutDataStream {
    stream: Rc<DataChannelSpec>,          // the actual, meta-data stream
    quality: Quality,            // here? well, why not.
    encoder: &'static dyn Encode<i32>,
}


impl OutDataStream {
    pub fn from_builder(builder: StreamBuilder, quality: Quality, rate: Rate, format: &WritableFormat) -> OutDataStream {
        let stream = builder.build_data(rate, format.format()).unwrap();
        OutDataStream {
            stream: stream.def.clone(),   // only need definition, not actual stream ??
            quality,
            encoder: format.encoder(),
        }
    }
}

// =====

pub struct OutLogStream {
    stream: Rc<ChannelSpec>,          // the actual, meta-data stream
    quality: Quality,            // here? well, why not.
}

impl OutLogStream {
    pub fn from_builder(builder: StreamBuilder, quality: Quality) -> OutLogStream {
        let stream = builder.build_log().unwrap();
        OutLogStream {
            stream: stream.def.clone(),   // only need definition, not actual stream ??
            quality,
        }
    }
}

// =============================================================================================

struct SectionWriter<'a> {
    config: &'a dyn NamingConfig,
    file: Option<File>,
}


impl<'a> SectionWriter<'a> {
    fn new(config: &'a dyn NamingConfig) -> SectionWriter<'a> {
        SectionWriter {
            config,
            file: None,
        }
    }

    /// Create a new output file!
    fn make_file(&self, stream: &ChannelSpec, time: &Time) -> io::Result<Option<File>> {
        let mut path = PathBuf::from(self.config.dir_name(stream, time));
        create_dir_all(path.clone())?;
        path.push(self.config.file_name(stream, time));

        // NEW: check for file's presence? // have some sort of counter???

//        let file = File::create(path.clone())?;
        //let file = std::fs::OpenOptions::new().create(true).append(true).open(path.clone())?;
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(path.clone())?;
        

        // TODO store path/display for logging/error messages ??
        // TODO verbosity flag?
        println!("Created file: {}", path.display());
        Ok(Some(file))       // TODO does file need to be returned??
    }


    /// Write a buffer to the file... time is used for selecting the filename if a new
    /// file needs to be opened.
    fn write(&mut self, def: &ChannelSpec, time: &Time, buf: &[u8]) -> io::Result<()> {
        // need to return io result!
        if self.file.is_none() {
            self.file = self.make_file(def, time)?;
        }

        if let Some(ref mut file) = self.file {
            file.write_all(buf)?;  //&self.buf.temp.buf));
        }
        Ok(())
    }
}

// ========================================

pub struct DataSectionWriter<'a> {
    stream: &'a OutDataStream,
    writer: SectionWriter<'a>,
    data: VecDeque<i32>,
    start: Time,                // start time of continuous section
    samples: usize,             // samples in continuous section
    buf: RecBuffer,             // record buffer
    pre: Option<i32>,       // keep track of continuity..
}


use crate::fdsn::HasChannelKey;


impl<'a> DataSectionWriter<'a> {
    pub fn new(config: &'a dyn NamingConfig, stream: &'a OutDataStream, start: &Time) -> DataSectionWriter<'a> {

        let qual = stream.quality;
        let s = &stream.stream.stream;
        let len = s.rec_len;
        let net = &s.station.network.id.net;
        let stn = &s.station.id.stn;
        let loc = s.id.loc_code();
        let chn = &s.id.chn_code();
        let buf = RecBuffer::new(len, qual, net, stn, loc, chn);

        DataSectionWriter {
            stream,
            writer: SectionWriter::new(config),
            data: VecDeque::new(),
            start: *start,
            samples: 0,

            buf,
            pre: None,
        }
    }


    pub fn push(&mut self, data: &mut VecDeque<i32>) -> io::Result<()> {
        use crate::util::duration::samples_until_end_of_day;

        while !data.is_empty() {
            let time = Duration::from_samples(self.stream.stream.rate, self.samples)
                           .add_to_time(&self.start);
            // FIXME may panic?!
            let togo = samples_until_end_of_day(&time, self.stream.stream.rate) - self.data.len();
            // println!(">>>>>>> {}", togo);

            if togo <= data.len() {
                self.data.extend(data.drain(..togo));  // copy only togo elements
                self.dump(true)?;   // flushing write
                self.writer.file = None;   // done with this file - dropping will close it
                self.buf.reset();    // reset record counter
//                self.pre = None; // NEW reset pre on day boundaries
            } else {
                self.data.append(data);   // copy everything that's left
                self.dump(false)?;   // non-flushing write
            }
        }
        Ok(())
    }

    // NEW: allow intermediate flushing!
    pub fn flush(&mut self, reset: bool) -> io::Result<()> {
        self.dump(true)?;
        if reset {
            // reset D0 here:
            self.pre = None;     
        }
        Ok(())
    }


    #[inline]
    fn should_write(&self, flush: bool) -> bool {
        if flush {
            !self.data.is_empty()    // go ahead as long there is any data left!
        } else {
            self.data.len() > self.stream.encoder.capacity(self.buf.space())   // FIXME or >= ??
        }
    }


    fn dump(&mut self, flush: bool) -> io::Result<()> {
        while self.should_write(flush) {
            let time = Duration::from_samples(self.stream.stream.rate, self.samples)
                           .add_to_time(&self.start);

            let rate = self.stream.stream.rate;
            let encoder = self.stream.encoder;
            let code = self.stream.stream.format.code();

            let mut b = RecBuilder::new(&mut self.buf, &time);
            b.set_clock_info(0);
            let b = b.data_rec_builder(rate, code, encoder);
            let mut r = b.data_rec(&mut self.data, &mut self.pre);

            self.samples += r.samples();

            // FIXME THE FOLLOWING IS SUPER-MESSY !!
            let end = Duration::from_samples(rate, r.samples() - 1).add_to_time(&time);
            if end.usec >= 86400 * FRACS_PER_SECOND {
                r = r.set_leap_flag();
            }
            self.writer.write(&self.stream.stream.stream, &time, r.buf())?;
        }
        Ok(())
    }
}


impl Drop for DataSectionWriter<'_> {
    fn drop(&mut self) {
        self.dump(true).unwrap();      // in case there is still anything in buffer...
    }
}

// ========================================================================================

pub struct LogSectionWriter<'a> {
    stream: &'a OutLogStream,
    writer: SectionWriter<'a>,
    deque: VecDeque<Event>,
    buf: RecBuffer,             // record buffer
}


impl<'a> LogSectionWriter<'a> {
    pub fn new(config: &'a dyn NamingConfig, stream: &'a OutLogStream) -> LogSectionWriter<'a> {
        let qual = stream.quality;
        let s = &stream.stream;
        let len = s.rec_len;
        let net = &s.station.network.id.net;
        let stn = &s.station.id.stn;
        let loc = &s.id.loc_code();
        let chn = &s.id.chn_code();
        let buf = RecBuffer::new(len, qual, net, stn, loc, chn);

        LogSectionWriter {
            stream,
            writer: SectionWriter::new(config),
            deque: VecDeque::new(),
            buf,
        }
    }


    pub fn push(&mut self, time: Time, text: &[u8]) -> io::Result<()> {
        self.deque.push_back(Event::new(time, text));
        self.dump(false)   // non-flushing write ?
    }


    #[inline]
    fn should_write(&self, flush: bool) -> bool {
        if flush {
            !self.deque.is_empty()    // go ahead as long there is any data left!
        } else {
            false // FIXME
        }
    }


    fn dump(&mut self, flush: bool) -> io::Result<()> {
        while self.should_write(flush) {
            let time = self.deque.front().unwrap().time;

            let mut b = RecBuilder::new(&mut self.buf, &time);
            b.set_clock_info(0);
            let r = b.log_rec(&mut self.deque);

            self.writer.write(&self.stream.stream, &time, r.buf())?;
        }
        Ok(())
    }
}


impl Drop for LogSectionWriter<'_> {
    fn drop(&mut self) {
        self.dump(true).unwrap();      // in case there is still anything in buffer...
    }
}
