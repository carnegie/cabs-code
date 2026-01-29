//! Top-level structures and functions for parsing of
//! SEED control header records.


use super::error::{Result, ParseError};


// ============================

/*
/// Enumerator of known control header kinds.
pub enum ControlKind {
	Volume,
	Abbreviation,
	Station,
	Timespan
}
*/


// ======================================================


use super::volume::VolumeBlktKind;
use super::abbrev::AbbrevBlktKind;
use super::station::StationBlktKind;
use super::timespan::TimespanBlktKind;

pub enum BlktKind {
	Volume(VolumeBlktKind),
	Abbrev(AbbrevBlktKind),
	Station(StationBlktKind),
	Timespan(TimespanBlktKind),
	Unrecognized(u16)
}


impl BlktKind {
	pub fn recognize(kind: u16) -> BlktKind {
		use self::BlktKind::*;
		use super::volume::VolumeBlktKind::*;
		use super::abbrev::AbbrevBlktKind::*;
		use super::station::StationBlktKind::*;
		use super::timespan::TimespanBlktKind::*;

		match kind {
			5 => Volume(FieldVolumeId),
			8 => Volume(TelemetryVolumeId),
			10 => Volume(VolumeId),
			11 => Volume(StationIndex),
			12 => Volume(TimespanIndex),
			30 => Abbrev(DataFormat),
			31 => Abbrev(Comment),
			32 => Abbrev(CitedSource),
			33 => Abbrev(Generic),
			34 => Abbrev(Units),
			35 => Abbrev(BeamConfig),
			41 => Abbrev(FIRespDict),
			42 => Abbrev(PolyRespDict), // ?
			43 => Abbrev(PZRespDict),
			44 => Abbrev(CoefRespDict),
			45 => Abbrev(ListRespDict),
			46 => Abbrev(GenericRespDict),
			47 => Abbrev(DecimationDict),
			48 => Abbrev(GainDict),
			49 => Abbrev(PolyRespDict), // ?
			50 => Station(StationId),

			70 => Timespan(TimespanId),
			// TODO implement more kinds ...
			kind => Unrecognized(kind)
		}
	}

	pub fn description(&self) -> String {
		use self::BlktKind::*;
		let (no, desc) = match *self {
			Volume(kind) => (kind as u16, kind.description()),
			Abbrev(kind) => (kind as u16, kind.description()),
			Station(kind) => (kind as u16, kind.description()),
			Timespan(kind) => (kind as u16, kind.description()),
			Unrecognized(kind) => (kind, "Unrecognized")
		};
		format!("[{:03}] {} Blockette", no, desc)
	}
}


// =======================================================

/// A control record header. (generalize to any record header?)
pub enum ControlHead {
	/// Regular, i.e. non-continuation, control header record.
	/// Must be either empty, or start with a valid blockette header.
	Regular(Option<BlktHead>),
	/// Continuation control header record.
	Continuation
}


impl ControlHead {
	pub fn parse(bytes: &[u8]) -> Result<ControlHead> {
		// this better have minimum length
	    if bytes[0] == b' ' {
	    	let head = BlktHead::parse(&bytes[1 ..]);
	    	return Ok(ControlHead::Regular(head))
	    } else if bytes[0] == b'*' {
	    	return Ok(ControlHead::Continuation)
	    }
	    Err(ParseError::HeadError.into())
	}
}



// ================================


/// A blockette header.
#[derive(Debug, PartialEq)]
pub struct BlktHead {
	kind: u16,
	len: u16
}


impl BlktHead {
	/// Try to parse a blockette header from the provided bytes buffer.
	/// Returns the parsed header or `None`, if the parse was not
	/// successful.
	pub fn parse(bytes: &[u8]) -> Option<BlktHead> {
		if bytes.len() < 7 { return None }
		if let Some(kind) = get_uint_picky(&bytes[0 .. 3]) {
			if let Some(len) = get_uint_picky(&bytes[3 .. 7]) {
				if kind > 0 && len > 6 {
					return Some(BlktHead {kind, len })
				}
			}
		}
		None
	}

	pub fn kind(&self) -> BlktKind {
		BlktKind::recognize(self.kind)
	}

	/// Pretty-print the blockette header.
	pub fn dump(&self) {
		println!("Blockette {:03} (length: {})", self.kind, self.len);
	}
}


