//! SEED Abbreviation Dictionary Control Headers

#[derive(Clone, Copy)]
pub enum AbbrevBlktKind {
	DataFormat = 30,
	Comment = 31,
	CitedSource = 32,
	Generic = 33,
	Units = 34,
	BeamConfig = 35,

	FIRespDict = 41,
	//PolyRespDict = 42, // FIXME yes (42 and 49 have exact same description in Manual!!!!)
	PZRespDict = 43,
	CoefRespDict = 44,
	ListRespDict = 45,
	GenericRespDict = 46,
	DecimationDict = 47,
	GainDict = 48,
	PolyRespDict = 49, // FIXME
}


impl AbbrevBlktKind {
	pub fn description(self) -> &'static str {
		use self::AbbrevBlktKind::*;
		match self {
			DataFormat => "Data Format Dictionary",
			Comment => "Comment Description",
			CitedSource => "Cited Source Dictionary",
			Generic => "Generic Abbreviation",
			Units => "Units Abbreviations",
			BeamConfig => "Beam Configuration",
			FIRespDict => "FIR Dictionary",
			//PolyRespDict => "Response (Polynomial) Dictionary",
			PZRespDict => "Response (Poles & Zeros) Dictionary",
			CoefRespDict => "Response (Coefficients) Dictionary",
			ListRespDict => "Response List Dictionary",
			GenericRespDict => "Generic Response Dictionary",
			DecimationDict => "Decimation Dictionary",
			GainDict => "Channel Sensitivity/Gain Dictionary",
			PolyRespDict => "Response (Polynomial) Dictionary",
		}
	}
}
