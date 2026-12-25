use crate::tui::data::Candle;

#[inline]
pub fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

#[inline]
pub fn to_f64(v: usize) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "indicator periods fit in f64")]
    {
        v as f64
    }
}

pub fn closes(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.close).collect()
}

pub fn highs(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.high).collect()
}

pub fn lows(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.low).collect()
}

pub fn opens(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.open).collect()
}

pub fn volumes(candles: &[Candle]) -> Vec<f64> {
    candles
        .iter()
        .map(|c| {
            #[expect(clippy::cast_precision_loss, reason = "volume fits in f64 for TA")]
            {
                c.volume as f64
            }
        })
        .collect()
}

pub fn typical_prices(candles: &[Candle]) -> Vec<f64> {
    candles
        .iter()
        .map(|c| (c.high + c.low + c.close) / 3.0)
        .collect()
}

pub fn median_prices(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| (c.high + c.low) / 2.0).collect()
}

pub fn sma_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let pf = to_f64(period);
    for (w, slot) in values.windows(period).zip(out.iter_mut().skip(period - 1)) {
        *slot = finite(w.iter().sum::<f64>() / pf);
    }
    out
}

pub fn sma_opt(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let pf = to_f64(period);
    for i in (period - 1)..values.len() {
        let slice = &values[i + 1 - period..=i];
        if slice.iter().all(Option::is_some) {
            let sum: f64 = slice.iter().flatten().sum();
            out[i] = finite(sum / pf);
        }
    }
    out
}

pub fn ema_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let alpha = 2.0 / (to_f64(period) + 1.0);
    let seed = values[..period].iter().sum::<f64>() / to_f64(period);
    out[period - 1] = finite(seed);
    let mut prev = seed;
    for (i, &val) in values.iter().enumerate().skip(period) {
        prev = val * alpha + prev * (1.0 - alpha);
        out[i] = finite(prev);
    }
    out
}

pub fn ema_opt(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 {
        return out;
    }
    let Some(start) = values.iter().position(Option::is_some) else {
        return out;
    };
    let defined: Vec<f64> = values[start..].iter().map_while(|v| *v).collect();
    for (offset, val) in ema_slice(&defined, period).into_iter().enumerate() {
        out[start + offset] = val;
    }
    out
}

/// Wilder's Smoothed Moving Average (RMA / SMMA)
pub fn rma_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let pf = to_f64(period);
    let seed = values[..period].iter().sum::<f64>() / pf;
    out[period - 1] = finite(seed);
    let mut prev = seed;
    for (i, &val) in values.iter().enumerate().skip(period) {
        prev = (prev * (pf - 1.0) + val) / pf;
        out[i] = finite(prev);
    }
    out
}

pub fn rma_opt(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 {
        return out;
    }
    let Some(start) = values.iter().position(Option::is_some) else {
        return out;
    };
    let defined: Vec<f64> = values[start..].iter().map_while(|v| *v).collect();
    for (offset, val) in rma_slice(&defined, period).into_iter().enumerate() {
        out[start + offset] = val;
    }
    out
}

pub fn wma_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let denom = to_f64(period * (period + 1) / 2);
    for i in (period - 1)..values.len() {
        let mut weighted = 0.0;
        for (j, &v) in values[i + 1 - period..=i].iter().enumerate() {
            weighted += v * to_f64(j + 1);
        }
        out[i] = finite(weighted / denom);
    }
    out
}

pub fn wma_opt(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 {
        return out;
    }
    let Some(start) = values.iter().position(Option::is_some) else {
        return out;
    };
    let defined: Vec<f64> = values[start..].iter().map_while(|v| *v).collect();
    for (offset, val) in wma_slice(&defined, period).into_iter().enumerate() {
        out[start + offset] = val;
    }
    out
}

pub fn stddev_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    let pf = to_f64(period);
    for i in (period - 1)..values.len() {
        let w = &values[i + 1 - period..=i];
        let mean = w.iter().sum::<f64>() / pf;
        let var = w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / pf;
        out[i] = finite(var.max(0.0).sqrt());
    }
    out
}

pub fn true_range_slice(candles: &[Candle]) -> Vec<Option<f64>> {
    let mut out = vec![None; candles.len()];
    if candles.is_empty() {
        return out;
    }
    out[0] = finite(candles[0].high - candles[0].low);
    for i in 1..candles.len() {
        let hl = candles[i].high - candles[i].low;
        let hc = (candles[i].high - candles[i - 1].close).abs();
        let lc = (candles[i].low - candles[i - 1].close).abs();
        out[i] = finite(hl.max(hc).max(lc));
    }
    out
}

pub fn atr_slice(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let tr = true_range_slice(candles);
    rma_opt(&tr, period)
}

pub fn highest_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    for i in (period - 1)..values.len() {
        let max = values[i + 1 - period..=i]
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        out[i] = finite(max);
    }
    out
}

pub fn lowest_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }
    for i in (period - 1)..values.len() {
        let min = values[i + 1 - period..=i]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        out[i] = finite(min);
    }
    out
}

pub fn linreg_slice(values: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; values.len()];
    if period < 2 || values.len() < period {
        if period == 1 {
            return values.iter().map(|&v| finite(v)).collect();
        }
        return out;
    }
    let pf = to_f64(period);
    let sum_x = pf * (pf - 1.0) / 2.0;
    let sum_x2 = pf * (pf - 1.0) * (2.0 * pf - 1.0) / 6.0;
    let denom = pf * sum_x2 - sum_x * sum_x;
    if denom.abs() < 1e-12 {
        return out;
    }
    for i in (period - 1)..values.len() {
        let w = &values[i + 1 - period..=i];
        let sum_y: f64 = w.iter().sum();
        let sum_xy: f64 = w
            .iter()
            .enumerate()
            .map(|(x, &y)| to_f64(x) * y)
            .sum();
        let slope = (pf * sum_xy - sum_x * sum_y) / denom;
        let intercept = (sum_y - slope * sum_x) / pf;
        out[i] = finite(intercept + slope * (pf - 1.0));
    }
    out
}
