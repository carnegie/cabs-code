#![warn(clippy::pedantic)]

use super::Pulse;

use crate::config::MinuteMarkStyle;

#[must_use] pub fn filter(mark: MinuteMarkStyle, window: &[Pulse]) -> Option<(i32, i32)> {
    match mark {
        MinuteMarkStyle::OneSecondMarkOverHalfRatePulses => one_sec_mark_on_half_rate(window),
        MinuteMarkStyle::OneSecondMark => one_sec_mark(window),
        MinuteMarkStyle::OneSecondMark2 => one_sec_mark2(window)
    }
}

#[must_use] pub fn delay(mark: MinuteMarkStyle) -> usize {
    match mark {
        MinuteMarkStyle::OneSecondMark | MinuteMarkStyle::OneSecondMarkOverHalfRatePulses => 0,
        MinuteMarkStyle::OneSecondMark2 => 1
    }
}


fn one_sec_mark_on_half_rate(window: &[Pulse]) -> Option<(i32, i32)> {
    const F: [(i32, i32); 4] = [
        (1, -1),
        (3,  1),
        (1,  3),
        (-1, 1)
    ];
    let w: &[Pulse; 4] = window.first_chunk()?;
    let mut sum = 0;
    for (pulse, coef) in w.iter().zip(F) {
        let weight = pulse.weight?;
        sum += weight.pos_weight * coef.0 - weight.neg_weight * coef.1;
    }
    Some((sum / 8, 0))
}


fn one_sec_mark(window: &[Pulse]) -> Option<(i32, i32)> {
    const F: [(i32, i32); 4] = [
        (-1, 0),
        ( 3, 0),
        (-1, 0),
        (-1, 0)
    ];
    let w: &[Pulse; 4] = window.first_chunk()?;
    let mut sum = 0;
    for (pulse, coef) in w.iter().zip(F) {
        let weight = pulse.weight?;
        sum += weight.pos_weight * coef.0 - weight.neg_weight * coef.1;
    }
    Some((sum / 8, 0))
}

fn one_sec_mark2(window: &[Pulse]) -> Option<(i32, i32)> {
    const F1: [(i32, i32); 4] = [
        (-1, -1),
        ( 4, -2),
        (-2, 4),
        (-1, -1)
    ];

    const F2: [(i32, i32); 4] = [
        (-1, -1),
        (-2, 4),
        (4, -2),
        (-1, -1)
    ];


    let w: &[Pulse; 4] = window.first_chunk()?;
    let mut sum = 0;
    for (pulse, coef) in w.iter().zip(F1) {
        let weight = pulse.weight?;
        sum += weight.pos_weight * coef.0 - weight.neg_weight * coef.1;
    }
    let result1 = sum / 8;
    let result1 = std::cmp::max(result1, 0);
    let result1 = result1 * result1;



    let w: &[Pulse; 4] = window.first_chunk()?;
    let mut sum = 0;
    for (pulse, coef) in w.iter().zip(F2) {
        let weight = pulse.weight?;
        sum += weight.pos_weight * coef.0 - weight.neg_weight * coef.1;
    }
    let result2 = sum / 8;
    let result2 = std::cmp::max(result2, 0);
    let result2 = result2 * result2;

    Some((result1, result2))
}
