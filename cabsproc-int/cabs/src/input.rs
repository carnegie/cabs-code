use std::io;
use std::io::Read;
use acqui::util::Source;
use acqui::util::BufVec;
use acqui::util::ByteOrder;
use std::marker::PhantomData;


const CHUNK_SIZE: usize = 1024;

/// Read buffer for raw tape data.
pub struct U16Reader<R: Read, B: ByteOrder> {
    reader: R,
    vec: BufVec<i32>,
    byteorder: PhantomData<B>,
    pub at_eof: bool,
    number_read: usize,
    scale : i32,
    temp: [u8; 2 * CHUNK_SIZE]
}

use std::cmp::min;

impl<R: Read, B: ByteOrder> U16Reader<R, B> {
    pub fn new(reader: R, inverted: bool) -> U16Reader<R, B> {
        Self::with_capacity(reader, 4096, inverted)
    }

    pub fn with_capacity(reader: R, cap: usize, inverted: bool) -> U16Reader<R, B> {
        U16Reader {
            reader,
            vec: BufVec::new(cap),
            byteorder: PhantomData,
            at_eof: false,
            number_read: 0,
            scale: if inverted { -1 } else { 1 },
            temp: [0; 2 * CHUNK_SIZE]
        }
    }


    fn read_words(&mut self, todo: usize) -> io::Result<usize> {
        let todo = min(todo, CHUNK_SIZE);
        let end = todo * 2;
        assert!(end <= self.temp.len());

        let mut bytes_read = 0;
        while bytes_read < end {
            let read = self.reader.read(&mut self.temp[bytes_read .. end])?;
            bytes_read += read;
            assert!(bytes_read <= end); // just checking...

            if read == 0 { // read, NOT total_read
                println!("NOTE: possibly at EOF (read 0 bytes)"); // may retry once?!
                // retry once:
                let read = self.reader.read(&mut self.temp[bytes_read .. end])?;
                bytes_read += read;
                assert!(bytes_read <= end); // just checking...

                if read == 0 { // read, NOT total_read
                    println!("NOTE: definitely at EOF (read 0 bytes twice in a row)");
                    self.at_eof = true;
                    break
                }
            }
        }

        // check if total_read even
        if bytes_read & 1 != 0 {
            eprintln!("uneven number of bytes read -> corrupted input file?!");
            return Err(::std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(bytes_read / 2)
    }


    // read a chunk of data... either count or less...
    // internal function
    fn read_chunk(&mut self, count: usize) -> io::Result<usize> {
        let mut done = 0;
        while done < count {
            let read = self.read_words(count)?;
            if read == 0 { break }
            for i in 0..read {
                use ::acqui::util::get::GetByteOrdered;
                let sample = u16::get::<B>(&self.temp[..], i * 2);
                let sample = (i32::from(sample) - 32768) * self.scale;
                self.vec.push(sample);
                done += 1;
            }
        }
        self.number_read += done;
        Ok(count)
    }
}


impl<R: Read, B: ByteOrder> Source for U16Reader<R, B> {
    type Item = i32;

    fn offset(&self) -> usize {      // FIXME: think this sometimes returns bogus?
        self.vec.offset()
    }


    fn consume(&mut self, count: usize) {
        self.vec.consume(count);
    }


    fn request(&mut self, count: usize) -> io::Result<&[i32]> {
        if self.at_eof {
            println!("ERROR: request({count}) called after reaching EOF");
            return Err(::std::io::ErrorKind::UnexpectedEof.into());
        }

        if self.vec.avail() < count {
            self.vec.compact();

            //println!("READER: {} {}", self.vec.offset(), self.number_read);
            // Repositioning loop to skip over n input bytes
            while self.vec.offset() > self.number_read {
                // to_read = self.vec.offset() - self.number_read
                let read = self.read_words(1)?;
                if read == 0 {
                    println!("ERROR: request({count}) running into EOF during repositioning");
                    return Err(::std::io::ErrorKind::UnexpectedEof.into());
                }
                self.number_read += read;
            }

            // here we read actual data:
            if !self.at_eof {
                self.read_chunk(count)?;
            }
        }
        Ok(self.vec.get(count))
    }
}


// ---------------------------

#[cfg(test)]
mod tests {
    use acqui::util::Lsb;
    use std::io::Cursor;
    use super::U16Reader;
    use super::Source;

    #[test]
    fn u16reader_input1() {
        let data = [0x80; 2048];
        let reader = Cursor::new(&data[..]);
        let mut input = U16Reader::<_, Lsb>::new(reader, false);

        for n in 0..5 {
            println!("> {}", n);
            let used = {
                const N: usize = 3;
                let chunk = input.request(N).unwrap();
                if chunk.len() < N {
                    break;
                }
                chunk.len()
            };
            input.consume(used);
        }
    }


    #[test]
    fn u16reader_input2() {
        let data = [0x80, 0x00, 0x80, 0x01, 0x80, 0x02, 0x80, 0x03, 0x80, 0x04, 0x80, 0x05, 0x80,
                    0x06, 0x80, 0x07, 0x80, 0x08, 0x80, 0x09, 0x80, 0x0a];
        let reader = Cursor::new(&data);
        let mut input = U16Reader::<_, Lsb>::new(reader, false);

        println!("{:?}", input.request(3));
        println!("{:?}", input.request(2));
        input.consume(1);
        println!("{:?}", input.request(2));
        println!("{:?}", input.request(5));
        input.consume(5);
        println!("{:?}", input.request(2));
        println!("{:?}", input.request(15));
        input.consume(3);
        println!("{:?}", input.request(2));
        println!("{:?}", input.request(15));
    }
}
