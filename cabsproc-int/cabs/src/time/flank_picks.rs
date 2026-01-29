use crate::chunk::Chunk;
use std::io;
use super::RateEst;

/// A picked pulse flank candidate
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Flank {
    /// relative position of flank within chunk of time track
    pub offset: usize,
    /// holds minimum of the two extrema of 1st derivative to either side of flank
    pub level: i32, // TODO find descriptive name
}


/// A best fit rate estimate, based on a certain threshold level.
#[derive(Debug, Clone, Copy)]
pub struct FlankParam {
    /// Average level of flanks that appear to be 1 second apart.
    pub avg_second_level: i32,
    /// Average level of flanks that appear to be 1/5 second apart.
    pub avg_marker_level: i32,
    /// The estimated rate (actually, a rate?!) // TODO explore use of integer
    pub rate: RateEst,
    /// The number of seconds that are consistent with this rate estimate.
    pub count: usize,
}


/// Result of a run of the `FlankPicker`.
pub struct FlankPicks<'b> {
    /// Back-reference to chunk of input data.
    pub chunk: &'b Chunk<'b>,
    /// List of picked flanks.
    pub flanks: &'b [Flank],
    /// The best signal amplitude and sample rate fit estimated for this
    /// time code section; may be `None` if no acceptable fit was found.
    pub fit: Option<FlankParam>
}


impl FlankPicks<'_> {
    /// Write diagnostic information in a plottable format.
    /// 
    /// # Errors
    /// 
    /// This function will return a propagated `std::io::Error` if writing to the
    /// underlying stream fails.
    pub fn dump<W: io::Write>(&self, w: &mut W, offset: usize) -> io::Result<()> {
        const SCALE: i32 = 10;
        for flank in self.flanks {
            let x = flank.offset + offset; // + self.chunk.position;
            let y = flank.level * SCALE;
            writeln!(w, "{x} {y}")?;
        }
        Ok(())
    }
}
