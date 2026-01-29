#[derive(Debug, PartialEq, Eq)]
pub enum Endianess {
    Msb, Lsb
}

impl Endianess {
    pub fn description(&self) -> &'static str {
        match *self {
            Endianess::Msb => "big endian (Network, Spark, M68k)",
            Endianess::Lsb => "little endian (Intel)"
        }
    }
}
