/// The kind of a (physical) quantity being described.
///
/// In German Physics terminology this would be referred to as "Größe"; there
/// doesn't seem to exist a standardized analog in the English language.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Length,
    Displacement,
    Velocity,
    Acceleration,
    Duration,
    Voltage,
    Current,
    Counts
}

use self::Kind::*;


impl Kind {
    pub fn from_name(name: &str) -> Option<Kind> {
        match name {
            "COUNT" | "COUNTS" | "DIGITAL COUNTS" => Some(Counts),
            "LENGTH" | "DISTANCE" => Some(Length),
            "DISPLACEMENT" => Some(Displacement),
            "VELOCITY" => Some(Velocity),
            "ACCELERATION" => Some(Acceleration),
            "VOLTAGE" | "EMF" | "ELECTROMOTIVE FORCE" => Some(Voltage),
            "CURRENT" => Some(Current), // electrical?
            _ => None
        }
    }
}



pub fn detect_standard_unit(abbr: &str, desc: &str) -> Option<StandardUnit> {
    let abbr_unit = StandardUnit::from_name(abbr);
    let desc_unit = StandardUnit::from_desc(desc);

    println!(">> detect: {abbr:?} {desc:?} --> {abbr_unit:?} {desc_unit:?}");

    if let (Some(a), Some(d)) = (abbr_unit, desc_unit) {
        // make sure they match
        if let Some(kind) = d.kind() {
            return a.find_kind(kind);
        }
        if a != d {
            return None
        }
    }
    if abbr_unit.is_some() { return abbr_unit }
    desc_unit
}

// ========================

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum StandardUnit {
    One,
    Meter,
    DisplacementMeter,
    MeterPerSecond,
    MeterPerSecond2,
    Ampere,
    Volt,
    Count
}


use self::StandardUnit::*;







impl IsUnit for StandardUnit {
    fn abbr(&self) -> &str {
        match *self {
            One => "",
            Meter | DisplacementMeter => "m",
            MeterPerSecond => "m/s",
            MeterPerSecond2 => "m/s^2",
            Ampere => "A",
            Volt => "V",
            Count => "Count"
        }
    }

    fn desc(&self) -> &str {
        match *self {
            One => "Dimensionless Quantity",
            Meter => "Length in Meters",
            DisplacementMeter => "Displacement in Meters",
            MeterPerSecond => "Velocity in Meters per Second",
            MeterPerSecond2 => "Acceleration in Meters per Second Squared",
            Ampere => "Current in Amperes",
            Volt => "EMF in Volts",
            Count => "Digital Counts"
        }
    }


    fn recognized(&self) -> Option<StandardUnit> {
        Some(*self)
    }
}


impl StandardUnit {
    pub fn from_name(name: &str) -> Option<StandardUnit> {
        match name {
            "COUNT" | "COUNTS" | "DIGITAL COUNTS" => Some(Count),
            "M" | "METER" | "METERS" => Some(Meter),
            "M/S" | "METERS PER SECOND" => Some(MeterPerSecond),
            "M/S**2" => Some(MeterPerSecond2),
            "V" | "VOLT" | "VOLTS" => Some(Volt),
            "A" | "AMPERE" | "AMPERES" => Some(Ampere), // add "AMP(S)" ?
            _ => None
        }
    }

    pub fn from_desc(desc: &str) -> Option<StandardUnit> {
        // uppercase string, split it at "IN" and strip spaces on both parts
        let s = desc.to_uppercase();

        let parts: Vec<&str> = s.split(" IN ").map(|x| x.trim()).collect();
        if parts.len() == 2 {
            //println!("{:?} {:?}", parts[0], parts[1]);
            let kind = Kind::from_name(parts[0]);
            let unit = StandardUnit::from_name(parts[1]);
            println!("#> {kind:?} {unit:?}");
            if let (Some(kind), Some(unit)) = (kind, unit) {
                // 1) confirm that unit == abbr_unit

                //println!("{:?} {:?}", kind, unit.kind());
                return unit.find_kind(kind)

    //            if let Some(_kind) = unit.find_kind(kind) {
    //                return Some(unit)
    //            }
            }
        } else if parts.len() == 1 {
            return StandardUnit::from_name(parts[0])
        }
        None
    }






