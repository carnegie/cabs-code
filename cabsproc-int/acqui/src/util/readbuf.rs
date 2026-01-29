use std::io::{self, Read};


pub struct ReadBuf<'a> {
	reader: &'a mut dyn Read,
	pos: usize,
	buf: Vec<u8>,
	// does this need a field to keep track of eof?
	// how about position in file?
}


impl<'a> ReadBuf<'a> {
	pub fn new(reader: &'a mut dyn Read) -> ReadBuf<'a> {
		ReadBuf { reader, pos: 0, buf: Vec::new() }
	}


	pub fn consume(&mut self, len: usize) {
		assert!(self.pos + len <= self.buf.len()); // or just cap it?
		self.pos += len;
	}


	pub fn request(&mut self, count: usize) -> io::Result<&[u8]> {
		// if already in buffer, just return it
		if self.pos + count <= self.buf.len() {
			return Ok(&self.buf[self.pos .. self.pos + count])
		}

		// ----
		// at this point may need to check whether eof was reached??? NO
		//println!("A {} {}", self.pos, self.buf.len());

		// only compact if we have used up at least half of buffer (hmm)
		// could optimize further?
		let mut end = self.buf.len();

		// compact array
		if 2 * self.pos >= end {
			if self.pos < end {
				let (l, r) = self.buf.split_at_mut(self.pos);
				l[.. r.len()].copy_from_slice(r);
			}
			end -= self.pos; // last entry of array with good data
			self.pos = 0;
		}

		//println!("B {} {}", self.pos, self.buf.len());
		// grow buffer if necessary:
		if self.pos + count > end {
			self.buf.resize(self.pos + count, 0);
		}

		//println!("C {} {}", self.pos, self.buf.len());
		// Fill unused part of buffer:
		let read = self.reader.read(&mut self.buf[end ..])?;
		// Truncate vector in case less than all of it had been filled by read
		// TODO this also will need to happen in case there was any read error!
		self.buf.truncate(end + read);

		//println!("D {} {}", self.pos, self.buf.len());
		Ok(&self.buf[self.pos ..])
	}
}
