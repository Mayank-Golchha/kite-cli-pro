use super::math::{closes, ema_opt, ema_slice, finite, sma_slice, to_f64, typical_prices, volumes};
use super::types::{ColorChoice, IndicatorOutput, LineStyle, OutputLine, ParamValue};
use crate::tui::data::Candle;

fn line(name: &str, values: Vec<Option<f64>>, color: Option<ColorChoice>) -> OutputLine {
    OutputLine {
        name: name.to_string(),
        values,
        style: LineStyle::Solid,
        color,
    }
}

fn hist(name: &str, values: Vec<Option<f64>>, color: Option<ColorChoice>) -> OutputLine {
    OutputLine {
        name: name.to_string(),
        values,
        style: LineStyle::Histogram,
        color,
    }
}

pub fn compute(id: &str, params: &[ParamValue], candles: &[Candle]) -> Option<IndicatorOutput> {
    let p0 = params.first().map_or(14, ParamValue::as_usize).max(1);
    let p1 = params.get(1).map_or(20, ParamValue::as_usize).max(1);
    let c = closes(candles);
    let v = volumes(candles);
    let n = candles.len();

    let out = match id {
        "obv" => IndicatorOutput {
            lines: vec![line("OBV", obv(candles), None)],
            ..Default::default()
        },
        "vwap" => IndicatorOutput {
            lines: vec![line("VWAP", session_vwap(candles), None)],
            ..Default::default()
        },
        "anchored_vwap" => {
            let anchor_offset = params.first().map_or(20, ParamValue::as_usize);
            let start = n.saturating_sub(anchor_offset.max(1));
            IndicatorOutput {
                lines: vec![line("AVWAP", anchored_vwap(candles, start), None)],
                ..Default::default()
            }
        }
        "mfi" => IndicatorOutput {
            lines: vec![line("MFI", mfi(candles, p0), None)],
            fixed_bounds: Some((0.0, 100.0)),
            error: None,
        },
        "cmf" => IndicatorOutput {
            lines: vec![line("CMF", cmf(candles, p0), None)],
            fixed_bounds: Some((-1.0, 1.0)),
            error: None,
        },
        "adl" => IndicatorOutput {
            lines: vec![line("ADL", adl(candles), None)],
            ..Default::default()
        },
        "chaikin_osc" => {
            let fast = params.first().map_or(3, ParamValue::as_usize).max(1);
            let slow = params.get(1).map_or(10, ParamValue::as_usize).max(1);
            let ad = adl(candles);
            let e_fast = ema_opt(&ad, fast);
            let e_slow = ema_opt(&ad, slow);
            let osc: Vec<Option<f64>> = e_fast
                .iter()
                .zip(&e_slow)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => finite(a - b),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("Chaikin Osc", osc, None)],
                ..Default::default()
            }
        }
        "force_index" => {
            let mut raw = vec![None; n];
            for i in 1..n {
                raw[i] = finite((c[i] - c[i - 1]) * v[i]);
            }
            IndicatorOutput {
                lines: vec![line("Force Index", ema_opt(&raw, p0), None)],
                ..Default::default()
            }
        }
        "eom" => {
            let mut raw = vec![None; n];
            for i in 1..n {
                let dm = (candles[i].high + candles[i].low) / 2.0
                    - (candles[i - 1].high + candles[i - 1].low) / 2.0;
                let hl = candles[i].high - candles[i].low;
                if hl > 1e-12 && v[i] > 0.0 {
                    let br = (v[i] / 100_000_000.0) / hl;
                    if br.abs() > 1e-12 {
                        raw[i] = finite(dm / br);
                    }
                }
            }
            IndicatorOutput {
                lines: vec![line("EOM", super::math::sma_opt(&raw, p0), None)],
                ..Default::default()
            }
        }
        "vroc" => {
            let mut out = vec![None; n];
            for i in p0..n {
                if v[i - p0] > 0.0 {
                    out[i] = finite(100.0 * (v[i] - v[i - p0]) / v[i - p0]);
                }
            }
            IndicatorOutput {
                lines: vec![line("VROC", out, None)],
                ..Default::default()
            }
        }
        "vol_sma" => IndicatorOutput {
            lines: vec![line("Vol SMA", sma_slice(&v, p0), None)],
            ..Default::default()
        },
        "vol_ema" => IndicatorOutput {
            lines: vec![line("Vol EMA", ema_slice(&v, p0), None)],
            ..Default::default()
        },
        "rvol" => {
            let avg = sma_slice(&v, p0);
            let out: Vec<Option<f64>> = v
                .iter()
                .zip(&avg)
                .map(|(&vol, a)| match a {
                    Some(a) if *a > 0.0 => finite(vol / a),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![hist("RVOL", out, None)],
                ..Default::default()
            }
        }
        "pvt" => {
            let mut out = vec![None; n];
            if n > 0 {
                let mut acc = 0.0;
                out[0] = Some(0.0);
                for i in 1..n {
                    if c[i - 1].abs() > 1e-12 {
                        acc += v[i] * (c[i] - c[i - 1]) / c[i - 1];
                    }
                    out[i] = finite(acc);
                }
            }
            IndicatorOutput {
                lines: vec![line("PVT", out, None)],
                ..Default::default()
            }
        }
        "nvi" => {
            let mut out = vec![None; n];
            if n > 0 {
                let mut acc = 1000.0;
                out[0] = Some(acc);
                for i in 1..n {
                    if v[i] < v[i - 1] && c[i - 1].abs() > 1e-12 {
                        acc *= 1.0 + (c[i] - c[i - 1]) / c[i - 1];
                    }
                    out[i] = finite(acc);
                }
            }
            IndicatorOutput {
                lines: vec![line("NVI", out, None)],
                ..Default::default()
            }
        }
        "pvi" => {
            let mut out = vec![None; n];
            if n > 0 {
                let mut acc = 1000.0;
                out[0] = Some(acc);
                for i in 1..n {
                    if v[i] > v[i - 1] && c[i - 1].abs() > 1e-12 {
                        acc *= 1.0 + (c[i] - c[i - 1]) / c[i - 1];
                    }
                    out[i] = finite(acc);
                }
            }
            IndicatorOutput {
                lines: vec![line("PVI", out, None)],
                ..Default::default()
            }
        }
        "vol_osc" => {
            let fast = params.first().map_or(5, ParamValue::as_usize).max(1);
            let slow = params.get(1).map_or(10, ParamValue::as_usize).max(1);
            let ef = ema_slice(&v, fast);
            let es = ema_slice(&v, slow);
            let out: Vec<Option<f64>> = ef
                .iter()
                .zip(&es)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) if *b > 1e-12 => finite(100.0 * (a - b) / b),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("Vol Osc", out, None)],
                ..Default::default()
            }
        }
        "money_flow" => {
            let tp = typical_prices(candles);
            let out: Vec<Option<f64>> = tp
                .iter()
                .zip(&v)
                .map(|(&p, &vol)| finite(p * vol))
                .collect();
            IndicatorOutput {
                lines: vec![hist("Money Flow", out, None)],
                ..Default::default()
            }
        }
        "klinger" => {
            let fast = params.first().map_or(34, ParamValue::as_usize).max(1);
            let slow = params.get(1).map_or(55, ParamValue::as_usize).max(1);
            let sig_len = p1.min(13).max(1);
            let (kvo, sig) = klinger(candles, fast, slow, sig_len);
            IndicatorOutput {
                lines: vec![
                    line("KVO", kvo, Some(ColorChoice::Cyan)),
                    line("Signal", sig, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "vol_profile" => {
            let bins = params
                .first()
                .map_or(24, ParamValue::as_usize)
                .clamp(4, 100);
            let (poc, vah, val) = volume_profile_levels(candles, bins);
            IndicatorOutput {
                lines: vec![
                    line("POC", vec![poc; n], Some(ColorChoice::Yellow)),
                    OutputLine {
                        name: "VAH".to_string(),
                        values: vec![vah; n],
                        style: LineStyle::Dashed,
                        color: Some(ColorChoice::Cyan),
                    },
                    OutputLine {
                        name: "VAL".to_string(),
                        values: vec![val; n],
                        style: LineStyle::Dashed,
                        color: Some(ColorChoice::Cyan),
                    },
                ],
                ..Default::default()
            }
        }
        _ => return None,
    };
    Some(out)
}

fn obv(candles: &[Candle]) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n == 0 {
        return out;
    }
    let mut acc = 0.0;
    out[0] = Some(0.0);
    for i in 1..n {
        #[expect(clippy::cast_precision_loss)]
        let vol = candles[i].volume as f64;
        if candles[i].close > candles[i - 1].close {
            acc += vol;
        } else if candles[i].close < candles[i - 1].close {
            acc -= vol;
        }
        out[i] = finite(acc);
    }
    out
}

fn session_vwap(candles: &[Candle]) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    let mut cum_pv = 0.0;
    let mut cum_v = 0.0;
    let mut prev_day = None;
    for (i, bar) in candles.iter().enumerate() {
        let day = bar.date.date_naive();
        if prev_day != Some(day) {
            cum_pv = 0.0;
            cum_v = 0.0;
            prev_day = Some(day);
        }
        let tp = (bar.high + bar.low + bar.close) / 3.0;
        #[expect(clippy::cast_precision_loss)]
        let vol = bar.volume as f64;
        cum_pv += tp * vol;
        cum_v += vol;
        if cum_v > 0.0 {
            out[i] = finite(cum_pv / cum_v);
        }
    }
    out
}

