use super::math::{
    closes, ema_slice, finite, highest_slice, highs, lowest_slice, lows, sma_slice, stddev_slice,
    to_f64, true_range_slice,
};
use super::trend::supertrend;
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
    let f1 = params.get(1).map_or(3.0, ParamValue::as_f64);
    let c = closes(candles);
    let n = candles.len();

    let out = match id {
        "heikin_ashi" => {
            let (ha_o, ha_c) = heikin_ashi(candles);
            IndicatorOutput {
                lines: vec![
                    line("HA Close", ha_c, Some(ColorChoice::Cyan)),
                    line("HA Open", ha_o, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "renko" => {
            let brick = params.first().map_or(0.0, ParamValue::as_f64);
            IndicatorOutput {
                lines: vec![line("Renko", renko_levels(candles, brick), None)],
                ..Default::default()
            }
        }
        "kagi" => {
            let rev_pct = params.first().map_or(1.0, ParamValue::as_f64).max(0.1);
            IndicatorOutput {
                lines: vec![line("Kagi", kagi_levels(candles, rev_pct), None)],
                ..Default::default()
            }
        }
        "zigzag" => {
            let dev_pct = params.first().map_or(3.0, ParamValue::as_f64).max(0.1);
            IndicatorOutput {
                lines: vec![line("ZigZag", zigzag(candles, dev_pct), None)],
                ..Default::default()
            }
        }
        "fractals" => {
            let (up, dn) = fractals(candles);
            IndicatorOutput {
                lines: vec![
                    OutputLine {
                        name: "Fractal High".to_string(),
                        values: up,
                        style: LineStyle::Dotted,
                        color: Some(ColorChoice::Red),
                    },
                    OutputLine {
                        name: "Fractal Low".to_string(),
                        values: dn,
                        style: LineStyle::Dotted,
                        color: Some(ColorChoice::Green),
                    },
                ],
                ..Default::default()
            }
        }
        "alligator" => {
            let (jaw, teeth, lips) = alligator(candles);
            IndicatorOutput {
                lines: vec![
                    line("Jaw", jaw, Some(ColorChoice::Blue)),
                    line("Teeth", teeth, Some(ColorChoice::Red)),
                    line("Lips", lips, Some(ColorChoice::Green)),
                ],
                ..Default::default()
            }
        }
        "gator" => {
            let (jaw, teeth, lips) = alligator(candles);
            let upper: Vec<Option<f64>> = jaw
                .iter()
                .zip(&teeth)
                .map(|(j, t)| match (j, t) {
                    (Some(j), Some(t)) => finite((j - t).abs()),
                    _ => None,
                })
                .collect();
            let lower: Vec<Option<f64>> = teeth
                .iter()
                .zip(&lips)
                .map(|(t, l)| match (t, l) {
                    (Some(t), Some(l)) => finite(-(t - l).abs()),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![
                    hist("Upper", upper, Some(ColorChoice::Green)),
                    hist("Lower", lower, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "bw_mfi" => {
            let out: Vec<Option<f64>> = candles
                .iter()
                .map(|b| {
                    if b.volume > 0 {
                        #[expect(clippy::cast_precision_loss)]
                        let vol = b.volume as f64;
                        finite((b.high - b.low) / vol * 1_000_000.0)
                    } else {
                        None
                    }
                })
                .collect();
            IndicatorOutput {
                lines: vec![hist("BW MFI", out, None)],
                ..Default::default()
            }
        }
        "choppiness" => IndicatorOutput {
            lines: vec![line("CHOP", choppiness(candles, p0), None)],
            fixed_bounds: Some((0.0, 100.0)),
            error: None,
        },
        "elder_impulse" => {
            let ema13 = ema_slice(&c, p0.min(13).max(2));
            let e12 = ema_slice(&c, 12);
            let e26 = ema_slice(&c, 26);
            let macd_line: Vec<Option<f64>> = e12
                .iter()
                .zip(&e26)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => finite(a - b),
                    _ => None,
                })
                .collect();
            let sig = super::math::ema_opt(&macd_line, 9);
            let hist_v: Vec<Option<f64>> = macd_line
                .iter()
                .zip(&sig)
                .map(|(m, s)| match (m, s) {
                    (Some(m), Some(s)) => finite(m - s),
                    _ => None,
                })
                .collect();
            let mut out = vec![None; n];
            for i in 1..n {
                if let (Some(e_cur), Some(e_prev), Some(h_cur), Some(h_prev)) =
                    (ema13[i], ema13[i - 1], hist_v[i], hist_v[i - 1])
                {
                    let impulse = if e_cur > e_prev && h_cur > h_prev {
                        1.0
                    } else if e_cur < e_prev && h_cur < h_prev {
                        -1.0
                    } else {
                        0.0
                    };
                    out[i] = Some(impulse);
                }
            }
            IndicatorOutput {
                lines: vec![hist("Impulse", out, Some(ColorChoice::Cyan))],
                fixed_bounds: Some((-1.5, 1.5)),
                error: None,
            }
        }
        "supertrend_bands" => {
            let (st, dir) = supertrend(candles, p0, f1);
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
                    OutputLine {
                        name: "Lower Band".to_string(),
                        values: up,
                        style: LineStyle::Dashed,
                        color: Some(ColorChoice::Green),
                    },
                    OutputLine {
                        name: "Upper Band".to_string(),
                        values: dn,
                        style: LineStyle::Dashed,
                        color: Some(ColorChoice::Red),
                    },
                ],
                ..Default::default()
            }
        }
        "linreg_slope" => IndicatorOutput {
            lines: vec![line("LR Slope", linreg_stats(&c, p0, true), None)],
            ..Default::default()
        },
        "linreg_r2" => IndicatorOutput {
            lines: vec![line("LR R2", linreg_stats(&c, p0, false), None)],
            fixed_bounds: Some((0.0, 1.0)),
            error: None,
        },
        "zscore" => {
            let mean = sma_slice(&c, p0);
            let sd = stddev_slice(&c, p0);
            let out: Vec<Option<f64>> = (0..n)
                .map(|i| match (mean[i], sd[i]) {
                    (Some(m), Some(s)) if s > 1e-12 => finite((c[i] - m) / s),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("Z-Score", out, None)],
                ..Default::default()
            }
        }
        "hurst_proxy" => IndicatorOutput {
            lines: vec![line("Variance Ratio", variance_ratio(&c, p0.max(8)), None)],
            ..Default::default()
        },
        _ => return None,
    };
    Some(out)
}

fn heikin_ashi(candles: &[Candle]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut ha_o = vec![None; n];
    let mut ha_c = vec![None; n];
    if n == 0 {
        return (ha_o, ha_c);
    }
    let mut prev_o = (candles[0].open + candles[0].close) / 2.0;
    let mut prev_c = (candles[0].open + candles[0].high + candles[0].low + candles[0].close) / 4.0;
    ha_o[0] = finite(prev_o);
    ha_c[0] = finite(prev_c);
    for (i, b) in candles.iter().enumerate().skip(1) {
        let o = (prev_o + prev_c) / 2.0;
        let c = (b.open + b.high + b.low + b.close) / 4.0;
        ha_o[i] = finite(o);
        ha_c[i] = finite(c);
        prev_o = o;
        prev_c = c;
    }
    (ha_o, ha_c)
}

fn renko_levels(candles: &[Candle], brick_in: f64) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n == 0 {
        return out;
    }
    let brick = if brick_in > 0.0 {
        brick_in
    } else {
        let avg_range = candles.iter().map(|c| c.high - c.low).sum::<f64>() / to_f64(n);
        avg_range.max(candles[0].close * 0.005).max(0.01)
    };
    let mut level = (candles[0].close / brick).round() * brick;
    for (i, b) in candles.iter().enumerate() {
        while b.close >= level + brick {
            level += brick;
        }
        while b.close <= level - brick {
            level -= brick;
        }
        out[i] = finite(level);
    }
    out
}

fn kagi_levels(candles: &[Candle], rev_pct: f64) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n == 0 {
        return out;
    }
    let frac = rev_pct / 100.0;
    let mut dir = 1i8;
    let mut extreme = candles[0].close;
    out[0] = finite(extreme);
    for (i, b) in candles.iter().enumerate().skip(1) {
        if dir > 0 {
            if b.close >= extreme {
                extreme = b.close;
            } else if b.close <= extreme * (1.0 - frac) {
                dir = -1;
                extreme = b.close;
            }
        } else if b.close <= extreme {
            extreme = b.close;
        } else if b.close >= extreme * (1.0 + frac) {
            dir = 1;
            extreme = b.close;
        }
        out[i] = finite(extreme);
    }
    out
}

fn zigzag(candles: &[Candle], dev_pct: f64) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n < 2 {
        return out;
    }
    let frac = dev_pct / 100.0;
    let mut last_pivot_val = candles[0].close;
    let mut trend = 0i8;
    out[0] = finite(last_pivot_val);
    for (i, b) in candles.iter().enumerate().skip(1) {
        let up_move = (b.high - last_pivot_val) / last_pivot_val.max(1e-12);
        let dn_move = (last_pivot_val - b.low) / last_pivot_val.max(1e-12);
        if trend >= 0 && dn_move >= frac {
            trend = -1;
            last_pivot_val = b.low;
            out[i] = finite(b.low);
        } else if trend <= 0 && up_move >= frac {
            trend = 1;
            last_pivot_val = b.high;
            out[i] = finite(b.high);
        } else if trend > 0 && b.high > last_pivot_val {
            last_pivot_val = b.high;
        } else if trend < 0 && b.low < last_pivot_val {
            last_pivot_val = b.low;
        }
    }
    out[n - 1] = finite(candles[n - 1].close);
    out
}

fn fractals(candles: &[Candle]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut up = vec![None; n];
    let mut dn = vec![None; n];
    if n < 5 {
        return (up, dn);
    }
    for i in 2..(n - 2) {
        let h = candles[i].high;
        if h > candles[i - 1].high
            && h > candles[i - 2].high
            && h > candles[i + 1].high
            && h > candles[i + 2].high
        {
            up[i] = finite(h);
        }
        let l = candles[i].low;
        if l < candles[i - 1].low
            && l < candles[i - 2].low
            && l < candles[i + 1].low
            && l < candles[i + 2].low
        {
            dn[i] = finite(l);
        }
    }
    (up, dn)
}

fn alligator(candles: &[Candle]) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let med: Vec<f64> = candles.iter().map(|c| (c.high + c.low) / 2.0).collect();
    let shift = |vals: Vec<Option<f64>>, offset: usize| -> Vec<Option<f64>> {
        let mut out = vec![None; vals.len()];
        for i in offset..vals.len() {
            out[i] = vals[i - offset];
        }
        out
    };
    let jaw = shift(super::math::rma_slice(&med, 13), 8);
    let teeth = shift(super::math::rma_slice(&med, 8), 5);
    let lips = shift(super::math::rma_slice(&med, 5), 3);
    (jaw, teeth, lips)
}

