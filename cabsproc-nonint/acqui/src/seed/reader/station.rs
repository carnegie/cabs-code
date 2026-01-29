//! SEED Station Control Headers

#[derive(Clone, Copy)]
pub enum StationBlktKind {
	StationId = 50,
	StationComment = 51,
	ChannelId = 52,
	PoleZeroResp = 53,
	CoefResp = 54,
	ListResp = 55,
	GenericResp = 56,
	Decimation = 57,
	Gain = 58,
	ChannelComment = 59,
	RespRef = 60,
	FIResp = 61,
	PolyResp = 62,
}

impl StationBlktKind {
	pub fn description(self) -> &'static str {
		use self::StationBlktKind::*;
		match self {
			StationId => "Station Identifier",
			StationComment => "Station Comment",
			ChannelId => "Channel Identifier",
			PoleZeroResp => "Response (Poles & Zeros)",
			CoefResp => "Response (Coefficients)",
			ListResp => "Response List",
			GenericResp => "Generic Response",
			Decimation => "Decimation",
			Gain => "Channel Sensitivity/Gain",
			ChannelComment => "Channel Comment",
			RespRef => "Response Reference",
			FIResp => "FIR Response",
			PolyResp => "Response (Polynomial)",
		}
	}
}
