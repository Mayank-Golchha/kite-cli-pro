use super::math::{
    closes, ema_opt, ema_slice, finite, highest_slice, highs, lowest_slice, lows, sma_opt,
    sma_slice, to_f64, true_range_slice, typical_prices,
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
    let p1 = params.get(1).map_or(3, ParamValue::as_usize).max(1);
    let p2 = params.get(2).map_or(3, ParamValue::as_usize).max(1);
    let c = closes(candles);
    let n = candles.len();

    let out = match id {
        "rsi" => IndicatorOutput {
            lines: vec![line("RSI", rsi_slice(&c, p0), None)],
            fixed_bounds: Some((0.0, 100.0)),
            error: None,
        },
        "stochastic" => {
            let (k, d) = stochastic(candles, p0, p1, p2);
            IndicatorOutput {
                lines: vec![
                    line("%K", k, Some(ColorChoice::Cyan)),
                    line("%D", d, Some(ColorChoice::Orange)),
                ],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        "stoch_rsi" => {
            let rsi_v = rsi_slice(&c, p0);
            let k_len = p1.max(3);
            let (k, d) = stoch_opt(&rsi_v, k_len, p2, p2);
            IndicatorOutput {
                lines: vec![
                    line("K", k, Some(ColorChoice::Cyan)),
                    line("D", d, Some(ColorChoice::Orange)),
                ],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        "macd" => {
            let fast = params.first().map_or(12, ParamValue::as_usize).max(1);
            let slow = params.get(1).map_or(26, ParamValue::as_usize).max(1);
            let sig = params.get(2).map_or(9, ParamValue::as_usize).max(1);
            let fe = ema_slice(&c, fast);
            let se = ema_slice(&c, slow);
            let macd_line: Vec<Option<f64>> = fe
                .iter()
                .zip(&se)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => finite(a - b),
                    _ => None,
                })
                .collect();
            let signal = ema_opt(&macd_line, sig);
            let histogram: Vec<Option<f64>> = macd_line
                .iter()
                .zip(&signal)
                .map(|(m, s)| match (m, s) {
                    (Some(m), Some(s)) => finite(m - s),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![
                    hist("Hist", histogram, Some(ColorChoice::Muted)),
                    line("MACD", macd_line, Some(ColorChoice::Cyan)),
                    line("Signal", signal, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "cci" => IndicatorOutput {
            lines: vec![line("CCI", cci(candles, p0), None)],
            ..Default::default()
        },
        "roc" => {
            let mut out = vec![None; n];
            for i in p0..n {
                if candles[i - p0].close.abs() > 1e-12 {
                    out[i] = finite(100.0 * (c[i] - c[i - p0]) / c[i - p0]);
                }
            }
            IndicatorOutput {
                lines: vec![line("ROC", out, None)],
                ..Default::default()
            }
        }
        "momentum" => {
            let mut out = vec![None; n];
            for i in p0..n {
                out[i] = finite(c[i] - c[i - p0]);
            }
            IndicatorOutput {
                lines: vec![line("MOM", out, None)],
                ..Default::default()
            }
        }
        "williams_r" => {
            let h = highest_slice(&highs(candles), p0);
            let l = lowest_slice(&lows(candles), p0);
            let mut out = vec![None; n];
            for i in 0..n {
                if let (Some(hh), Some(ll)) = (h[i], l[i])
                    && (hh - ll).abs() > 1e-12
                {
                    out[i] = finite(-100.0 * (hh - c[i]) / (hh - ll));
                }
            }
            IndicatorOutput {
                lines: vec![line("%R", out, None)],
                fixed_bounds: Some((-100.0, 0.0)),
                error: None,
            }
        }
        "ultimate_osc" => {
            let s1 = params.first().map_or(7, ParamValue::as_usize).max(1);
            let s2 = params.get(1).map_or(14, ParamValue::as_usize).max(1);
            let s3 = params.get(2).map_or(28, ParamValue::as_usize).max(1);
            IndicatorOutput {
                lines: vec![line("UO", ultimate_osc(candles, s1, s2, s3), None)],
                fixed_bounds: Some((0.0, 100.0)),
                error: None,
            }
        }
        "awesome_osc" => {
            let mid: Vec<f64> = candles.iter().map(|c| (c.high + c.low) / 2.0).collect();
            let s5 = sma_slice(&mid, 5);
            let s34 = sma_slice(&mid, 34);
            let ao: Vec<Option<f64>> = s5
                .iter()
                .zip(&s34)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => finite(a - b),
                    _ => None,
                })
                .collect();
            IndicatorOutput {
                lines: vec![hist("AO", ao, Some(ColorChoice::Green))],
                ..Default::default()
            }
        }
        "trix" => {
            let e1 = ema_slice(&c, p0);
            let e2 = ema_opt(&e1, p0);
            let e3 = ema_opt(&e2, p0);
            let mut out = vec![None; n];
            for i in 1..n {
                if let (Some(curr), Some(prev)) = (e3[i], e3[i - 1])
                    && prev.abs() > 1e-12
                {
                    out[i] = finite(100.0 * (curr - prev) / prev);
                }
            }
            IndicatorOutput {
                lines: vec![line("TRIX", out, None)],
                ..Default::default()
            }
        }
        "tsi" => {
            let long = params.first().map_or(25, ParamValue::as_usize).max(1);
            let short = params.get(1).map_or(13, ParamValue::as_usize).max(1);
            IndicatorOutput {
                lines: vec![line("TSI", tsi(&c, long, short), None)],
                fixed_bounds: Some((-100.0, 100.0)),
                error: None,
            }
        }
        "fisher" => {
            let (f, trig) = fisher(candles, p0);
            IndicatorOutput {
                lines: vec![
                    line("Fisher", f, Some(ColorChoice::Cyan)),
                    line("Trigger", trig, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "cmo" => IndicatorOutput {
            lines: vec![line("CMO", cmo(&c, p0), None)],
            fixed_bounds: Some((-100.0, 100.0)),
            error: None,
        },
        "rvi" => {
            let (r, sig) = rvi(candles, p0);
            IndicatorOutput {
                lines: vec![
                    line("RVI", r, Some(ColorChoice::Green)),
                    line("Signal", sig, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "ppo" => {
            let fast = params.first().map_or(12, ParamValue::as_usize).max(1);
            let slow = params.get(1).map_or(26, ParamValue::as_usize).max(1);
            let sig = params.get(2).map_or(9, ParamValue::as_usize).max(1);
            let fe = ema_slice(&c, fast);
            let se = ema_slice(&c, slow);
            let ppo_line: Vec<Option<f64>> = fe
                .iter()
                .zip(&se)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) if b.abs() > 1e-12 => finite(100.0 * (a - b) / b),
                    _ => None,
                })
                .collect();
            let signal = ema_opt(&ppo_line, sig);
            IndicatorOutput {
                lines: vec![
                    line("PPO", ppo_line, Some(ColorChoice::Cyan)),
                    line("Signal", signal, Some(ColorChoice::Orange)),
                ],
                ..Default::default()
            }
        }
        "dpo" => {
            let sma = sma_slice(&c, p0);
            let shift = p0 / 2 + 1;
            let mut out = vec![None; n];
            for i in shift..n {
                if let Some(m) = sma[i - shift] {
                    out[i] = finite(c[i] - m);
                }
            }
            IndicatorOutput {
                lines: vec![line("DPO", out, None)],
                ..Default::default()
            }
        }
        "elder_ray" => {
            let e = ema_slice(&c, p0);
            let bull: Vec<Option<f64>> = candles
                .iter()
                .zip(&e)
                .map(|(bar, ev)| ev.and_then(|v| finite(bar.high - v)))
                .collect();
            let bear: Vec<Option<f64>> = candles
                .iter()
                .zip(&e)
                .map(|(bar, ev)| ev.and_then(|v| finite(bar.low - v)))
                .collect();
            IndicatorOutput {
                lines: vec![
                    hist("Bull Power", bull, Some(ColorChoice::Green)),
                    hist("Bear Power", bear, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "connors_rsi" => IndicatorOutput {
            lines: vec![line("CRSI", connors_rsi(&c), None)],
            fixed_bounds: Some((0.0, 100.0)),
            error: None,
        },
        "relative_strength" => {
            let sma = sma_slice(&c, p0);
            let out: Vec<Option<f64>> = c
                .iter()
                .zip(&sma)
                .map(|(&price, m)| {
                    m.and_then(|v| (v.abs() > 1e-12).then(|| 100.0 * (price / v - 1.0)))
                        .and_then(finite)
                })
                .collect();
            IndicatorOutput {
                lines: vec![line("RS", out, None)],
                ..Default::default()
            }
        }
        "kst" => {
            let (kst_l, sig) = kst(&c);
            IndicatorOutput {
                lines: vec![
                    line("KST", kst_l, Some(ColorChoice::Cyan)),
                    line("Signal", sig, Some(ColorChoice::Red)),
                ],
                ..Default::default()
            }
        }
        "coppock" => IndicatorOutput {
            lines: vec![line("Coppock", coppock(&c), None)],
            ..Default::default()
        },
        "bop" => {
            let out: Vec<Option<f64>> = candles
                .iter()
                .map(|bar| {
                    let range = bar.high - bar.low;
                    if range.abs() > 1e-12 {
                        finite((bar.close - bar.open) / range)
                    } else {
                        Some(0.0)
                    }
                })
                .collect();
            IndicatorOutput {
                lines: vec![hist("BOP", sma_opt(&out, p0), None)],
                fixed_bounds: Some((-1.0, 1.0)),
                error: None,
            }
        }
        "stoch_momentum" => IndicatorOutput {
            lines: vec![line("SMI", smi(candles, p0, p1), None)],
            fixed_bounds: Some((-100.0, 100.0)),
            error: None,
        },
        _ => return None,
    };
    Some(out)
}

pub fn rsi_slice(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    if period == 0 || closes.len() <= period {
        return out;
    }
    let pf = to_f64(period);
    let mut avg_gain = closes
        .windows(2)
        .take(period)
        .map(|w| (w[1] - w[0]).max(0.0))
        .sum::<f64>()
        / pf;
    let mut avg_loss = closes
        .windows(2)
        .take(period)
        .map(|w| (w[0] - w[1]).max(0.0))
        .sum::<f64>()
        / pf;
    let calc = |g: f64, l: f64| -> Option<f64> {
        if g <= 0.0 && l <= 0.0 {
            None
        } else if l <= 0.0 {
            Some(100.0)
        } else if g <= 0.0 {
            Some(0.0)
        } else {
            finite(100.0 - 100.0 / (1.0 + g / l))
        }
    };
    out[period] = calc(avg_gain, avg_loss);
    for (j, w) in closes.windows(2).enumerate().skip(period) {
        let d = w[1] - w[0];
        avg_gain = (avg_gain * (pf - 1.0) + d.max(0.0)) / pf;
        avg_loss = (avg_loss * (pf - 1.0) + (-d).max(0.0)) / pf;
        out[j + 1] = calc(avg_gain, avg_loss);
    }
    out
}

fn stochastic(
    candles: &[Candle],
    k_period: usize,
    smooth_k: usize,
    d_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let h = highest_slice(&highs(candles), k_period);
    let l = lowest_slice(&lows(candles), k_period);
    let mut raw_k = vec![None; n];
    for i in 0..n {
        if let (Some(hh), Some(ll)) = (h[i], l[i])
            && (hh - ll).abs() > 1e-12
        {
            raw_k[i] = finite(100.0 * (candles[i].close - ll) / (hh - ll));
        }
    }
    let k = sma_opt(&raw_k, smooth_k);
    let d = sma_opt(&k, d_period);
    (k, d)
}

fn stoch_opt(
    series: &[Option<f64>],
    period: usize,
    smooth_k: usize,
    d_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = series.len();
    let mut raw = vec![None; n];
    if period > 0 && n >= period {
        for i in (period - 1)..n {
            let win = &series[i + 1 - period..=i];
            if win.iter().all(Option::is_some) {
                let lo = win.iter().flatten().copied().fold(f64::INFINITY, f64::min);
                let hi = win
                    .iter()
                    .flatten()
                    .copied()
                    .fold(f64::NEG_INFINITY, f64::max);
                if (hi - lo).abs() > 1e-12
                    && let Some(cur) = series[i]
                {
                    raw[i] = finite(100.0 * (cur - lo) / (hi - lo));
                }
            }
        }
    }
    let k = sma_opt(&raw, smooth_k);
    let d = sma_opt(&k, d_period);
    (k, d)
}

fn cci(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if period == 0 || n < period {
        return out;
    }
    let tp = typical_prices(candles);
    let sma = sma_slice(&tp, period);
    let pf = to_f64(period);
    for i in (period - 1)..n {
        let Some(mean) = sma[i] else { continue };
        let md = tp[i + 1 - period..=i]
            .iter()
            .map(|&v| (v - mean).abs())
            .sum::<f64>()
            / pf;
        if md > 1e-12 {
            out[i] = finite((tp[i] - mean) / (0.015 * md));
        }
    }
    out
}

fn ultimate_osc(candles: &[Candle], s1: usize, s2: usize, s3: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let mut out = vec![None; n];
    if n < 2 {
        return out;
    }
    let mut bp = vec![None; n];
    let tr = true_range_slice(candles);
    for i in 1..n {
        let true_low = candles[i].low.min(candles[i - 1].close);
        bp[i] = finite(candles[i].close - true_low);
    }
    let avg = |len: usize| -> Vec<Option<f64>> {
        let mut res = vec![None; n];
        if len == 0 || n <= len {
            return res;
        }
        for i in len..n {
            let bp_sum: f64 = bp[i + 1 - len..=i].iter().flatten().sum();
            let tr_sum: f64 = tr[i + 1 - len..=i].iter().flatten().sum();
            if tr_sum > 1e-12 {
                res[i] = finite(bp_sum / tr_sum);
            }
        }
        res
    };
    let a1 = avg(s1);
    let a2 = avg(s2);
    let a3 = avg(s3);
    for i in 0..n {
        if let (Some(x1), Some(x2), Some(x3)) = (a1[i], a2[i], a3[i]) {
            out[i] = finite(100.0 * (4.0 * x1 + 2.0 * x2 + x3) / 7.0);
        }
    }
    out
}

fn tsi(closes: &[f64], long: usize, short: usize) -> Vec<Option<f64>> {
    let n = closes.len();
    if n < 2 {
        return vec![None; n];
    }
    let mut pc = vec![None; n];
    let mut apc = vec![None; n];
    for i in 1..n {
        let d = closes[i] - closes[i - 1];
        pc[i] = finite(d);
        apc[i] = finite(d.abs());
    }
    let ds = ema_opt(&ema_opt(&pc, long), short);
    let ads = ema_opt(&ema_opt(&apc, long), short);
    ds.iter()
        .zip(&ads)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) if b.abs() > 1e-12 => finite(100.0 * a / b),
            _ => None,
        })
        .collect()
}

fn fisher(candles: &[Candle], period: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut f = vec![None; n];
    let mut trig = vec![None; n];
    if period == 0 || n < period {
        return (f, trig);
    }
    let med: Vec<f64> = candles.iter().map(|c| (c.high + c.low) / 2.0).collect();
    let hi = highest_slice(&med, period);
    let lo = lowest_slice(&med, period);
    let mut val = 0.0;
    let mut fish = 0.0;
    for i in (period - 1)..n {
        if let (Some(hh), Some(ll)) = (hi[i], lo[i])
            && (hh - ll).abs() > 1e-12
        {
            val =
                (0.33 * 2.0 * ((med[i] - ll) / (hh - ll) - 0.5) + 0.67 * val).clamp(-0.999, 0.999);
        } else {
            val *= 0.67;
        }
        let prev_fish = fish;
        fish = 0.5 * ((1.0 + val) / (1.0 - val)).ln() + 0.5 * prev_fish;
        f[i] = finite(fish);
        if i > period - 1 {
            trig[i] = finite(prev_fish);
        }
    }
    (f, trig)
}

fn cmo(closes: &[f64], period: usize) -> Vec<Option<f64>> {
    let n = closes.len();
    let mut out = vec![None; n];
    if period == 0 || n <= period {
        return out;
    }
    for i in period..n {
        let mut up = 0.0;
        let mut dn = 0.0;
        for j in (i + 1 - period)..=i {
            let d = closes[j] - closes[j - 1];
            if d > 0.0 {
                up += d;
            } else {
                dn -= d;
            }
        }
        if up + dn > 1e-12 {
            out[i] = finite(100.0 * (up - dn) / (up + dn));
        }
    }
    out
}

fn rvi(candles: &[Candle], period: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = candles.len();
    let mut r = vec![None; n];
    if period == 0 || n < period + 3 {
        return (r.clone(), r);
    }
    let mut num = vec![None; n];
    let mut den = vec![None; n];
    for i in 3..n {
        let co = |idx: usize| candles[idx].close - candles[idx].open;
        let hl = |idx: usize| candles[idx].high - candles[idx].low;
        num[i] = finite((co(i) + 2.0 * co(i - 1) + 2.0 * co(i - 2) + co(i - 3)) / 6.0);
        den[i] = finite((hl(i) + 2.0 * hl(i - 1) + 2.0 * hl(i - 2) + hl(i - 3)) / 6.0);
    }
    let sn = sma_opt(&num, period);
    let sd = sma_opt(&den, period);
    for i in 0..n {
        if let (Some(a), Some(b)) = (sn[i], sd[i])
            && b.abs() > 1e-12
        {
            r[i] = finite(a / b);
        }
    }
    let mut sig = vec![None; n];
    for i in 3..n {
        if let (Some(a), Some(b), Some(c), Some(d)) = (r[i], r[i - 1], r[i - 2], r[i - 3]) {
            sig[i] = finite((a + 2.0 * b + 2.0 * c + d) / 6.0);
        }
    }
    (r, sig)
}

fn connors_rsi(closes: &[f64]) -> Vec<Option<f64>> {
    let n = closes.len();
    let rsi3 = rsi_slice(closes, 3);
    let mut streak = vec![0.0; n];
    for i in 1..n {
        if closes[i] > closes[i - 1] {
            streak[i] = if streak[i - 1] > 0.0 {
                streak[i - 1] + 1.0
            } else {
                1.0
            };
        } else if closes[i] < closes[i - 1] {
            streak[i] = if streak[i - 1] < 0.0 {
                streak[i - 1] - 1.0
            } else {
                -1.0
            };
        }
    }
    let streak_rsi = rsi_slice(&streak, 2);
    let mut pct_rank = vec![None; n];
    let lookback = 100usize;
    for i in 1..n {
        let len = i.min(lookback);
        if len == 0 || closes[i - 1].abs() < 1e-12 {
            continue;
        }
        let cur_ret = (closes[i] - closes[i - 1]) / closes[i - 1];
        let mut below = 0usize;
        for j in (i + 1 - len)..i {
            if closes[j - 1].abs() > 1e-12 {
                let r = (closes[j] - closes[j - 1]) / closes[j - 1];
                if r < cur_ret {
                    below += 1;
                }
            }
        }
        pct_rank[i] = finite(100.0 * to_f64(below) / to_f64(len));
    }
    (0..n)
        .map(|i| match (rsi3[i], streak_rsi[i], pct_rank[i]) {
            (Some(a), Some(b), Some(c)) => finite((a + b + c) / 3.0),
            _ => None,
        })
        .collect()
}

fn kst(closes: &[f64]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let n = closes.len();
    let roc_sma = |roc_len: usize, sma_len: usize| -> Vec<Option<f64>> {
        let mut r = vec![None; n];
        for i in roc_len..n {
            if closes[i - roc_len].abs() > 1e-12 {
                r[i] = finite(100.0 * (closes[i] - closes[i - roc_len]) / closes[i - roc_len]);
            }
        }
        sma_opt(&r, sma_len)
    };
    let r1 = roc_sma(10, 10);
    let r2 = roc_sma(15, 10);
    let r3 = roc_sma(20, 10);
    let r4 = roc_sma(30, 15);
    let kst_line: Vec<Option<f64>> = (0..n)
        .map(|i| match (r1[i], r2[i], r3[i], r4[i]) {
            (Some(a), Some(b), Some(c), Some(d)) => finite(a + 2.0 * b + 3.0 * c + 4.0 * d),
            _ => None,
        })
        .collect();
    let sig = sma_opt(&kst_line, 9);
    (kst_line, sig)
}

fn coppock(closes: &[f64]) -> Vec<Option<f64>> {
    let n = closes.len();
    let mut sum = vec![None; n];
    for i in 14..n {
        if closes[i - 14].abs() > 1e-12 && closes[i - 11].abs() > 1e-12 {
            let r14 = 100.0 * (closes[i] - closes[i - 14]) / closes[i - 14];
            let r11 = 100.0 * (closes[i] - closes[i - 11]) / closes[i - 11];
            sum[i] = finite(r14 + r11);
        }
    }
    super::math::wma_opt(&sum, 10)
}

fn smi(candles: &[Candle], period: usize, smooth: usize) -> Vec<Option<f64>> {
    let n = candles.len();
    let h = highest_slice(&highs(candles), period);
    let l = lowest_slice(&lows(candles), period);
    let mut d = vec![None; n];
    let mut r = vec![None; n];
    for i in 0..n {
        if let (Some(hh), Some(ll)) = (h[i], l[i]) {
            let mid = (hh + ll) / 2.0;
            d[i] = finite(candles[i].close - mid);
            r[i] = finite(hh - ll);
        }
    }
    let sd = ema_opt(&ema_opt(&d, smooth), smooth);
    let sr = ema_opt(&ema_opt(&r, smooth), smooth);
    sd.iter()
        .zip(&sr)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) if b.abs() > 1e-12 => finite(100.0 * a / (0.5 * b)),
            _ => None,
        })
        .collect()
}