    pub fn upper_ascii_abbr(self) -> &'static str {
        match self {
            One => "",
            Meter | DisplacementMeter => "M",
            MeterPerSecond => "M/S",
            MeterPerSecond2 => "M/S**2",
            Ampere => "A",
            Volt => "V",
            Count => "COUNTS"
        }
    }


    pub fn kind(self) -> Option<Kind> {
        match self {
            One => None, //yikes FIXME???
            Meter => Some(Length),
            DisplacementMeter => Some(Displacement),
            MeterPerSecond => Some(Velocity),
            MeterPerSecond2 => Some(Acceleration),
            Ampere => Some(Current),
            Volt => Some(Voltage),
            Count => None,  // FIXME???
        }
    }

    /// Check if this unit is compatible with a specified kind and refine if necessary
    pub fn find_kind(self, kind: Kind) -> Option<StandardUnit> {
        match self {
            One => None, //yikes
            Meter => match kind {
                Length => Some(Meter),
                Displacement => Some(DisplacementMeter),
                _ => None
            },
            MeterPerSecond => match kind {
                Velocity => Some(MeterPerSecond),
                _ => None
            },
            MeterPerSecond2 => match kind {
                Acceleration => Some(MeterPerSecond2),
                _ => None
            },
            Ampere => match kind {
                Current => Some(Ampere),
                _ => None
            },
            Volt => match kind {
                Voltage => Some(Volt),
                _ => None
            },
            Count => match kind {
                Counts => Some(Count),
                _ => None
            },
            _ => None,
        }
    }
}


// ==========================

pub trait IsUnit {
    fn abbr(&self) -> &str;
    fn desc(&self) -> &str;
    fn recognized(&self) -> Option<StandardUnit>;
}



// This is purely experimental...
use std::rc::Rc;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Unit {
    Standard(StandardUnit),
    Custom(Rc<str>, Rc<str>)
}

use crate::util::strings::Strings;

impl Unit {
    pub fn new<A, B>(abbr: A, desc: B, strings: &mut Strings) -> Unit
    where A: AsRef<str>, B: AsRef<str> {
        if let Some(unit) = detect_standard_unit(abbr.as_ref(), desc.as_ref()) {
            return Unit::Standard(unit)
        }

        let std_abbr = StandardUnit::from_desc(abbr.as_ref());

        if let Some(std_abbr) = std_abbr {
            println!("   {:?} -> {:?}", abbr.as_ref(), std_abbr.desc());
        }

        // if both match on the same unit, a Canonical Unit was identified.
        // if both match with the Canonical Unit exactly, simply select the standard unit
        println!("TO HERE...");
        // else...
        Unit::Custom(strings.insert(abbr.as_ref()), strings.insert(desc.as_ref()))
    }
}

impl IsUnit for Unit {
    fn abbr(&self) -> &str {
        match *self {
            Unit::Standard(ref unit) => unit.abbr(),
            Unit::Custom(ref abbr, _) => abbr.as_ref(),
        }
    }

    fn desc(&self) -> &str {
        match *self {
            Unit::Standard(ref unit) => unit.desc(),
            Unit::Custom(_, ref desc) => desc.as_ref(),
        }
    }


    fn recognized(&self) -> Option<StandardUnit> {
        match *self {
            Unit::Standard(unit) => Some(unit),
            Unit::Custom(_, _) => None
        }
    }
}


#[cfg(test)]
mod tests {
    use crate::util::strings::Strings;
    use super::{Unit, StandardUnit, IsUnit};

    #[test]
    fn unit() {

        println!("{:?}", StandardUnit::from_desc("length  in  METERS"));
        println!("{:?}", StandardUnit::from_desc("DISPLACEMENt in  METERS"));
        println!("{:?}", StandardUnit::from_desc("DISPLACEMENt in in METERS"));
        println!("{:?}", StandardUnit::from_desc("  METErs "));

        let mut strings = Strings::new();
        let u1 = Unit::new("VOLT", "EMF IN VOLTS", &mut strings);
        println!(">> {} - {}", u1.abbr(), u1.desc());
        println!(">> {:?}", u1);

        let u1 = Unit::new("VOLTZ", "HURZ?", &mut strings);
        println!(">> {} - {}", u1.abbr(), u1.desc());
        println!(">> {:?}", u1);



        let u1 = StandardUnit::MeterPerSecond;
        println!(">> {} - {}", u1.upper_ascii_abbr(), u1.desc());

    }
}