fn anchored_vwap(candles: &[Candle], start: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    let mut cum_pv = 0.0;
    let mut cum_v = 0.0;
    for (i, bar) in candles.iter().enumerate().skip(start) {
        let tp = (bar.high + bar.low + bar.close) / 3.0;
        #[expect(clippy::cast_precision_loss)]
        let vol = bar.volume as f64;
        cum_pv += tp * vol;
        cum_v += vol;
        if cum_v > 0.0 {
            out[i] = finite(cum_pv / cum_v);
        }
    }
    out
}

fn mfi(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if period == 0 || n <= period {
        return out;
    }
    let tp = typical_prices(candles);
    let v = volumes(candles);
    let mut pos = vec![0.0; n];
    let mut neg = vec![0.0; n];
    for i in 1..n {
        let mf = tp[i] * v[i];
        if tp[i] > tp[i - 1] {
            pos[i] = mf;
        } else if tp[i] < tp[i - 1] {
            neg[i] = mf;
        }
    }
    for i in period..n {
        let p_sum: f64 = pos[i + 1 - period..=i].iter().sum();
        let n_sum: f64 = neg[i + 1 - period..=i].iter().sum();
        if n_sum <= 1e-12 && p_sum <= 1e-12 {
            out[i] = None;
        } else if n_sum <= 1e-12 {
            out[i] = Some(100.0);
        } else {
            let mr = p_sum / n_sum;
            out[i] = finite(100.0 - 100.0 / (1.0 + mr));
        }
    }
    out
}