fn choppiness(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if period < 2 || n <= period {
        return out;
    }
    let tr = true_range_slice(candles);
    let hh = highest_slice(&highs(candles), period);
    let ll = lowest_slice(&lows(candles), period);
    let denom = to_f64(period).log10();
    for i in period..n {
        if let (Some(h), Some(l)) = (hh[i], ll[i])
            && h - l > 1e-12
        {
            let tr_sum: f64 = tr[i + 1 - period..=i].iter().flatten().sum();
            if tr_sum > 0.0 {
                out[i] = finite(100.0 * (tr_sum / (h - l)).log10() / denom);
            }
        }
    }
    out
}

fn linreg_stats(closes: &[f64], period: usize, want_slope: bool) -> Vec<Option<f64>> {
    let n = closes.len();
    let mut out = vec![None; n];
    if period < 2 || n < period {
        return out;
    }
    let pf = to_f64(period);
    let sum_x = pf * (pf - 1.0) / 2.0;
    let sum_x2 = pf * (pf - 1.0) * (2.0 * pf - 1.0) / 6.0;
    let denom_x = pf * sum_x2 - sum_x * sum_x;
    if denom_x.abs() < 1e-12 {
        return out;
    }
    for i in (period - 1)..n {
        let w = &closes[i + 1 - period..=i];
        let sum_y: f64 = w.iter().sum();
        let sum_y2: f64 = w.iter().map(|&y| y * y).sum();
        let sum_xy: f64 = w
            .iter()
            .enumerate()
            .map(|(x, &y)| to_f64(x) * y)
            .sum();
        let num = pf * sum_xy - sum_x * sum_y;
        if want_slope {
            out[i] = finite(num / denom_x);
        } else {
            let denom_y = pf * sum_y2 - sum_y * sum_y;
            if denom_x * denom_y > 1e-12 {
                out[i] = finite((num * num) / (denom_x * denom_y));
            }
        }
    }
    out
}

