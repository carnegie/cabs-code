//! SEED Volume Control Headers

#[derive(Clone, Copy)]
pub enum VolumeBlktKind {
	FieldVolumeId = 5,
	TelemetryVolumeId = 8,
	VolumeId = 10,
	StationIndex = 11,
	TimespanIndex = 12,
}

impl VolumeBlktKind {
	pub fn description(self) -> &'static str {
		use self::VolumeBlktKind::*;

		match self {
			FieldVolumeId => "Field Volume Identifier",
			TelemetryVolumeId => "Telemetry Volume Identifier",
			VolumeId => "Volume Identifier",
			StationIndex => "Volume Station Header Index",
			TimespanIndex => "Volume Time Span Index",
		}
	}
}
