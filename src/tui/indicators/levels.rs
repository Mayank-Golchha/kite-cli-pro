use super::math::{finite, highest_slice, highs, lowest_slice, lows};
use super::types::{ColorChoice, IndicatorOutput, LineStyle, OutputLine, ParamValue};
use crate::tui::data::Candle;

fn level(name: &str, values: Vec<Option<f64>>, color: Option<ColorChoice>) -> OutputLine {
    OutputLine {
        name: name.to_string(),
        values,
        style: LineStyle::Dashed,
        color,
    }
}

pub fn compute(id: &str, params: &[ParamValue], candles: &[Candle]) -> Option<IndicatorOutput> {
    let n = candles.len();
    let lookback = params.first().map_or(50, ParamValue::as_usize).max(2);

    let out = match id {
        "pivot_standard" | "pivot_floor" => {
            let (p, r1, r2, r3, s1, s2, s3) = session_pivots(candles, PivotKind::Standard);
            let mut lines = vec![
                level("P", p, Some(ColorChoice::Yellow)),
                level("R1", r1, Some(ColorChoice::Red)),
                level("R2", r2, Some(ColorChoice::Red)),
                level("S1", s1, Some(ColorChoice::Green)),
                level("S2", s2, Some(ColorChoice::Green)),
            ];
            if id == "pivot_floor" {
                lines.push(level("R3", r3, Some(ColorChoice::Magenta)));
                lines.push(level("S3", s3, Some(ColorChoice::Cyan)));
            }
            IndicatorOutput {
                lines,
                ..Default::default()
            }
        }
        "pivot_camarilla" => {
            let (_, r1, r2, r3, s1, s2, s3) = session_pivots(candles, PivotKind::Camarilla);
            IndicatorOutput {
                lines: vec![
                    level("R1", r1, Some(ColorChoice::Red)),
                    level("R2", r2, Some(ColorChoice::Red)),
                    level("R3", r3, Some(ColorChoice::Magenta)),
                    level("S1", s1, Some(ColorChoice::Green)),
                    level("S2", s2, Some(ColorChoice::Green)),
                    level("S3", s3, Some(ColorChoice::Cyan)),
                ],
                ..Default::default()
            }
        }
        "pivot_woodie" => {
            let (p, r1, r2, _, s1, s2, _) = session_pivots(candles, PivotKind::Woodie);
            IndicatorOutput {
                lines: vec![
                    level("P", p, Some(ColorChoice::Yellow)),
                    level("R1", r1, Some(ColorChoice::Red)),
                    level("R2", r2, Some(ColorChoice::Red)),
                    level("S1", s1, Some(ColorChoice::Green)),
                    level("S2", s2, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "pivot_demark" => {
            let (p, r1, _, _, s1, _, _) = session_pivots(candles, PivotKind::DeMark);
            IndicatorOutput {
                lines: vec![
                    level("P", p, Some(ColorChoice::Yellow)),
                    level("R1", r1, Some(ColorChoice::Red)),
                    level("S1", s1, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "fib_retracement" => {
            let (hi, lo) = swing_range(candles, lookback);
            let fib = |ratio: f64| -> Vec<Option<f64>> {
                vec![
                    match (hi, lo) {
                        (Some(h), Some(l)) => finite(h - ratio * (h - l)),
                        _ => None,
                    };
                    n
                ]
            };
            IndicatorOutput {
                lines: vec![
                    level("0.236", fib(0.236), Some(ColorChoice::Muted)),
                    level("0.382", fib(0.382), Some(ColorChoice::Cyan)),
                    level("0.500", fib(0.500), Some(ColorChoice::Yellow)),
                    level("0.618", fib(0.618), Some(ColorChoice::Orange)),
                    level("0.786", fib(0.786), Some(ColorChoice::Magenta)),
                ],
                ..Default::default()
            }
        }
        "fib_extension" => {
            let (hi, lo) = swing_range(candles, lookback);
            let fib = |ratio: f64| -> Vec<Option<f64>> {
                vec![
                    match (hi, lo) {
                        (Some(h), Some(l)) => finite(l + ratio * (h - l)),
                        _ => None,
                    };
                    n
                ]
            };
            IndicatorOutput {
                lines: vec![
                    level("1.272", fib(1.272), Some(ColorChoice::Cyan)),
                    level("1.618", fib(1.618), Some(ColorChoice::Yellow)),
                    level("2.000", fib(2.000), Some(ColorChoice::Orange)),
                    level("2.618", fib(2.618), Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "prev_day_hl" => {
            let (hi, lo) = prev_period_hl(candles, PeriodKind::Day);
            IndicatorOutput {
                lines: vec![
                    level("PDH", hi, Some(ColorChoice::Red)),
                    level("PDL", lo, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "prev_week_hl" => {
            let (hi, lo) = prev_period_hl(candles, PeriodKind::Week);
            IndicatorOutput {
                lines: vec![
                    level("PWH", hi, Some(ColorChoice::Red)),
                    level("PWL", lo, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "prev_month_hl" => {
            let (hi, lo) = prev_period_hl(candles, PeriodKind::Month);
            IndicatorOutput {
                lines: vec![
                    level("PMH", hi, Some(ColorChoice::Red)),
                    level("PML", lo, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "opening_range" => {
            let bars = params.first().map_or(3, ParamValue::as_usize).max(1);
            let (hi, lo) = opening_range_hl(candles, bars);
            IndicatorOutput {
                lines: vec![
                    level("ORH", hi, Some(ColorChoice::Cyan)),
                    level("ORL", lo, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "price_channel_hl" => {
            let p = params.first().map_or(20, ParamValue::as_usize).max(1);
            let hi = highest_slice(&highs(candles), p);
            let lo = lowest_slice(&lows(candles), p);
            IndicatorOutput {
                lines: vec![
                    level("High", hi, Some(ColorChoice::Red)),
                    level("Low", lo, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        _ => return None,
    };
    Some(out)
}

#[derive(Clone, Copy)]
enum PivotKind {
    Standard,
    Camarilla,
    Woodie,
    DeMark,
}

#[allow(clippy::type_complexity)]
fn session_pivots(
    candles: &[Candle],
    kind: PivotKind,
) -> (
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
) {
    let n = candles.len();
    let mut p = vec![None; n];
    let mut r1 = vec![None; n];
    let mut r2 = vec![None; n];
    let mut r3 = vec![None; n];
    let mut s1 = vec![None; n];
    let mut s2 = vec![None; n];
    let mut s3 = vec![None; n];
    if n == 0 {
        return (p, r1, r2, r3, s1, s2, s3);
    }

    let mut cur_day = candles[0].date.date_naive();
    let mut day_o = candles[0].open;
    let mut day_h = candles[0].high;
    let mut day_l = candles[0].low;
    let mut day_c = candles[0].close;
    let mut prev_vals: Option<(f64, f64, f64, f64, f64, f64, f64)> = None;

    for (i, bar) in candles.iter().enumerate() {
        let d = bar.date.date_naive();
        if d != cur_day {
            prev_vals = Some(calc_pivot(kind, day_o, day_h, day_l, day_c, bar.open));
            cur_day = d;
            day_o = bar.open;
            day_h = bar.high;
            day_l = bar.low;
            day_c = bar.close;
        } else {
            day_h = day_h.max(bar.high);
            day_l = day_l.min(bar.low);
            day_c = bar.close;
        }
        if let Some((pv, rv1, rv2, rv3, sv1, sv2, sv3)) = prev_vals {
            p[i] = finite(pv);
            r1[i] = finite(rv1);
            r2[i] = finite(rv2);
            r3[i] = finite(rv3);
            s1[i] = finite(sv1);
            s2[i] = finite(sv2);
            s3[i] = finite(sv3);
        }
    }
    (p, r1, r2, r3, s1, s2, s3)
}

fn calc_pivot(
    kind: PivotKind,
    _o: f64,
    h: f64,
    l: f64,
    c: f64,
    next_o: f64,
) -> (f64, f64, f64, f64, f64, f64, f64) {
    let range = h - l;
    match kind {
        PivotKind::Standard => {
            let p = (h + l + c) / 3.0;
            let r1 = 2.0 * p - l;
            let s1 = 2.0 * p - h;
            let r2 = p + range;
            let s2 = p - range;
            let r3 = h + 2.0 * (p - l);
            let s3 = l - 2.0 * (h - p);
            (p, r1, r2, r3, s1, s2, s3)
        }
        PivotKind::Camarilla => {
            let p = (h + l + c) / 3.0;
            let r1 = c + range * 1.1 / 12.0;
            let r2 = c + range * 1.1 / 6.0;
            let r3 = c + range * 1.1 / 4.0;
            let s1 = c - range * 1.1 / 12.0;
            let s2 = c - range * 1.1 / 6.0;
            let s3 = c - range * 1.1 / 4.0;
            (p, r1, r2, r3, s1, s2, s3)
        }
        PivotKind::Woodie => {
            let p = (h + l + 2.0 * next_o) / 4.0;
            let r1 = 2.0 * p - l;
            let s1 = 2.0 * p - h;
            let r2 = p + range;
            let s2 = p - range;
            (p, r1, r2, r2, s1, s2, s2)
        }
        PivotKind::DeMark => {
            let x = if c < _o {
                h + 2.0 * l + c
            } else if c > _o {
                2.0 * h + l + c
            } else {
                h + l + 2.0 * c
            };
            let p = x / 4.0;
            let r1 = x / 2.0 - l;
            let s1 = x / 2.0 - h;
            (p, r1, r1, r1, s1, s1, s1)
        }
    }
}

fn swing_range(candles: &[Candle], lookback: usize) -> (Option<f64>, Option<f64>) {
    if candles.is_empty() {
        return (None, None);
    }
    let start = candles.len().saturating_sub(lookback);
    let slice = &candles[start..];
    let hi = slice
        .iter()
        .map(|c| c.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let lo = slice.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
    (finite(hi), finite(lo))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PeriodKind {
    Day,
    Week,
    Month,
}

fn period_id(bar: &Candle, kind: PeriodKind) -> String {
    match kind {
        PeriodKind::Day => bar.date.format("%Y-%m-%d").to_string(),
        PeriodKind::Week => bar.date.format("%G-%V").to_string(),
        PeriodKind::Month => bar.date.format("%Y-%m").to_string(),
    }
}

fn prev_period_hl(candles: &[Candle], kind: PeriodKind) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut hi_out = vec![None; n];
    let mut lo_out = vec![None; n];
    if n == 0 {
        return (hi_out, lo_out);
    }
    let mut cur_id = period_id(&candles[0], kind);
    let mut cur_h = candles[0].high;
    let mut cur_l = candles[0].low;
    let mut prev: Option<(f64, f64)> = None;

    for (i, bar) in candles.iter().enumerate() {
        let id = period_id(bar, kind);
        if id != cur_id {
            prev = Some((cur_h, cur_l));
            cur_id = id;
            cur_h = bar.high;
            cur_l = bar.low;
        } else {
            cur_h = cur_h.max(bar.high);
            cur_l = cur_l.min(bar.low);
        }
        if let Some((ph, pl)) = prev {
            hi_out[i] = finite(ph);
            lo_out[i] = finite(pl);
        }
    }
    (hi_out, lo_out)
}

fn opening_range_hl(candles: &[Candle], bars: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut hi_out = vec![None; n];
    let mut lo_out = vec![None; n];
    if n == 0 {
        return (hi_out, lo_out);
    }
    let mut cur_day = candles[0].date.date_naive();
    let mut count = 0usize;
    let mut or_h = f64::NEG_INFINITY;
    let mut or_l = f64::INFINITY;

    for (i, bar) in candles.iter().enumerate() {
        let d = bar.date.date_naive();
        if d != cur_day {
            cur_day = d;
            count = 0;
            or_h = f64::NEG_INFINITY;
            or_l = f64::INFINITY;
        }
        if count < bars {
            or_h = or_h.max(bar.high);
            or_l = or_l.min(bar.low);
            count += 1;
        }
        if count == bars {
            hi_out[i] = finite(or_h);
            lo_out[i] = finite(or_l);
        }
    }
    (hi_out, lo_out)
}
