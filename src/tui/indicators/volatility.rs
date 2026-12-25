use super::math::{
    atr_slice, closes, ema_opt, ema_slice, finite, highest_slice, highs, lowest_slice, lows,
    rma_opt, sma_slice, stddev_slice, to_f64, true_range_slice,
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
    let p0 = params.first().map_or(14, ParamValue::as_usize).max(1);
    let f1 = params.get(1).map_or(2.0, ParamValue::as_f64);
    let c = closes(candles);
    let n = candles.len();

    let out = match id {
        "atr" => IndicatorOutput {
            lines: vec![line("ATR", atr_slice(candles, p0), None)],
            ..Default::default()
        },
        "natr" => {
            let atr = atr_slice(candles, p0);
            let out: Vec<Option<f64>> = atr
                .iter()
                .zip(&c)
                .map(|(a, &close)| match a {
                    Some(a) if close.abs() > 1e-12 => finite(100.0 * a / close),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("NATR", out, None)],
                ..Default::default()
            }
        }
        "bollinger" => {
            let period = params.first().map_or(20, ParamValue::as_usize).max(1);
            let mid = sma_slice(&c, period);
            let sd = stddev_slice(&c, period);
            let mut upper = vec![None; n];
            let mut lower = vec![None; n];
            for i in 0..n {
                if let (Some(m), Some(s)) = (mid[i], sd[i]) {
                    upper[i] = finite(m + f1 * s);
                    lower[i] = finite(m - f1 * s);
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
        "bb_width" => {
            let period = params.first().map_or(20, ParamValue::as_usize).max(1);
            let mid = sma_slice(&c, period);
            let sd = stddev_slice(&c, period);
            let mut out = vec![None; n];
            for i in 0..n {
                if let (Some(m), Some(s)) = (mid[i], sd[i])
                    && m.abs() > 1e-12
                {
                    out[i] = finite(100.0 * (2.0 * f1 * s) / m);
                }
            }
            IndicatorOutput {
                lines: vec![line("BB Width", out, None)],
                ..Default::default()
            }
        }
        "bb_pct_b" => {
            let period = params.first().map_or(20, ParamValue::as_usize).max(1);
            let mid = sma_slice(&c, period);
            let sd = stddev_slice(&c, period);
            let mut out = vec![None; n];
            for i in 0..n {
                if let (Some(m), Some(s)) = (mid[i], sd[i]) {
                    let denom = 2.0 * f1 * s;
                    if denom.abs() > 1e-12 {
                        let lower = m - f1 * s;
                        out[i] = finite((c[i] - lower) / denom);
                    }
                }
            }
            IndicatorOutput {
                lines: vec![line("%B", out, None)],
                ..Default::default()
            }
        }
        "hist_vol" => {
            let period = params.first().map_or(20, ParamValue::as_usize).max(2);
            let mut log_ret = vec![0.0; n];
            for i in 1..n {
                if c[i] > 0.0 && c[i - 1] > 0.0 {
                    log_ret[i] = (c[i] / c[i - 1]).ln();
                }
            }
            let sd = stddev_slice(&log_ret, period);
            let ann = (252.0f64).sqrt() * 100.0;
            let out: Vec<Option<f64>> = sd
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    if i >= period {
                        v.and_then(|s| finite(s * ann))
                    } else {
                        None
                    }
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("HV %", out, None)],
                ..Default::default()
            }
        }
        "chaikin_vol" => {
            let ema_len = params.first().map_or(10, ParamValue::as_usize).max(1);
            let roc_len = params.get(1).map_or(10, ParamValue::as_usize).max(1);
            let hl: Vec<f64> = candles.iter().map(|bar| bar.high - bar.low).collect();
            let e = ema_slice(&hl, ema_len);
            let mut out = vec![None; n];
            for i in roc_len..n {
                if let (Some(curr), Some(prev)) = (e[i], e[i - roc_len])
                    && prev.abs() > 1e-12
                {
                    out[i] = finite(100.0 * (curr - prev) / prev);
                }
            }
            IndicatorOutput {
                lines: vec![line("Chaikin Vol", out, None)],
                ..Default::default()
            }
        }
        "stddev" => IndicatorOutput {
            lines: vec![line("StdDev", stddev_slice(&c, p0), None)],
            ..Default::default()
        },
        "true_range" => IndicatorOutput {
            lines: vec![line("TR", true_range_slice(candles), None)],
            ..Default::default()
        },
        "ulcer_index" => {
            let mut out = vec![None; n];
            if p0 > 0 && n >= p0 {
                let pf = to_f64(p0);
                for i in (p0 - 1)..n {
                    let win = &c[i + 1 - p0..=i];
                    let max_c = win.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    if max_c > 0.0 {
                        let sum_sq: f64 = win
                            .iter()
                            .map(|&v| {
                                let dd = 100.0 * (v - max_c) / max_c;
                                dd * dd
                            })
                            .sum();
                        out[i] = finite((sum_sq / pf).sqrt());
                    }
                }
            }
            IndicatorOutput {
                lines: vec![line("UI", out, None)],
                ..Default::default()
            }
        }
        "donchian_width" => {
            let h = highest_slice(&highs(candles), p0);
            let l = lowest_slice(&lows(candles), p0);
            let out: Vec<Option<f64>> = h
                .iter()
                .zip(&l)
                .map(|(u, d)| match (u, d) {
                    (Some(u), Some(d)) if (u + d).abs() > 1e-12 => {
                        finite(100.0 * (u - d) / ((u + d) / 2.0))
                    }
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("DC Width", out, None)],
                ..Default::default()
            }
        }
        "keltner_width" => {
            let period = params.first().map_or(20, ParamValue::as_usize).max(1);
            let mid = ema_slice(&c, period);
            let atr = atr_slice(candles, period);
            let mut out = vec![None; n];
            for i in 0..n {
                if let (Some(m), Some(a)) = (mid[i], atr[i])
                    && m.abs() > 1e-12
                {
                    out[i] = finite(100.0 * (2.0 * f1 * a) / m);
                }
            }
            IndicatorOutput {
                lines: vec![line("KC Width", out, None)],
                ..Default::default()
            }
        }
        "mass_index" => {
            let ema_len = params.first().map_or(9, ParamValue::as_usize).max(1);
            let sum_len = params.get(1).map_or(25, ParamValue::as_usize).max(1);
            let hl: Vec<f64> = candles.iter().map(|bar| bar.high - bar.low).collect();
            let e1 = ema_slice(&hl, ema_len);
            let e2 = ema_opt(&e1, ema_len);
            let mut ratio = vec![None; n];
            for i in 0..n {
                if let (Some(a), Some(b)) = (e1[i], e2[i])
                    && b.abs() > 1e-12
                {
                    ratio[i] = finite(a / b);
                }
            }
            let mut out = vec![None; n];
            if n >= sum_len {
                for i in (sum_len - 1)..n {
                    let slice = &ratio[i + 1 - sum_len..=i];
                    if slice.iter().all(Option::is_some) {
                        out[i] = finite(slice.iter().flatten().sum());
                    }
                }
            }
            IndicatorOutput {
                lines: vec![line("Mass Index", out, None)],
                ..Default::default()
            }
        }
        "rvi_vol" => {
            let mut up = vec![None; n];
            let mut dn = vec![None; n];
            let sd = stddev_slice(&c, 10);
            for i in 1..n {
                if let Some(s) = sd[i] {
                    if c[i] >= c[i - 1] {
                        up[i] = Some(s);
                        dn[i] = Some(0.0);
                    } else {
                        up[i] = Some(0.0);
                        dn[i] = Some(s);
                    }
                }
            }
            let r_up = rma_opt(&up, p0);
            let r_dn = rma_opt(&dn, p0);
            let mut out = vec![None; n];
            for i in 0..n {
                if let (Some(u), Some(d)) = (r_up[i], r_dn[i])
                    && u + d > 1e-12
                {
                    out[i] = finite(100.0 * u / (u + d));
                }
            }
            IndicatorOutput {
                lines: vec![line("RVI Vol", out, None)],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        _ => return None,
    };
    Some(out)
}
