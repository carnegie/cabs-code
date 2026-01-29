//! Format independent meta-data handling.
//!
//! The term meta-data is somwhat vague, with someone's meta-data being
//! another one's data and vice versa. Within the context of this library,
//! meta-data refers to any data other than time series. This includes data
//! about encountered time series, such as an index of available time series
//! segments, their recording parameters, and pretty much anything else
//! other than the actual waveform samples. Since a lot of meta-data is
//! shared between different recording formats, this module provides
//! generalizations to handle such meta- data in a generic way.
//!
//! # Basic Concepts
//!
//! For most time series analysis purposes one is interested in continuos
//! time series, which are sequences of evenly spaced samples, free from any
//! gaps or overlaps. Real-world raw-data often does not come in one long
//! continuous time series, but in a number of continuous segments.
//! Furthermore, even continuously recorded segments may have gotten
//! fragmented during recording, transmission, or pre-processing, so that
//! they are stored in discontinous sections spread out over one or more
//! input files.
//!
//! ## Fragments
//!
//! Fragments are continuous segments of a time series that are stored in-
//! sequence, spread out not too far apart, within a single input file. To
//! allow for efficient handling of block-multiplexed formats, the data
//! blocks making up a fragment may be interleaved with blocks making up
//! other fragments, but only as long those other fragments belong to
//! different data streams. In other words, a fragment groups all data blocks
//! belonging to a single data stream, that are found in-sequence and
//! without any discontinuities within a single input file. Fragments are
//! represented through structures that implement the `Fragmentlike` trait.
//! There is no generic implementation; rather, each input data format
//! provides its own fragment type.
//!
//! ## Segments
//!
//! As continuous time series may be split up into multiple fragments,
//! segments are there to group them together again. Segments, like their
//! underlying fragments, refer to raw data, i.e. data that has not gotten
//! any clock corrections applied yet. In other words: Segments are
//! continuos time series as present in the uncorrected raw data.
//!
//! ## Sections
//!
//! If during a time series' recording the recorder's clock had jumped, a
//! time series might end up split into multiple segments, even if there was
//! no actual gap in the recording. Once all segments get clock corrections
//! applied, they may end up fitting neatly together again, forming a
//! longer, continuos time series. Within this library, such a time series
//! is referred to as a section, the highest level of grouping fragments
//! into a continuos series.
//!
//! ## Time series
//!
//! All time series objects, whether fragment, segment, or section, do
//! implement the `Serieslike` trait.

pub mod status;

mod fragment;
mod section;
mod source;

pub use self::source::{Source, SourceFile};
pub use self::fragment::Serieslike;
pub use self::fragment::Fragmentlike;
pub use self::section::Segment;
pub use self::section::Section;