fn cmf(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if period == 0 || n < period {
        return out;
    }
    let v = volumes(candles);
    let mfv: Vec<f64> = candles
        .iter()
        .zip(&v)
        .map(|(b, &vol)| {
            let range = b.high - b.low;
            if range > 1e-12 {
                ((b.close - b.low) - (b.high - b.close)) / range * vol
            } else {
                0.0
            }
        })
        .collect();
    for i in (period - 1)..n {
        let v_sum: f64 = v[i + 1 - period..=i].iter().sum();
        if v_sum > 1e-12 {
            let m_sum: f64 = mfv[i + 1 - period..=i].iter().sum();
            out[i] = finite(m_sum / v_sum);
        }
    }
    out
}

fn adl(candles: &[Candle]) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    let mut acc = 0.0;
    for (i, b) in candles.iter().enumerate() {
        let range = b.high - b.low;
        #[expect(clippy::cast_precision_loss)]
        let vol = b.volume as f64;
        if range > 1e-12 {
            let mfm = ((b.close - b.low) - (b.high - b.close)) / range;
            acc += mfm * vol;
        }
        out[i] = finite(acc);
    }
    out
}

fn klinger(
    candles: &[Candle],
    fast: usize,
    slow: usize,
    sig: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    if n < 2 {
        return (vec![None; n], vec![None; n]);
    }
    let mut vf = vec![None; n];
    for i in 1..n {
        let hlc = candles[i].high + candles[i].low + candles[i].close;
        let prev_hlc = candles[i - 1].high + candles[i - 1].low + candles[i - 1].close;
        let dir = if hlc >= prev_hlc { 1.0 } else { -1.0 };
        #[expect(clippy::cast_precision_loss)]
        let vol = candles[i].volume as f64;
        vf[i] = finite(vol * dir);
    }
    let ef = ema_opt(&vf, fast);
    let es = ema_opt(&vf, slow);
    let kvo: Vec<Option<f64>> = ef
        .iter()
        .zip(&es)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => finite(a - b),
            _ => None,
        })
        .collect();
    let signal = ema_opt(&kvo, sig);
    (kvo, signal)
}

fn volume_profile_levels(
    candles: &[Candle],
    bins: usize,
) -> (Option<f64>, Option<f64>, Option<f64>) {
    if candles.is_empty() || bins == 0 {
        return (None, None, None);
    }
    let lo = candles.iter().map(|c| c.low).fold(f64::INFINITY, f64::min);
    let hi = candles
        .iter()
        .map(|c| c.high)
        .fold(f64::NEG_INFINITY, f64::max);
    if !lo.is_finite() || !hi.is_finite() || (hi - lo).abs() < 1e-12 {
        return (finite(lo), finite(hi), finite(lo));
    }
    let step = (hi - lo) / to_f64(bins);
    let mut hist = vec![0.0; bins];
    let mut total_vol = 0.0;
    for bar in candles {
        let tp = (bar.high + bar.low + bar.close) / 3.0;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let idx = (((tp - lo) / step).floor() as usize).min(bins - 1);
        #[expect(clippy::cast_precision_loss)]
        let vol = bar.volume as f64;
        hist[idx] += vol;
        total_vol += vol;
    }
    let poc_idx = hist
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map_or(0, |(i, _)| i);
    let poc = lo + (to_f64(poc_idx) + 0.5) * step;

    let target = total_vol * 0.70;
    let mut acc = hist[poc_idx];
    let mut low_i = poc_idx;
    let mut high_i = poc_idx;
    while acc < target && (low_i > 0 || high_i + 1 < bins) {
        let left = if low_i > 0 { hist[low_i - 1] } else { -1.0 };
        let right = if high_i + 1 < bins {
            hist[high_i + 1]
        } else {
            -1.0
        };
        if left >= right && low_i > 0 {
            low_i -= 1;
            acc += hist[low_i];
        } else if high_i + 1 < bins {
            high_i += 1;
            acc += hist[high_i];
        } else {
            break;
        }
    }
    let vah = lo + to_f64(high_i + 1) * step;
    let val = lo + to_f64(low_i) * step;
    (finite(poc), finite(vah), finite(val))
}