fn variance_ratio(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let n = closes.len();
    let mut out = vec![None; n];
    let k = 2usize;
    if n < period + k {
        return out;
    }
    for i in period..n {
        let mut r1 = Vec::with_capacity(period - 1);
        let mut rk = Vec::with_capacity(period - k);
        for j in (i + 1 - period + 1)..=i {
            if closes[j - 1] > 0.0 && closes[j] > 0.0 {
                r1.push((closes[j] / closes[j - 1]).ln());
            }
        }
        for j in (i + 1 - period + k)..=i {
            if closes[j - k] > 0.0 && closes[j] > 0.0 {
                rk.push((closes[j] / closes[j - k]).ln());
            }
        }
        if r1.len() >= 4 && rk.len() >= 4 {
            let m1 = r1.iter().sum::<f64>() / to_f64(r1.len());
            let v1 = r1.iter().map(|x| (x - m1).powi(2)).sum::<f64>() / to_f64(r1.len());
            let mk = rk.iter().sum::<f64>() / to_f64(rk.len());
            let vk = rk.iter().map(|x| (x - mk).powi(2)).sum::<f64>() / to_f64(rk.len());
            if v1 > 1e-15 {
                out[i] = finite(vk / (to_f64(k) * v1));
            }
        }
    }
    out
}
