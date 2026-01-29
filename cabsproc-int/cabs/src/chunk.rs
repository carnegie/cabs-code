use std::io;

/// A view onto a chunk of input samples.
pub struct Chunk<'a> {
    pub position: usize,
    pub samples: &'a [i32]
}


impl<'a> Chunk<'a> {
    #[must_use] pub fn new(position: usize, samples: &'a [i32]) -> Chunk<'a> {
        Chunk {
            position,
            samples
        }
    }

    pub fn dump<W: io::Write>(&self, w: &mut W, offset: usize) -> io::Result<()> {
        for (i, &s) in self.samples.iter().enumerate() {
            let x = i + offset; // + self.position
            let y = s + 10000 * i32::from(offset > 0); // HACK
            writeln!(w, "{} {}", x, y)?;
        }
        Ok(())
    }
}
