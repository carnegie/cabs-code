
use std::io;

/// A generic one-dimensional source of data items.
/// Implementors of this trait will ... how to explain?
pub trait Source {
	/// Type of data items.
	type Item;
	/// Number of items already consumed.
	fn offset(&self) -> usize;
	/// Consume `count` data items.
	fn consume(&mut self, count: usize);
	/// Request a slice over the next `count` data items.
	/// A shorter, perhaps even empty, slice may be returned if less than `count`
	/// items are available.
	/// The return of fewer items than requested may be used as an indicator
	/// that the end of the `Source` has been reached.
	fn request(&mut self, count: usize) -> io::Result<&[Self::Item]>;
}





// Alternative:
// A Source would be any object that can "pump" data into a ringbuffer.
// Have the ringbuffer call the source for a fill method. (Also provide a skip method)
// And perhaps a method to tell whether end is reached?
// NO -- having the ringbuffer as PART OF THE SOURCE is a lot more flexible,
// as otherwise many sources would require additional internal buffering.


// ====================================
// Remove `count` elements from the front of a Vector, clearing the vector if
// count is equal to or larger than the vector's length.
fn compact<T>(vec: &mut Vec<T>, count: usize) {
	if count < vec.len() {
		let remain = vec.len() - count;
		unsafe {
			let src = vec.as_ptr().add(count);
			let dst = vec.as_mut_ptr();
			::std::ptr::copy(src, dst, remain);
		}
		vec.truncate(remain);
	} else {
		vec.clear();
	}
}


/// A rather generic ring(?)buffer - used to build objects that implement the Input trait?
/// Or Source trait? SourceVec?
pub struct BufVec<T> {
	offset: usize,
	start: usize,
	buf: Vec<T>
}

impl<T> BufVec<T> {
	/// Create new buffer with initial capacity.
	pub fn new(cap: usize) -> BufVec<T> {
		BufVec { offset: 0, start: 0, buf: Vec::with_capacity(cap) }
	}

	/// Access internal offset
	pub fn offset(&self) -> usize {
		self.offset
	}

	/// Return number of currently buffered items.
	pub fn avail(&self) -> usize {
		self.buf.len() - self.start
	}

	/// Compact the buffer if applicable.
	pub fn compact(&mut self) {
		if self.start * 2 >= self.buf.len() {
			compact(&mut self.buf, self.start);
			self.start = 0;
		}
	}

	/// Unconditionally get slice of up to count elements from internal buffer.
	/// Will return shorter slice, if less elements than count are buffered.
	pub fn get(&self, count: usize) -> &[T] {
		let min = ::std::cmp::min(self.avail(), count);
		&self.buf[self.start .. self.start + min]
	}

	/// Maximum number of items recommended to push into buffer during next
	/// refill operation.
	pub fn max(&self, count: usize) -> usize {
		let empty = self.buf.capacity() - self.buf.len();
		::std::cmp::max(empty, count)
	}

	/// Push a new item into buffer.
	#[inline(always)]
	pub fn push(&mut self, item: T) {
		self.buf.push(item);
	}

	/// Consume count items from buffer. If fewer than count items were inside buffer,
	/// return number of unconsumed items. // FIXME !!!
	pub fn consume(&mut self, count: usize) -> usize {
		self.offset += count;
		if self.start + count < self.buf.len() {
			self.start += count;
			self.compact();
			0
		} else {
			let skipped = self.start + count - self.buf.len();
			self.start = 0;
			self.buf.clear();
			skipped
		}
	}
}
