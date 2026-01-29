//! MiniSEED Data Record parser

use super::ParseError;
use super::data::DataHead;


use super::error::Result;

/// A general SEED record header.
///
/// TODO MOVE BLURB SOMEWHERE ELSE
/// SEED volumes are made up of two parts: a 'dataless', or 'control header'
/// section, which is composed of ASCII control header records that hold most of
/// the volume's meta data. And binary data records, which hold waveform data or
/// various kinds of state-of-health logs.
///
/// This may be the header of a control header record, or of a data record.
/// Since the two record kinds, including their header content, are quite
/// different, each is represented by its own header structure.

/// Decoded SEED record header.
pub struct RecHead {
    seq_no: u32,
    pub kind: RecKind
}


/// Decoded SEED record header kind.
pub enum RecKind {
    Volume(bool),
    Abbreviation(bool),
    Station(bool),
    Time(bool),
    Data(DataHead)
    // OPTION: distinguish between WaveData and StatusData ?
    // WaveData(DataHead<'a>, Rate, Option<Decoder>)
    // or... simply provide method that may (Option) return DataRec ???
    // also index rec_len/(quality) along with Stream !! (well, quality could also go into fragment/segment..)
    // and how to handle varying rec len?
}



// ============================================================================

fn print_data(head: &DataHead) {
    print!("Data ({})", head.quality as char);
    //println!(" {}.{}.{}.{}", head.net, head.stn, head.loc, head.chn);
    println!(" {}.{}", head.stn, head.chn);

}


// Parse continuation flag for control header
#[inline]
fn control(buf: &[u8]) -> Result<bool> {
    // TODO A pre-check for ASCII-ness could be included here...
    if buf[7] == b' ' { return Ok(false) }
    if buf[7] == b'*' { return Ok(true) }
    Err(ParseError::HeadError.into())

    // alternatively: may parse first blockette head for non-continuation blockettes
}

fn print_control(desc: &str, cont: bool) {
    let cont = if cont { " (continued)" } else { "" };
    println!("{}{}", desc, cont);
}

impl RecHead {
    pub fn dump(&self) {
        use self::RecKind::*;
        print!("{:06} ", self.seq_no);
        match self.kind {
            Volume(cont) => print_control("Volume", cont),
            Station(cont) => print_control("Station", cont),
            Abbreviation(cont) => print_control("Abbreviation", cont),
            Time(cont) => print_control("Time", cont),
            Data(ref head) => print_data(head)
        };
    }


    #[inline]
    fn sequence_no(bytes: &[u8]) -> Result<u32> {
        let mut no = 0;
        for &c in &bytes[0 .. 6] {
            if !c.is_ascii_digit() {
                return Err(ParseError::HeadError.into())
            }
            no *= 10;
            no += u32::from(c - b'0');
        }
        Ok(no)
    }

    #[inline]
    fn uppercase_flag(byte: u8) -> Result<u8> {
        if byte.is_ascii_uppercase() {
            return Ok(byte)
        }
        Err(ParseError::HeadError.into())
    }


    pub fn from_bytes(buf: &[u8]) -> Result<RecHead> {
        use self::RecKind::*;

        let seq_no = Self::sequence_no(buf)?;
        let kind = Self::uppercase_flag(buf[6])?;

        let kind = match kind {
            b'A' => Abbreviation(control(buf)?),
            b'V' => Volume(control(buf)?),
            b'S' => Station(control(buf)?),
            b'T' => Time(control(buf)?),
            _ => RecKind::Data(DataHead::from_bytes(kind, buf)?)
        };

        Ok(RecHead { seq_no, kind })
    }
}


#[cfg(test)]
mod tests {
    #[test]
    fn data2() {
        use super::{RecHead, RecKind};
        static BYTES: &'static [u8; 1024] = include_bytes!("test/sample1.bin");
        let head = RecHead::from_bytes(BYTES).unwrap();
        head.dump();
        if let RecKind::Data(ref d) = head.kind {
        println!("-------");
        println!("{:#?}", d);
        println!("-------");

        }
    }
}
