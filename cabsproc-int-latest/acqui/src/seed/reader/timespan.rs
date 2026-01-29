//! SEED Timespan Control Headers

#[derive(Clone, Copy)]
pub enum TimespanBlktKind {
	TimespanId = 70,
	HypocenterInfo = 71,
	EventPhases = 72,
	StartIndex = 73,
	SeriesIndex = 74,
}

impl TimespanBlktKind {
	pub fn description(self) -> &'static str {
		use self::TimespanBlktKind::*;

		match self {
			TimespanId => "Time Span Identifier",
			HypocenterInfo => "Hypocenter Information",
			EventPhases => "Event Phases",
			StartIndex => "Time Span Data Start Index",
			SeriesIndex => "Time Series Index",
		}
	}
}
