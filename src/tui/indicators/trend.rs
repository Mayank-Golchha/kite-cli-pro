use super::math::{
    atr_slice, closes, ema_opt, ema_slice, finite, highest_slice, highs, linreg_slice,
    lowest_slice, lows, rma_opt, rma_slice, sma_opt, sma_slice, to_f64, true_range_slice, volumes,
    wma_opt, wma_slice,
};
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

fn band(name: &str, values: Vec<Option<f64>>, color: Option<ColorChoice>) -> OutputLine {
    OutputLine {
        name: name.to_string(),
        values,
        style: LineStyle::Dashed,
        color,
    }
}

pub fn compute(id: &str, params: &[ParamValue], candles: &[Candle]) -> Option<IndicatorOutput> {
    let p0 = params.first().map_or(20, ParamValue::as_usize).max(1);
    let p1 = params.get(1).map_or(10, ParamValue::as_usize).max(1);
    let f1 = params.get(1).map_or(2.0, ParamValue::as_f64);
    let c = closes(candles);
    let n = candles.len();

    let out = match id {
        "sma" => IndicatorOutput {
            lines: vec![line("SMA", sma_slice(&c, p0), None)],
            ..Default::default()
        },
        "ema" => IndicatorOutput {
            lines: vec![line("EMA", ema_slice(&c, p0), None)],
            ..Default::default()
        },
        "wma" => IndicatorOutput {
            lines: vec![line("WMA", wma_slice(&c, p0), None)],
            ..Default::default()
        },
        "vwma" => IndicatorOutput {
            lines: vec![line("VWMA", vwma(candles, p0), None)],
            ..Default::default()
        },
        "hma" => IndicatorOutput {
            lines: vec![line("HMA", hma(&c, p0), None)],
            ..Default::default()
        },
        "dema" => IndicatorOutput {
            lines: vec![line("DEMA", dema(&c, p0), None)],
            ..Default::default()
        },
        "tema" => IndicatorOutput {
            lines: vec![line("TEMA", tema(&c, p0), None)],
            ..Default::default()
        },
        "zlema" => IndicatorOutput {
            lines: vec![line("ZLEMA", zlema(&c, p0), None)],
            ..Default::default()
        },
        "kama" => IndicatorOutput {
            lines: vec![line("KAMA", kama(&c, p0, 2, 30), None)],
            ..Default::default()
        },
        "alma" => {
            let offset = params.get(1).map_or(0.85, ParamValue::as_f64);
            let sigma = params.get(2).map_or(6.0, ParamValue::as_f64);
            IndicatorOutput {
                lines: vec![line("ALMA", alma(&c, p0, offset, sigma), None)],
                ..Default::default()
            }
        }
        "smma" => IndicatorOutput {
            lines: vec![line("SMMA", rma_slice(&c, p0), None)],
            ..Default::default()
        },
        "t3" => {
            let vfactor = params.get(1).map_or(0.7, ParamValue::as_f64);
            IndicatorOutput {
                lines: vec![line("T3", t3(&c, p0, vfactor), None)],
                ..Default::default()
            }
        }
        "mcginley" => IndicatorOutput {
            lines: vec![line("McGinley", mcginley(&c, p0), None)],
            ..Default::default()
        },
        "frama" => IndicatorOutput {
            lines: vec![line("FRAMA", frama(candles, p0), None)],
            ..Default::default()
        },
        "vidya" => IndicatorOutput {
            lines: vec![line("VIDYA", vidya(&c, p0, p1), None)],
            ..Default::default()
        },
        "supertrend" => {
            let mult = if params.get(1).is_some() { f1 } else { 3.0 };
            let (st, dir) = supertrend(candles, p0, mult);
            let up: Vec<Option<f64>> = st
                .iter()
                .zip(&dir)
                .map(|(&v, &d)| if d > 0 { v } else { None })
                .collect();
            let dn: Vec<Option<f64>> = st
                .iter()
                .zip(&dir)
                .map(|(&v, &d)| if d < 0 { v } else { None })
                .collect();
            IndicatorOutput {
                lines: vec![
                    line("Supertrend Up", up, Some(ColorChoice::Green)),
                    line("Supertrend Down", dn, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "ichimoku" => {
            let conv = params.first().map_or(9, ParamValue::as_usize).max(1);
            let base = params.get(1).map_or(26, ParamValue::as_usize).max(1);
            let span_b = params.get(2).map_or(52, ParamValue::as_usize).max(1);
            let (tenkan, kijun, senkou_a, senkou_b, chikou) = ichimoku(candles, conv, base, span_b);
            IndicatorOutput {
                lines: vec![
                    line("Tenkan", tenkan, Some(ColorChoice::Cyan)),
                    line("Kijun", kijun, Some(ColorChoice::Red)),
                    band("Senkou A", senkou_a, Some(ColorChoice::Green)),
                    band("Senkou B", senkou_b, Some(ColorChoice::Orange)),
                    OutputLine {
                        name: "Chikou".to_string(),
                        values: chikou,
                        style: LineStyle::Dotted,
                        color: Some(ColorChoice::Magenta),
                    },
                ],
                ..Default::default()
            }
        }
        "psar" => {
            let step = params.first().map_or(0.02, ParamValue::as_f64);
            let max_af = params.get(1).map_or(0.2, ParamValue::as_f64);
            IndicatorOutput {
                lines: vec![OutputLine {
                    name: "PSAR".to_string(),
                    values: psar(candles, step, max_af),
                    style: LineStyle::Dotted,
                    color: None,
                }],
                ..Default::default()
            }
        }
        "adx" => {
            let (adx_v, plus_di, minus_di) = adx(candles, p0);
            IndicatorOutput {
                lines: vec![
                    line("ADX", adx_v, Some(ColorChoice::Yellow)),
                    line("+DI", plus_di, Some(ColorChoice::Green)),
                    line("-DI", minus_di, Some(ColorChoice::Red)),
                ],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        "aroon" => {
            let (up, dn) = aroon(candles, p0);
            IndicatorOutput {
                lines: vec![
                    line("Aroon Up", up, Some(ColorChoice::Green)),
                    line("Aroon Down", dn, Some(ColorChoice::Red)),
                ],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        "vortex" => {
            let (vip, vin) = vortex(candles, p0);
            IndicatorOutput {
                lines: vec![
                    line("VI+", vip, Some(ColorChoice::Green)),
                    line("VI-", vin, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "linreg" => IndicatorOutput {
            lines: vec![line("LinReg", linreg_slice(&c, p0), None)],
            ..Default::default()
        },
        "donchian" => {
            let h = highs(candles);
            let l = lows(candles);
            let upper = highest_slice(&h, p0);
            let lower = lowest_slice(&l, p0);
            let mid: Vec<Option<f64>> = upper
                .iter()
                .zip(&lower)
                .map(|(u, l)| match (u, l) {
                    (Some(u), Some(l)) => finite((u + l) / 2.0),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![
                    band("Upper", upper, Some(ColorChoice::Cyan)),
                    line("Middle", mid, Some(ColorChoice::Muted)),
                    band("Lower", lower, Some(ColorChoice::Cyan)),
                ],
                ..Default::default()
            }
        }
        "keltner" => {
            let mult = if params.get(1).is_some() { f1 } else { 2.0 };
            let mid = ema_slice(&c, p0);
            let atr = atr_slice(candles, p0);
            let mut upper = vec![None; n];
            let mut lower = vec![None; n];
            for i in 0..n {
                if let (Some(m), Some(a)) = (mid[i], atr[i]) {
                    upper[i] = finite(m + mult * a);
                    lower[i] = finite(m - mult * a);
                }
            }
            IndicatorOutput {
                lines: vec![
                    line("Middle", mid, None),
                    band("Upper", upper, Some(ColorChoice::Muted)),
                    band("Lower", lower, Some(ColorChoice::Muted)),
                ],
                ..Default::default()
            }
        }
        "ma_ribbon" => {
            let base = p0;
            IndicatorOutput {
                lines: vec![
                    line("EMA 1", ema_slice(&c, base), Some(ColorChoice::Green)),
                    line("EMA 2", ema_slice(&c, base * 2), Some(ColorChoice::Cyan)),
                    line("EMA 3", ema_slice(&c, base * 3), Some(ColorChoice::Yellow)),
                    line("EMA 4", ema_slice(&c, base * 4), Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        _ => return None,
    };
    Some(out)
}

fn vwma(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    if period == 0 || candles.len() < period {
        return out;
    }
    let c = closes(candles);
    let v = volumes(candles);
    for i in (period - 1)..candles.len() {
        let mut pv = 0.0;
        let mut vs = 0.0;
        for j in (i + 1 - period)..=i {
            pv += c[j] * v[j];
            vs += v[j];
        }
        if vs > 0.0 {
            out[i] = finite(pv / vs);
        }
    }
    out
}

fn hma(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    if period == 0 || closes.len() < period {
        return vec![None; closes.len()];
    }
    let half = (period / 2).max(1);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let sqrt_p = (to_f64(period).sqrt().round() as usize).max(1);
    let wma_half = wma_slice(closes, half);
    let wma_full = wma_slice(closes, period);
    let diff: Vec<Option<f64>> = wma_half
        .iter()
        .zip(&wma_full)
        .map(|(h, f)| match (h, f) {
            (Some(h), Some(f)) => finite(2.0 * h - f),
            _ => None,
        })
        .collect();
    wma_opt(&diff, sqrt_p)
}

fn dema(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let e1 = ema_slice(closes, period);
    let e2 = ema_opt(&e1, period);
    e1.iter()
        .zip(&e2)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => finite(2.0 * a - b),
            _ => None,
        })
        .collect()
}

fn tema(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let e1 = ema_slice(closes, period);
    let e2 = ema_opt(&e1, period);
    let e3 = ema_opt(&e2, period);
    e1.iter()
        .zip(&e2)
        .zip(&e3)
        .map(|((a, b), c)| match (a, b, c) {
            (Some(a), Some(b), Some(c)) => finite(3.0 * a - 3.0 * b + c),
            _ => None,
        })
        .collect()
}

fn zlema(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    if period == 0 || closes.len() < period {
        return vec![None; closes.len()];
    }
    let lag = (period.saturating_sub(1)) / 2;
    let adjusted: Vec<f64> = closes
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if i >= lag {
                c + (c - closes[i - lag])
            } else {
                c
            }
        })
        .collect();
    ema_slice(&adjusted, period)
}

fn kama(closes: &[f64], period: usize, fast: usize, slow: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    if period == 0 || closes.len() <= period {
        return out;
    }
    let fast_sc = 2.0 / (to_f64(fast) + 1.0);
    let slow_sc = 2.0 / (to_f64(slow) + 1.0);
    let mut prev = closes[period - 1];
    out[period - 1] = finite(prev);
    for i in period..closes.len() {
        let change = (closes[i] - closes[i - period]).abs();
        let volatility: f64 = closes[i + 1 - period..=i]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .sum();
        let er = if volatility > 0.0 {
            (change / volatility).min(1.0)
        } else {
            0.0
        };
        let sc = (er * (fast_sc - slow_sc) + slow_sc).powi(2);
        prev = prev + sc * (closes[i] - prev);
        out[i] = finite(prev);
    }
    out
}

fn alma(closes: &[f64], period: usize, offset: f64, sigma: f64) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    if period == 0 || closes.len() < period || sigma <= 0.0 {
        return out;
    }
    let m = offset * (to_f64(period) - 1.0);
    let s = to_f64(period) / sigma;
    let weights: Vec<f64> = (0..period)
        .map(|i| {
            let d = to_f64(i) - m;
            (-(d * d) / (2.0 * s * s)).exp()
        })
        .collect();
    let norm: f64 = weights.iter().sum();
    if norm <= 0.0 {
        return out;
    }
    for i in (period - 1)..closes.len() {
        let val: f64 = closes[i + 1 - period..=i]
            .iter()
            .zip(&weights)
            .map(|(&c, &w)| c * w)
            .sum();
        out[i] = finite(val / norm);
    }
    out
}

fn t3(closes: &[f64], period: usize, vfactor: f64) -> Vec<Option<f64>> {
    let v = vfactor.clamp(0.0, 1.0);
    let e1 = ema_slice(closes, period);
    let e2 = ema_opt(&e1, period);
    let e3 = ema_opt(&e2, period);
    let e4 = ema_opt(&e3, period);
    let e5 = ema_opt(&e4, period);
    let e6 = ema_opt(&e5, period);
    let c1 = -v * v * v;
    let c2 = 3.0 * v * v + 3.0 * v * v * v;
    let c3 = -6.0 * v * v - 3.0 * v - 3.0 * v * v * v;
    let c4 = 1.0 + 3.0 * v + v * v * v + 3.0 * v * v;
    (0..closes.len())
        .map(|i| match (e3[i], e4[i], e5[i], e6[i]) {
            (Some(x3), Some(x4), Some(x5), Some(x6)) => {
                finite(c1 * x6 + c2 * x5 + c3 * x4 + c4 * x3)
            }
            _ => None,
        })
        .collect()
}

fn mcginley(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    if period == 0 || closes.is_empty() {
        return out;
    }
    let pf = to_f64(period);
    let mut prev = closes[0];
    out[0] = finite(prev);
    for (i, &c) in closes.iter().enumerate().skip(1) {
        if prev > 0.0 && c > 0.0 {
            let ratio = (c / prev).powi(4);
            prev = prev + (c - prev) / (pf * ratio).max(1.0);
        } else {
            prev = c;
        }
        out[i] = finite(prev);
    }
    out
}

fn frama(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    let p = (period / 2 * 2).max(2);
    if candles.len() < p {
        return out;
    }
    let half = p / 2;
    let mut prev = candles[p - 1].close;
    out[p - 1] = finite(prev);
    for i in p..candles.len() {
        let h_all = candles[i + 1 - p..=i]
            .iter()
            .map(|c| c.high)
            .fold(f64::NEG_INFINITY, f64::max);
        let l_all = candles[i + 1 - p..=i]
            .iter()
            .map(|c| c.low)
            .fold(f64::INFINITY, f64::min);
        let h1 = candles[i + 1 - p..=i - half]
            .iter()
            .map(|c| c.high)
            .fold(f64::NEG_INFINITY, f64::max);
        let l1 = candles[i + 1 - p..=i - half]
            .iter()
            .map(|c| c.low)
            .fold(f64::INFINITY, f64::min);
        let h2 = candles[i + 1 - half..=i]
            .iter()
            .map(|c| c.high)
            .fold(f64::NEG_INFINITY, f64::max);
        let l2 = candles[i + 1 - half..=i]
            .iter()
            .map(|c| c.low)
            .fold(f64::INFINITY, f64::min);

        let n1 = (h1 - l1) / to_f64(half);
        let n2 = (h2 - l2) / to_f64(half);
        let n3 = (h_all - l_all) / to_f64(p);
        let d = if n1 > 0.0 && n2 > 0.0 && n3 > 0.0 {
            ((n1 + n2).ln() - n3.ln()) / std::f64::consts::LN_2
        } else {
            1.0
        };
        let alpha = (-4.6 * (d - 1.0)).exp().clamp(0.01, 1.0);
        prev = alpha * candles[i].close + (1.0 - alpha) * prev;
        out[i] = finite(prev);
    }
    out
}

fn vidya(closes: &[f64], cmo_period: usize, ema_period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    if cmo_period == 0 || ema_period == 0 || closes.len() <= cmo_period {
        return out;
    }
    let sc = 2.0 / (to_f64(ema_period) + 1.0);
    let mut prev = closes[cmo_period];
    out[cmo_period] = finite(prev);
    for i in (cmo_period + 1)..closes.len() {
        let mut up = 0.0;
        let mut dn = 0.0;
        for j in (i + 1 - cmo_period)..=i {
            let diff = closes[j] - closes[j - 1];
            if diff > 0.0 {
                up += diff;
            } else {
                dn -= diff;
            }
        }
        let cmo = if up + dn > 0.0 {
            ((up - dn) / (up + dn)).abs()
        } else {
            0.0
        };
        let alpha = sc * cmo;
        prev = alpha * closes[i] + (1.0 - alpha) * prev;
        out[i] = finite(prev);
    }
    out
}

pub fn supertrend(candles: &[Candle], period: usize, mult: f64) -> (Vec<Option<f64>>, Vec<i8>) {
    let n = candles.len();
    let mut out = vec![None; n];
    let mut dir = vec![0i8; n];
    let atr = atr_slice(candles, period);
    let mut final_upper = vec![0.0; n];
    let mut final_lower = vec![0.0; n];
    let mut started = false;

    for i in 0..n {
        let Some(a) = atr[i] else { continue };
        let hl2 = (candles[i].high + candles[i].low) / 2.0;
        let basic_upper = hl2 + mult * a;
        let basic_lower = hl2 - mult * a;
        if !started {
            final_upper[i] = basic_upper;
            final_lower[i] = basic_lower;
            dir[i] = 1;
            out[i] = finite(final_lower[i]);
            started = true;
            continue;
        }
        let prev_close = candles[i - 1].close;
        final_upper[i] = if basic_upper < final_upper[i - 1] || prev_close > final_upper[i - 1] {
            basic_upper
        } else {
            final_upper[i - 1]
        };
        final_lower[i] = if basic_lower > final_lower[i - 1] || prev_close < final_lower[i - 1] {
            basic_lower
        } else {
            final_lower[i - 1]
        };
        let prev_dir = dir[i - 1];
        dir[i] = if prev_dir == -1 && candles[i].close > final_upper[i] {
            1
        } else if prev_dir == 1 && candles[i].close < final_lower[i] {
            -1
        } else {
            prev_dir
        };
        out[i] = finite(if dir[i] > 0 {
            final_lower[i]
        } else {
            final_upper[i]
        });
    }
    (out, dir)
}

#[allow(clippy::type_complexity)]
fn ichimoku(
    candles: &[Candle],
    conv: usize,
    base: usize,
    span_b_len: usize,
) -> (
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<Option<f64>>,
) {
    let n = candles.len();
    let h = highs(candles);
    let l = lows(candles);
    let midpoint = |p: usize| -> Vec<Option<f64>> {
        let hi = highest_slice(&h, p);
        let lo = lowest_slice(&l, p);
        hi.iter()
            .zip(&lo)
            .map(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => finite((a + b) / 2.0),
                _ => None,
            })
            .collect()
    };
    let tenkan = midpoint(conv);
    let kijun = midpoint(base);
    let mut senkou_a = vec![None; n];
    let mut senkou_b = vec![None; n];
    let raw_span_b = midpoint(span_b_len);
    for i in 0..n {
        if i >= base {
            if let (Some(t), Some(k)) = (tenkan[i - base], kijun[i - base]) {
                senkou_a[i] = finite((t + k) / 2.0);
            }
            senkou_b[i] = raw_span_b[i - base];
        }
    }
    let mut chikou = vec![None; n];
    for i in 0..n {
        if i + base < n {
            chikou[i] = finite(candles[i + base].close);
        }
    }
    (tenkan, kijun, senkou_a, senkou_b, chikou)
}

fn psar(candles: &[Candle], step: f64, max_af: f64) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n < 2 {
        return out;
    }
    let mut bull = candles[1].close >= candles[0].close;
    let mut af = step.clamp(0.001, 0.2);
    let max_af = max_af.max(af);
    let mut sar = if bull {
        candles[0].low
    } else {
        candles[0].high
    };
    let mut ep = if bull {
        candles[1].high
    } else {
        candles[1].low
    };
    out[1] = finite(sar);

    for i in 2..n {
        let prev_sar = sar;
        sar = prev_sar + af * (ep - prev_sar);
        if bull {
            sar = sar.min(candles[i - 1].low).min(candles[i - 2].low);
            if candles[i].low < sar {
                bull = false;
                sar = ep;
                ep = candles[i].low;
                af = step.clamp(0.001, 0.2);
            } else if candles[i].high > ep {
                ep = candles[i].high;
                af = (af + step).min(max_af);
            }
        } else {
            sar = sar.max(candles[i - 1].high).max(candles[i - 2].high);
            if candles[i].high > sar {
                bull = true;
                sar = ep;
                ep = candles[i].high;
                af = step.clamp(0.001, 0.2);
            } else if candles[i].low < ep {
                ep = candles[i].low;
                af = (af + step).min(max_af);
            }
        }
        out[i] = finite(sar);
    }
    out
}

fn adx(
    candles: &[Candle],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    if period == 0 || n <= period {
        return (vec![None; n], vec![None; n], vec![None; n]);
    }
    let tr = true_range_slice(candles);
    let mut plus_dm = vec![None; n];
    let mut minus_dm = vec![None; n];
    for i in 1..n {
        let up_move = candles[i].high - candles[i - 1].high;
        let dn_move = candles[i - 1].low - candles[i].low;
        plus_dm[i] = Some(if up_move > dn_move && up_move > 0.0 {
            up_move
        } else {
            0.0
        });
        minus_dm[i] = Some(if dn_move > up_move && dn_move > 0.0 {
            dn_move
        } else {
            0.0
        });
    }
    let atr = rma_opt(&tr, period);
    let sm_plus = rma_opt(&plus_dm, period);
    let sm_minus = rma_opt(&minus_dm, period);
    let mut plus_di = vec![None; n];
    let mut minus_di = vec![None; n];
    let mut dx = vec![None; n];
    for i in 0..n {
        if let (Some(a), Some(p), Some(m)) = (atr[i], sm_plus[i], sm_minus[i])
            && a > 0.0
        {
            let pdi = 100.0 * p / a;
            let mdi = 100.0 * m / a;
            plus_di[i] = finite(pdi);
            minus_di[i] = finite(mdi);
            if pdi + mdi > 0.0 {
                dx[i] = finite(100.0 * (pdi - mdi).abs() / (pdi + mdi));
            }
        }
    }
    let adx_v = rma_opt(&dx, period);
    (adx_v, plus_di, minus_di)
}

fn aroon(candles: &[Candle], period: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut up = vec![None; n];
    let mut dn = vec![None; n];
    if period == 0 || n <= period {
        return (up, dn);
    }
    let pf = to_f64(period);
    for i in period..n {
        let window = &candles[i - period..=i];
        let mut max_idx = 0;
        let mut min_idx = 0;
        for (idx, c) in window.iter().enumerate() {
            if c.high >= window[max_idx].high {
                max_idx = idx;
            }
            if c.low <= window[min_idx].low {
                min_idx = idx;
            }
        }
        up[i] = finite(100.0 * to_f64(max_idx) / pf);
        dn[i] = finite(100.0 * to_f64(min_idx) / pf);
    }
    (up, dn)
}

fn vortex(candles: &[Candle], period: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut vip = vec![None; n];
    let mut vin = vec![None; n];
    if period == 0 || n <= period {
        return (vip, vin);
    }
    let tr = true_range_slice(candles);
    for i in period..n {
        let mut vm_plus = 0.0;
        let mut vm_minus = 0.0;
        let mut tr_sum = 0.0;
        for j in (i + 1 - period)..=i {
            vm_plus += (candles[j].high - candles[j - 1].low).abs();
            vm_minus += (candles[j].low - candles[j - 1].high).abs();
            tr_sum += tr[j].unwrap_or(0.0);
        }
        if tr_sum > 0.0 {
            vip[i] = finite(vm_plus / tr_sum);
            vin[i] = finite(vm_minus / tr_sum);
        }
    }
    (vip, vin)
}

pub fn sma_opt_pub(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    sma_opt(values, period)
}
