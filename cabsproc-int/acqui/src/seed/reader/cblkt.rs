use super::head::RecHead;
use crate::util::ReadBuf;
use std::io::Read;

use super::control::BlktBuf;

pub struct SeedReader<'a> {
	buf: ReadBuf<'a>,

	this_head: Option<(RecHead, usize)>,
	next_head: Option<(RecHead, usize)>,

	#[allow(unused)]
	blkt_buf: BlktBuf
}



// next_rec should return a Rec instead of just a head...
// that's a head plus its payload??? Hmm...


impl<'a> SeedReader<'a> {
	// optimize: make this take a ReadBuf-reference?
	pub fn new(reader: &'a mut dyn Read) -> SeedReader<'a> {
		SeedReader {
			buf: ReadBuf::new(reader),
			this_head: None,
			next_head: None,
			blkt_buf: BlktBuf::new()
		}

		// may add check here, as to whether this is a SEED file...
	}



	// given a number of 256-byte chunks, determine max log 2 that might fit
	fn max_rec_len(chunks: usize) -> usize {
		for i in 1 .. {
			if 1 << i > chunks {
				return i + 7
			}
		}
		unreachable!()
	}



	fn scan_for_next(&mut self) -> Option<usize> {
		// this should only be called when next_head is clear...
		assert!(self.next_head.is_none());

		const MAXLEN: usize = 16;  // maximum supported rec size in 256 byte-multiples
		let bytes = self.buf.request((1 << MAXLEN) + 256).unwrap(); // FIXME error handling !!

		// Search for following record header at plausible locations.


		// PLAN B: scan in 256 byte steps
		for j in 1 .. 32 {  // determine range
			let offset = 256 * j;
			if offset + 256 > bytes.len() {
				if offset == bytes.len() {
					return Some(Self::max_rec_len(j))
				} else {
					return None   // unable to find next record -- premature EOF reached
				}
			}
			if let Ok(res) = RecHead::from_bytes(&bytes[offset ..]) {
				let pos = 0; // FIXME
				self.next_head = Some((res, pos));
				return Some(Self::max_rec_len(j));
			} // else it should have already been None!
		}
		None
	}


	fn read_this(&mut self) -> super::Result<()> {
		self.this_head = self.next_head.take();
		if self.this_head.is_none() {
			let bytes = self.buf.request(256)?; // FIXME error handling !!
		    let this = RecHead::from_bytes(bytes)?; // FIXME error handling !!
		    self.this_head = Some((this, 0));

		    // if there is no head at this location... EOF checking/error handling?
		} else {
			// reposition cursor to start of next head?
		}

		// Okay, we have a current head... now, let's see how long this record is.
		let next = self.scan_for_next(); // this populates next_head, if there is any...
		println!("{:?}", next);
		Ok(())
	}


	pub fn next_rec(&mut self) -> &Option<(RecHead, usize)> {
		let _ = self.read_this();   // FIXME
		&self.this_head
	}
}


#[test]
fn test_seed() {
    const BYTES: &'static [u8] = include_bytes!("test/G1.bin");
    let mut cursor = ::std::io::Cursor::new(BYTES);

	let mut blkt_buf = BlktBuf::new();

	let mut reader = SeedReader::new(&mut cursor);

	if let Some((ref head, _)) = *reader.next_rec() {
		head.dump();

		let mut offset = 4096 + 8;
		let rec_len = 4096 + 4096; // FIXME FIXME FIXME
		while offset < rec_len {
			offset += blkt_buf.parse_head(&BYTES[offset .. rec_len]).unwrap();

			//use super::control::BlktKind;
			if let Some(kind) = blkt_buf.kind() {
				println!("{}", kind.description());
			}
			blkt_buf.dump();
		}

	}
}

/*
#[test]
pub fn blah() {
    const BYTES: &'static [u8] = include_bytes!("test/G1.bin");
    let mut cursor = ::std::io::Cursor::new(BYTES);

	let mut blkt_buf = BlktBuf::new();
	let mut reader = SeedReader::new(&mut cursor);

	loop {
		if let Some(ref head) = *reader.next_rec() {
			head.dump();
		} else {
			break
		}
		reader.skip();
	}
}
*/
