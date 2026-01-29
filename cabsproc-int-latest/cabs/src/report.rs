use acqui::util::time::{Time, TimeFormat, ISO8601};
use std::io::{Write, Result};
use crate::time::TapeTimescale;
use crate::time::Span;

// move to SpanPicks
fn list_csv_short_inner(i: usize, span: &Span, w: &mut impl Write, scale: &TapeTimescale, prev: &mut Option<Time>) -> Result<()> {
    const FMT: TimeFormat = TimeFormat {
        min_res: 6, ..ISO8601
    };
    let start = scale.time(span.start());
    let end = scale.time(span.end());

    if let (Some(start), Some(end)) = (start, end) {
        let consistent = if let Some(prev) = *prev {
            prev <= start
        } else { true };
        let comment = if consistent { "" } else { "INCONSISTENT" };
        writeln!(w, "{:04},{}Z,{}Z,{}", i, start.format(&FMT), end.format(&FMT), comment)?;
        *prev = Some(end);
    }
    Ok(())
}



/// Lists all indexed time spans in CSV format.
/// # Errors
/// May return IO errors TODO
pub fn list_csv_short(spans: &[Span], w: &mut impl Write, scale: &TapeTimescale) -> Result<()> {
    let _ = writeln!(w, "span,start,end,comment"); // HACK
    let mut prev: Option<Time> = None;

    for (i, span) in spans.iter().enumerate() {
        list_csv_short_inner(i, span, w, scale, &mut prev)?;
    }
    Ok(())
}

// -----

use super::time::RateEst;

fn list_rate_inner(span: &Span, w: &mut impl Write, _scale: &TapeTimescale) -> Result<()> {
    let minute_start = span.start.minute_since_epoch();
    for (i, minute) in (0u32..).zip(span.minutes.iter()) {
        let minute_number = minute_start + i;
        let rate = RateEst::from_spm(minute.sample_count());
        writeln!(w, "{minute_number:6} {rate:?}")?;
    }
    Ok(())
}

/// List table of effective sampling rates.
/// # Errors
/// May return IO errors TODO
pub fn list_rate(spans: &[Span], w: &mut impl Write, scale: &TapeTimescale) -> Result<()>{
    for (i, span) in spans.iter().enumerate() {
        if i > 0 {
            writeln!(w)?;
        }
        list_rate_inner(span, w, scale)?;
    }
    Ok(())
}
