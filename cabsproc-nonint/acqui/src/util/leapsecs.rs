/// The Integrated Leap Seconds Table.
///
/// This table holds TAI-UTC offsets for 6 month periods starting in 1972.
/// The offset increases by 1 each time a positive leap second was inserted
/// at the end of the preceding period.
///
/// Idea: change sign, so that table lists UTC-TAI as in Bulletin C?
///
const DELTA_TAI_UTC: [i32; 95] = [
    // TAI-UTC        // Years covered  Leap seconds
    10, 11, 12, 12,   // 1972/73        1972-06-30 1973-12-31
    13, 13, 14, 14,   // 1974/75        1974-12-31
    15, 15, 16, 16,   // 1976/77        1976-12-31
    17, 17, 18, 18,   // 1978/79        1978-12-31
    19, 19, 19, 20,   // 1980/81        1981-06-30
    20, 21, 21, 22,   // 1982/83        1982-06-30
    22, 22, 22, 23,   // 1984/85        1985-06-30
    23, 23, 23, 23,   // 1986/87        1987-12-31
    24, 24, 24, 24,   // 1988/89        1989-12-31
    25, 25, 26, 26,   // 1990/91        1990-12-31
    26, 27, 27, 28,   // 1992/93        1992-06-30 1993-06-30
    28, 29, 29, 29,   // 1994/95        1994-06-30
    30, 30, 30, 31,   // 1996/97        1997-06-30
    31, 31, 32, 32,   // 1998/99        1998-12-31
    32, 32, 32, 32,   // 2000/01
    32, 32, 32, 32,   // 2002/03
    32, 32, 32, 32,   // 2004/05        2005-12-31
    33, 33, 33, 33,   // 2006/07
    33, 33, 34, 34,   // 2008/09        2008-12-31
    34, 34, 34, 34,   // 2010/11
    34, 35, 35, 35,   // 2012/13        2012-06-30
    35, 35, 35, 36,   // 2014/15        2015-06-30
    36, 36, 37, 37,   // 2016/17        2016-12-31
    37, 37, 37        // 2018/19
    // Table last updated from Bulletin C 57:
    // "NO leap second will be introduced at the end of June 2019."
];


pub fn leapsecs_info() {
    let half_years = DELTA_TAI_UTC.len();
    let year = 1972 + half_years / 2;
    let month = 6 * (half_years % 2 + 1);
    let day = 30 + half_years % 2;

    eprintln!("--------------------------------------------------------------------------------");
    eprintln!("  WARNING: The provided leap second table contains entries until just before");
    eprintln!("  the end of {year:04}-{month:02}-{day:02}.  Any input containing data recorded at or");
    eprintln!("  after the end of that day cannot be reliably checked against leap second");
    eprintln!("  presence.  This may cause the introduction of timing errors if processing");
    eprintln!("  such data.  To remedy this situation, please update the leap second table.");
    eprintln!("  To update the internal leap seconds table, modify the file `duration.rs`");
    eprintln!("  and recompile. Hopefully, this will become easier in a future version.");
    eprintln!("--------------------------------------------------------------------------------");
}


// TODO implement a singleton to supress multiple identical warnings

fn leapsecs_warn() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static WARNING_COUNT: AtomicUsize = AtomicUsize::new(0);
    let prev_count = WARNING_COUNT.fetch_add(1, Ordering::SeqCst);
    if prev_count == 0 {
        eprintln!("Warning: Leap second information out of date.");
        leapsecs_info();
    }
}


/// For a given modified julian day (MJD), calculate the offset TAI-UTC
/// by inquiring the leap seconds table.
pub fn utc_offset(mjd: i32) -> i32 {
    // TODO: return 0 for dates before start of leap seconds counter !
    // And optimize the following calculation (no, really!)
    if mjd < 50 { return 0; }      // something like this
    // perhaps, also optimize end by precalculating cutoff value???

    // FIXME: for historical data, do NOT yank TAI-UTC offset to 0 prior to 1972,
    // as this will introduce an unreasonable jump within that year!!!
    // perhaps set it to constant value of 10 instead???

    // Determine the half-year since leap seconds introduction for the given MJD:
    let l = mjd + 68569 + 2400000 + 1;
    let n = (4 * l) / 146097;
    let l = l - (146097 * n + 3) / 4;
    let i = (4000 * (l + 1)) / 1461001;
    let l = l - (1461 * i) / 4 + 31;
    let j = (80 * l) / 2447;
    let l = j / 11;
    let mo2 = ((j + 2 - (12 * l)) - 1) / 6;
    let yr2 = (100 * (n - 49) + i + l) * 2;

    //println!("{} {}", yr2, mo2);

    let sum = yr2 + mo2;
    // This is just the OLD beginning of table cutoff check!
    let ll = if sum > 3944 { sum - 3944 } else { 0 } as usize;
    //println!("=> {}", ll);


    // Test if the given date is covered by the leap seconds table:
    if ll >= DELTA_TAI_UTC.len() {
        // It's past the table end: use last known offset and issue warning.
        leapsecs_warn();
        DELTA_TAI_UTC[DELTA_TAI_UTC.len() - 1]
    } else {
        // All good: we are within the table.
        DELTA_TAI_UTC[ll]
    }
}

/// Number of leap seconds accumulated between two dates
pub fn in_interval(mjd0: i32, mjd1: i32) -> i32 {
    utc_offset(mjd1) - utc_offset(mjd0)
}


/// number of seconds within in a given day
pub fn seconds_of_day(mjd: i32) -> i32 {
    86400 + in_interval(mjd, mjd + 1)
}


#[cfg(test)]
mod tests {
    #[test]
    fn test_leapsecs() {
        use super::utc_offset;
        use crate::util::time::Time;
        assert_eq!(10, utc_offset(Time::from_ymd(1972, 1, 1).mjd()));
        assert_eq!(10, utc_offset(Time::from_ymd(1972, 6, 30).mjd()));
        assert_eq!(11, utc_offset(Time::from_ymd(1972, 7, 1).mjd()));

        assert_eq!(37, utc_offset(Time::from_ymd(2019, 1, 1).mjd()));
        assert_eq!(37, utc_offset(Time::from_ymd(2020, 1, 1).mjd()));
        assert_eq!(37, utc_offset(Time::from_ymd(2020, 1, 1).mjd()));

        // and so on!!!
    }
}

/*
More docu stuff????

From ...

> 2. Leap-seconds
>
> 2.1 A positive or negative leap-second should be the last second of a UTC month, but first preference should be given to the end of December and June, and second preference to the end of March and September.
>
> 2.2 A positive leap-second begins at 23h 59m 60s and ends at 0h 0m 0s of the first day of the following month. In the case of a negative leap-second, 23h 59m 58s will be followed one second later by 0h 0m 0s of the first day of the following month (see Annex III).
>
> 2.3 The IERS should decide upon and announce the introduction of a leap-second, such an announcement to be made at least eight weeks in advance.

In practice:
2.1 A leap-second is the last second of December or June. While the ends of other months are in theory also permissible, only the ends of December or June have been used so far and there is no idication for this to change in the foreseeable future.

2.2 In practice: All leap-seconds to date have been only positive leap-seconds; there is no indication that a negative leap-second may become necessary in the foreseeable future.

2.3 The IERS has an established track record of announcing leap-seconds well in advance, typically by more than 5 months. It does so by releasing its "Bulletin C", which is circulated via emailing list and posted on the IERS Web site. The Bulletin is typically published within the first weeks of July or January to announce whether or not a leap-second will occur the following December or June respectively.

*/



