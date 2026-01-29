/// SEED Quality Indicator.
#[derive(Clone, Copy)]
pub enum Quality {
    /// The state of quality control of the data is indeterminate.
    D,
    /// Raw waveform data with no quality control
    R,
    /// Quality controlled data, some processes have been applied to the data.
    Q,
    /// Data center modified, time-series values have not been changed.
    M,
}

impl Quality {
    /// Return quality indicator code as used in SEED data records.
    pub fn code(self) -> char {
        match self {
            Quality::D => 'D',
            Quality::R => 'R',
            Quality::Q => 'Q',
            Quality::M => 'M',
        }
    }
}