// Internal helper for blockette header parsing:
//
// This is an exceptionally picky parser for unsigned decimal integers
// in fixed length fields, that may have been formatted with one of three
// common standard options: left aligned with spaces as padding, or
// right aligned with either spaces or leading zeros as padding. The
// formatting must be one of these three options, not some combination
// thereof. The purpose of being so picky is to make it unlikely that
// a number from a misaligned field will successfully parse.
fn get_uint_picky(bytes: &[u8]) -> Option<u16> {
    let mut value = 0;
    let mut started = false;
    let mut completed = false;
    let mut right_aligned = false;
    for &b in bytes {
    	if b == b' ' {
    		if started {
    			if right_aligned { return None }
    			completed = true;
    		} else {
    			right_aligned = true;
    		}
    	} else {
    		if completed { return None }
    		if !started && b == b'0' {  // first digit is zero
    			if right_aligned { return None }
    			right_aligned = true;
    		}
    		started = true;
			if !b.is_ascii_digit() {
				return None
			}
	        value = value * 10 + u16::from(b - b'0');
    	}
    }
    if started { Some(value) } else { None }
}


#[cfg(test)]
mod tests {
	#[test]
	fn get_uint_picky() {
		use super::get_uint_picky;
		assert_eq!(get_uint_picky(b"1234"), Some(1234));
		assert_eq!(get_uint_picky(b"  1234"), Some(1234));
		assert_eq!(get_uint_picky(b"1234  "), Some(1234));
		assert_eq!(get_uint_picky(b"001234"), Some(1234));
		assert_eq!(get_uint_picky(b" 01234"), None);
		assert_eq!(get_uint_picky(b" 1234 "), None);
		assert_eq!(get_uint_picky(b"01234 "), None);
		assert_eq!(get_uint_picky(b"123 4"), None);
	}

	#[test]
	fn blkt_head() {
		use super::BlktHead;
		macro_rules! blkt_head {
			($k:expr, $l:expr) => (BlktHead { kind: $k, len: $l })
		}
		assert_eq!(BlktHead::parse(b"1231234"), Some(blkt_head!(123, 1234)));
		assert_eq!(BlktHead::parse(b"030 123"), Some(blkt_head!(30, 123)));
		assert_eq!(BlktHead::parse(b"030123 "), Some(blkt_head!(30, 123)));
		assert_eq!(BlktHead::parse(b"3 123  "), None);
		assert_eq!(BlktHead::parse(b"30 123A"), None);
		assert_eq!(BlktHead::parse(b"030123"), None);
		assert_eq!(BlktHead::parse(b""), None);
	}
}


// ------------------------------------------------

// Internal helper for control header parsing:
//
// Returns true if the provided bytes header is all spaces.
fn all_spaces(bytes: &[u8]) -> bool {
	for &b in bytes {
		if b != b' ' { return false }
	}
	true
}


// ================================================

/// A buffer used to assemble blockettes spanning multiple logical records.
#[derive(Default)]
pub struct BlktBuf {
	pub head: Option<BlktHead>,
	pub payload: Vec<u8>    // TODO may be a Cow instead?
}


impl BlktBuf {
	/// Create an empty `BlktBuf`.
	pub fn new() -> BlktBuf { // TODO deprecated for Default
		BlktBuf {
			head: None,
			payload: Vec::new()
		}
	}


	/// Initialize the `BlktBuf` with an optional pre-parsed `BlktHead`,
	/// without adding any payload.
	pub fn init(&mut self, head: Option<BlktHead>) {
		self.head = head;
		self.payload.clear();
	}


	/// Try to parse a blockette header at the start of the given bytes buffer
	/// and use the result to re-initialize this `BlktBuf`. If a blockette header
	/// was found, use the remainder of the bytes buffer to initialize the
	/// internal payload buffer. If only spaces were found in the bytes buffer,
	/// skip over them instead. Either way, return the number of bytes used
	/// from the input buffer.
	pub fn parse_head(&mut self, bytes: &[u8]) -> super::Result<usize> {
		self.init(BlktHead::parse(bytes));
		if self.head.is_some() {
			let consumed = self.add_payload(&bytes[7 ..]);
			return Ok(7 + consumed)
		} else if all_spaces(bytes) {
			return Ok(bytes.len())
		}
		Err(ParseError::BlktError.into())
	}


	/// Use the provided bytes buffer to add bytes to the internal payload
	/// buffer, but not any more bytes than needed to complete a currently
	/// buffered blockette. Return the number of bytes used.
	pub fn add_payload(&mut self, bytes: &[u8]) -> usize {
		if let Some(ref head) = self.head {
			let needed = head.len as usize - self.payload.len() - 7;
			let count = ::std::cmp::min(needed, bytes.len());
			self.payload.extend_from_slice(&bytes[.. count]);
			count
		} else { 0 }
	}


	/// Returns `true` if a complete blockette is inside the buffer.
	pub fn complete(&self) -> bool {
		if let Some(ref head) = self.head {
			head.len as usize <= self.payload.len() + 7
		} else { false }
	}


	pub fn kind(&self) -> Option<BlktKind> {
		self.head.as_ref().map(|head| BlktKind::recognize(head.kind))
	}



	/// Dump the `BlktBuf` content to `stdout`.
	pub fn dump(&self) {
		if let Some(ref head) = self.head {
			head.dump();
			crate::util::hexdump::hexdump(&self.payload);
		}
	}
}
