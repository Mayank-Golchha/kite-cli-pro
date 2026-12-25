use super::types::{DisplayLocation, IndicatorCategory, IndicatorSpec, ParamKind, ParamSpec};

const fn p_int(name: &'static str, min: i64, max: i64, default: i64, step: i64) -> ParamSpec {
    ParamSpec {
        name,
        kind: ParamKind::Int {
            min,
            max,
            default,
            step,
        },
    }
}

const fn p_float(name: &'static str, min: f64, max: f64, default: f64, step: f64) -> ParamSpec {
    ParamSpec {
        name,
        kind: ParamKind::Float {
            min,
            max,
            default,
            step,
        },
    }
}

const P_LEN_20: &[ParamSpec] = &[p_int("Length", 1, 500, 20, 1)];
const P_LEN_14: &[ParamSpec] = &[p_int("Length", 1, 500, 14, 1)];
const P_LEN_10: &[ParamSpec] = &[p_int("Length", 1, 500, 10, 1)];
const P_LEN_9: &[ParamSpec] = &[p_int("Length", 1, 500, 9, 1)];
const P_LEN_50: &[ParamSpec] = &[p_int("Length", 2, 500, 50, 5)];
const P_NONE: &[ParamSpec] = &[];
const P_BB: &[ParamSpec] = &[
    p_int("Length", 1, 500, 20, 1),
    p_float("StdDev", 0.1, 5.0, 2.0, 0.1),
];
const P_MACD: &[ParamSpec] = &[
    p_int("Fast", 1, 200, 12, 1),
    p_int("Slow", 1, 300, 26, 1),
    p_int("Signal", 1, 100, 9, 1),
];
const P_STOCH: &[ParamSpec] = &[
    p_int("K Length", 1, 200, 14, 1),
    p_int("K Smooth", 1, 50, 3, 1),
    p_int("D Smooth", 1, 50, 3, 1),
];
const P_SUPERTREND: &[ParamSpec] = &[
    p_int("ATR Period", 1, 200, 10, 1),
    p_float("Multiplier", 0.5, 10.0, 3.0, 0.25),
];
const P_ICHIMOKU: &[ParamSpec] = &[
    p_int("Conversion", 1, 100, 9, 1),
    p_int("Base", 1, 200, 26, 1),
    p_int("Span B", 1, 300, 52, 1),
];
const P_PSAR: &[ParamSpec] = &[
    p_float("Step", 0.005, 0.2, 0.02, 0.005),
    p_float("Max AF", 0.05, 1.0, 0.2, 0.02),
];
const P_ALMA: &[ParamSpec] = &[
    p_int("Length", 2, 200, 9, 1),
    p_float("Offset", 0.0, 1.0, 0.85, 0.05),
    p_float("Sigma", 0.5, 20.0, 6.0, 0.5),
];
const P_T3: &[ParamSpec] = &[
    p_int("Length", 1, 200, 5, 1),
    p_float("VFactor", 0.1, 1.0, 0.7, 0.05),
];
const P_VIDYA: &[ParamSpec] = &[
    p_int("CMO Length", 2, 200, 9, 1),
    p_int("EMA Length", 2, 200, 12, 1),
];
const P_KELTNER: &[ParamSpec] = &[
    p_int("Length", 1, 200, 20, 1),
    p_float("ATR Mult", 0.5, 6.0, 2.0, 0.25),
];
const P_UO: &[ParamSpec] = &[
    p_int("Short", 1, 50, 7, 1),
    p_int("Medium", 2, 100, 14, 1),
    p_int("Long", 3, 200, 28, 1),
];
const P_TSI: &[ParamSpec] = &[
    p_int("Long", 2, 200, 25, 1),
    p_int("Short", 1, 100, 13, 1),
];
const P_CHAIKIN_VOL: &[ParamSpec] = &[
    p_int("EMA Length", 2, 100, 10, 1),
    p_int("ROC Length", 1, 100, 10, 1),
];
const P_CHAIKIN_OSC: &[ParamSpec] = &[
    p_int("Fast", 1, 50, 3, 1),
    p_int("Slow", 2, 100, 10, 1),
];
const P_VOL_OSC: &[ParamSpec] = &[
    p_int("Fast", 1, 50, 5, 1),
    p_int("Slow", 2, 100, 10, 1),
];
const P_KLINGER: &[ParamSpec] = &[
    p_int("Fast", 5, 100, 34, 1),
    p_int("Slow", 10, 200, 55, 1),
];
const P_MASS: &[ParamSpec] = &[
    p_int("EMA Length", 2, 50, 9, 1),
    p_int("Sum Length", 5, 100, 25, 1),
];
const P_ANCHOR: &[ParamSpec] = &[p_int("Bars Back", 1, 500, 20, 5)];
const P_BINS: &[ParamSpec] = &[p_int("Bins", 4, 100, 24, 2)];
const P_OR: &[ParamSpec] = &[p_int("Opening Bars", 1, 24, 3, 1)];
const P_RENKO: &[ParamSpec] = &[p_float("Brick (0=Auto)", 0.0, 1000.0, 0.0, 0.5)];
const P_PCT_REV: &[ParamSpec] = &[p_float("Reversal %", 0.1, 25.0, 1.0, 0.25)];
const P_ZIGZAG: &[ParamSpec] = &[p_float("Deviation %", 0.5, 25.0, 3.0, 0.5)];

const fn spec(
    id: &'static str,
    name: &'static str,
    short_name: &'static str,
    category: IndicatorCategory,
    default_location: DisplayLocation,
    description: &'static str,
    params: &'static [ParamSpec],
    fixed_bounds: Option<(f64, f64)>,
) -> IndicatorSpec {
    IndicatorSpec {
        id,
        name,
        short_name,
        category,
        default_location,
        description,
        params,
        fixed_bounds,
    }
}

pub const CATALOG: &[IndicatorSpec] = &[
    // A. Trend (25)
    spec("sma", "Simple Moving Average", "SMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Arithmetic mean of closing prices over N periods.", P_LEN_20, None),
    spec("ema", "Exponential Moving Average", "EMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Exponentially weighted moving average giving more weight to recent prices.", P_LEN_20, None),
    spec("wma", "Weighted Moving Average", "WMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Linearly weighted moving average emphasizing recent closes.", P_LEN_20, None),
    spec("vwma", "Volume Weighted Moving Average", "VWMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Moving average weighted by bar volume.", P_LEN_20, None),
    spec("hma", "Hull Moving Average", "HMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Fast, smooth moving average reducing lag via weighted averages.", P_LEN_20, None),
    spec("dema", "Double Exponential Moving Average", "DEMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "2*EMA - EMA(EMA) for reduced lag trend tracking.", P_LEN_20, None),
    spec("tema", "Triple Exponential Moving Average", "TEMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Triple-smoothed EMA reducing lag while filtering noise.", P_LEN_20, None),
    spec("zlema", "Zero-Lag Exponential Moving Average", "ZLEMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "EMA applied to momentum-adjusted prices to eliminate lag.", P_LEN_20, None),
    spec("kama", "Kaufman Adaptive Moving Average", "KAMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Adapts smoothing speed to price efficiency ratio.", P_LEN_10, None),
    spec("alma", "Arnaud Legoux Moving Average", "ALMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Gaussian-weighted moving average with configurable offset and sigma.", P_ALMA, None),
    spec("smma", "Smoothed Moving Average (RMA)", "SMMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Wilder's smoothed moving average.", P_LEN_14, None),
    spec("t3", "Tillson T3 Moving Average", "T3", IndicatorCategory::Trend, DisplayLocation::Overlay, "Six-stage EMA filter for ultra-smooth trend following.", P_T3, None),
    spec("mcginley", "McGinley Dynamic", "MCG", IndicatorCategory::Trend, DisplayLocation::Overlay, "Self-adjusting moving average that tracks market speed.", P_LEN_14, None),
    spec("frama", "Fractal Adaptive Moving Average", "FRAMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Uses fractal dimension to adapt smoothing dynamically.", P_LEN_14, None),
    spec("vidya", "Variable Index Dynamic Average", "VIDYA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Chande's adaptive EMA scaled by CMO volatility.", P_VIDYA, None),
    spec("supertrend", "Supertrend", "ST", IndicatorCategory::Trend, DisplayLocation::Overlay, "ATR-based trend-following overlay flipping between support and resistance.", P_SUPERTREND, None),
    spec("ichimoku", "Ichimoku Cloud", "ICHI", IndicatorCategory::Trend, DisplayLocation::Overlay, "Tenkan, Kijun, Senkou A/B cloud, and Chikou span.", P_ICHIMOKU, None),
    spec("psar", "Parabolic SAR", "PSAR", IndicatorCategory::Trend, DisplayLocation::Overlay, "Stop-and-reverse trailing dots for trend reversals.", P_PSAR, None),
    spec("adx", "Average Directional Index", "ADX", IndicatorCategory::Trend, DisplayLocation::Panel, "Trend strength (ADX) with +DI and -DI directional lines.", P_LEN_14, Some((0.0, 100.0))),
    spec("aroon", "Aroon", "AROON", IndicatorCategory::Trend, DisplayLocation::Panel, "Measures time since highest high and lowest low.", P_LEN_14, Some((0.0, 100.0))),
    spec("vortex", "Vortex Indicator", "VI", IndicatorCategory::Trend, DisplayLocation::Panel, "Identifies trend direction via positive and negative vortex lines.", P_LEN_14, None),
    spec("linreg", "Linear Regression Line", "LSMA", IndicatorCategory::Trend, DisplayLocation::Overlay, "Least-squares regression endpoint value over N bars.", P_LEN_20, None),
    spec("donchian", "Donchian Channels", "DC", IndicatorCategory::Trend, DisplayLocation::Overlay, "Highest high, lowest low, and midpoint channel.", P_LEN_20, None),
    spec("keltner", "Keltner Channels", "KC", IndicatorCategory::Trend, DisplayLocation::Overlay, "EMA midline with ATR-based upper and lower channels.", P_KELTNER, None),
    spec("ma_ribbon", "Moving Average Ribbon", "RIBBON", IndicatorCategory::Trend, DisplayLocation::Overlay, "Four cascading EMAs (1x, 2x, 3x, 4x base length).", P_LEN_10, None),

    // B. Momentum (24)
    spec("rsi", "Relative Strength Index", "RSI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Wilder's momentum oscillator bounded between 0 and 100.", P_LEN_14, Some((0.0, 100.0))),
    spec("stochastic", "Stochastic Oscillator", "STOCH", IndicatorCategory::Momentum, DisplayLocation::Panel, "Compares close to high-low range (%K and %D).", P_STOCH, Some((0.0, 100.0))),
    spec("stoch_rsi", "Stochastic RSI", "SRSI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Stochastic oscillator applied to RSI values.", P_STOCH, Some((0.0, 100.0))),
    spec("macd", "MACD", "MACD", IndicatorCategory::Momentum, DisplayLocation::Panel, "Moving Average Convergence Divergence with signal and histogram.", P_MACD, None),
    spec("cci", "Commodity Channel Index", "CCI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Measures price deviation from statistical mean.", P_LEN_20, None),
    spec("roc", "Rate of Change", "ROC", IndicatorCategory::Momentum, DisplayLocation::Panel, "Percentage price change over N periods.", P_LEN_10, None),
    spec("momentum", "Momentum", "MOM", IndicatorCategory::Momentum, DisplayLocation::Panel, "Absolute price difference over N periods.", P_LEN_10, None),
    spec("williams_r", "Williams %R", "%R", IndicatorCategory::Momentum, DisplayLocation::Panel, "Overbought/oversold oscillator from -100 to 0.", P_LEN_14, Some((-100.0, 0.0))),
    spec("ultimate_osc", "Ultimate Oscillator", "UO", IndicatorCategory::Momentum, DisplayLocation::Panel, "Multi-timeframe weighted buying pressure oscillator.", P_UO, Some((0.0, 100.0))),
    spec("awesome_osc", "Awesome Oscillator", "AO", IndicatorCategory::Momentum, DisplayLocation::Panel, "5-period vs 34-period midpoint SMA histogram.", P_NONE, None),
    spec("trix", "TRIX", "TRIX", IndicatorCategory::Momentum, DisplayLocation::Panel, "1-bar rate of change of triple-smoothed EMA.", P_LEN_14, None),
    spec("tsi", "True Strength Index", "TSI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Double-smoothed momentum oscillator bounded in [-100, 100].", P_TSI, Some((-100.0, 100.0))),
    spec("fisher", "Fisher Transform", "FISHER", IndicatorCategory::Momentum, DisplayLocation::Panel, "Converts prices into a Gaussian normal distribution for sharp turning points.", P_LEN_9, None),
    spec("cmo", "Chande Momentum Oscillator", "CMO", IndicatorCategory::Momentum, DisplayLocation::Panel, "Ratio of net up/down momentum in [-100, 100].", P_LEN_14, Some((-100.0, 100.0))),
    spec("rvi", "Relative Vigor Index", "RVI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Compares closing price relative to trading range.", P_LEN_10, None),
    spec("ppo", "Percentage Price Oscillator", "PPO", IndicatorCategory::Momentum, DisplayLocation::Panel, "Percentage difference between fast and slow EMAs.", P_MACD, None),
    spec("dpo", "Detrended Price Oscillator", "DPO", IndicatorCategory::Momentum, DisplayLocation::Panel, "Removes long-term trend to highlight price cycles.", P_LEN_20, None),
    spec("elder_ray", "Elder Ray Index", "ELDER", IndicatorCategory::Momentum, DisplayLocation::Panel, "Bull Power (High - EMA) and Bear Power (Low - EMA).", P_LEN_14, None),
    spec("connors_rsi", "Connors RSI", "CRSI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Composite of RSI(3), Streak RSI(2), and Percent Rank.", P_NONE, Some((0.0, 100.0))),
    spec("relative_strength", "Relative Strength (Price/SMA)", "RS", IndicatorCategory::Momentum, DisplayLocation::Panel, "Percentage distance of price from its N-period SMA.", P_LEN_50, None),
    spec("kst", "Know Sure Thing", "KST", IndicatorCategory::Momentum, DisplayLocation::Panel, "Weighted sum of four smoothed ROC timeframes.", P_NONE, None),
    spec("coppock", "Coppock Curve", "COPP", IndicatorCategory::Momentum, DisplayLocation::Panel, "WMA(10) of ROC(14) + ROC(11) for long-term momentum.", P_NONE, None),
    spec("bop", "Balance of Power", "BOP", IndicatorCategory::Momentum, DisplayLocation::Panel, "Smoothed (Close - Open) / (High - Low) buying/selling strength.", P_LEN_14, Some((-1.0, 1.0))),
    spec("stoch_momentum", "Stochastic Momentum Index", "SMI", IndicatorCategory::Momentum, DisplayLocation::Panel, "Double-smoothed distance of close from median high-low.", P_CHAIKIN_VOL, Some((-100.0, 100.0))),

    // C. Volatility (14)
    spec("atr", "Average True Range", "ATR", IndicatorCategory::Volatility, DisplayLocation::Panel, "Wilder's smoothed True Range measuring volatility.", P_LEN_14, None),
    spec("natr", "Normalized ATR (%)", "NATR", IndicatorCategory::Volatility, DisplayLocation::Panel, "ATR expressed as a percentage of closing price.", P_LEN_14, None),
    spec("bollinger", "Bollinger Bands", "BB", IndicatorCategory::Volatility, DisplayLocation::Overlay, "SMA middle band with standard deviation upper/lower envelopes.", P_BB, None),
    spec("bb_width", "Bollinger Band Width", "BBW", IndicatorCategory::Volatility, DisplayLocation::Panel, "Percentage width between upper and lower Bollinger Bands.", P_BB, None),
    spec("bb_pct_b", "Bollinger %B", "%B", IndicatorCategory::Volatility, DisplayLocation::Panel, "Position of price relative to Bollinger Bands (0=lower, 1=upper).", P_BB, None),
    spec("hist_vol", "Historical Volatility", "HV", IndicatorCategory::Volatility, DisplayLocation::Panel, "Annualized standard deviation of log returns (%).", P_LEN_20, None),
    spec("chaikin_vol", "Chaikin Volatility", "CHV", IndicatorCategory::Volatility, DisplayLocation::Panel, "Rate of change of EMA of high-low spread.", P_CHAIKIN_VOL, None),
    spec("stddev", "Standard Deviation", "STDDEV", IndicatorCategory::Volatility, DisplayLocation::Panel, "Rolling population standard deviation of closing prices.", P_LEN_20, None),
    spec("true_range", "True Range", "TR", IndicatorCategory::Volatility, DisplayLocation::Panel, "Greatest of High-Low, |High-PrevClose|, |Low-PrevClose|.", P_NONE, None),
    spec("ulcer_index", "Ulcer Index", "UI", IndicatorCategory::Volatility, DisplayLocation::Panel, "Measures downside drawdown depth and duration.", P_LEN_14, None),
    spec("donchian_width", "Donchian Channel Width", "DCW", IndicatorCategory::Volatility, DisplayLocation::Panel, "Percentage width of Donchian high-low channel.", P_LEN_20, None),
    spec("keltner_width", "Keltner Channel Width", "KCW", IndicatorCategory::Volatility, DisplayLocation::Panel, "Percentage width of Keltner ATR channel.", P_KELTNER, None),
    spec("mass_index", "Mass Index", "MASS", IndicatorCategory::Volatility, DisplayLocation::Panel, "Detects trend reversals via range expansion/contraction.", P_MASS, None),
    spec("rvi_vol", "Relative Volatility Index", "RVI-V", IndicatorCategory::Volatility, DisplayLocation::Panel, "RSI-like oscillator using standard deviation instead of price change.", P_LEN_14, Some((0.0, 100.0))),

    // D. Volume (20)
    spec("obv", "On-Balance Volume", "OBV", IndicatorCategory::Volume, DisplayLocation::Panel, "Cumulative volume flow based on up/down close direction.", P_NONE, None),
    spec("vwap", "Session VWAP", "VWAP", IndicatorCategory::Volume, DisplayLocation::Overlay, "Intraday volume-weighted average price resetting each session.", P_NONE, None),
    spec("anchored_vwap", "Anchored VWAP", "AVWAP", IndicatorCategory::Volume, DisplayLocation::Overlay, "VWAP anchored N bars back from the latest bar.", P_ANCHOR, None),
    spec("mfi", "Money Flow Index", "MFI", IndicatorCategory::Volume, DisplayLocation::Panel, "Volume-weighted RSI measuring buying/selling pressure.", P_LEN_14, Some((0.0, 100.0))),
    spec("cmf", "Chaikin Money Flow", "CMF", IndicatorCategory::Volume, DisplayLocation::Panel, "Volume-weighted accumulation/distribution over N periods.", P_LEN_20, Some((-1.0, 1.0))),
    spec("adl", "Accumulation/Distribution Line", "ADL", IndicatorCategory::Volume, DisplayLocation::Panel, "Cumulative Money Flow Volume indicator.", P_NONE, None),
    spec("chaikin_osc", "Chaikin Oscillator", "CHO", IndicatorCategory::Volume, DisplayLocation::Panel, "Fast EMA minus slow EMA of Accumulation/Distribution Line.", P_CHAIKIN_OSC, None),
    spec("force_index", "Force Index", "FI", IndicatorCategory::Volume, DisplayLocation::Panel, "EMA of (Close - PrevClose) * Volume.", P_LEN_14, None),
    spec("eom", "Ease of Movement", "EOM", IndicatorCategory::Volume, DisplayLocation::Panel, "Relates price change to volume and high-low range.", P_LEN_14, None),
    spec("vroc", "Volume Rate of Change", "VROC", IndicatorCategory::Volume, DisplayLocation::Panel, "Percentage change in volume over N periods.", P_LEN_14, None),
    spec("vol_sma", "Volume SMA", "VSMA", IndicatorCategory::Volume, DisplayLocation::Panel, "Simple moving average of trading volume.", P_LEN_20, None),
    spec("vol_ema", "Volume EMA", "VEMA", IndicatorCategory::Volume, DisplayLocation::Panel, "Exponential moving average of trading volume.", P_LEN_20, None),
    spec("rvol", "Relative Volume", "RVOL", IndicatorCategory::Volume, DisplayLocation::Panel, "Current bar volume divided by N-period Volume SMA.", P_LEN_20, None),
    spec("pvt", "Price Volume Trend", "PVT", IndicatorCategory::Volume, DisplayLocation::Panel, "Cumulative volume scaled by percentage price change.", P_NONE, None),
    spec("nvi", "Negative Volume Index", "NVI", IndicatorCategory::Volume, DisplayLocation::Panel, "Tracks price changes on bars with decreasing volume.", P_NONE, None),
    spec("pvi", "Positive Volume Index", "PVI", IndicatorCategory::Volume, DisplayLocation::Panel, "Tracks price changes on bars with increasing volume.", P_NONE, None),
    spec("vol_osc", "Volume Oscillator", "VOSC", IndicatorCategory::Volume, DisplayLocation::Panel, "Percentage difference between fast and slow Volume EMAs.", P_VOL_OSC, None),
    spec("money_flow", "Raw Money Flow", "MF", IndicatorCategory::Volume, DisplayLocation::Panel, "Typical Price multiplied by bar Volume.", P_NONE, None),
    spec("klinger", "Klinger Volume Oscillator", "KVO", IndicatorCategory::Volume, DisplayLocation::Panel, "Long-term vs short-term EMA of directional volume force.", P_KLINGER, None),
    spec("vol_profile", "Volume Profile (POC/VAH/VAL)", "VP", IndicatorCategory::Volume, DisplayLocation::Overlay, "Point of Control and 70% Value Area High/Low from OHLCV bins.", P_BINS, None),

    // E. Support, Resistance & Price Levels (12)
    spec("pivot_standard", "Standard Pivot Points", "PIVOT", IndicatorCategory::Levels, DisplayLocation::Overlay, "Classic prior-session HLC pivot with R1/R2 and S1/S2.", P_NONE, None),
    spec("fib_retracement", "Fibonacci Retracement", "FIB", IndicatorCategory::Levels, DisplayLocation::Overlay, "Retracement levels (23.6%, 38.2%, 50%, 61.8%, 78.6%) over lookback.", P_LEN_50, None),
    spec("fib_extension", "Fibonacci Extension", "FIBEXT", IndicatorCategory::Levels, DisplayLocation::Overlay, "Extension targets (127.2%, 161.8%, 200%, 261.8%) from swing range.", P_LEN_50, None),
    spec("pivot_camarilla", "Camarilla Pivots", "CAM", IndicatorCategory::Levels, DisplayLocation::Overlay, "Intraday Camarilla R1-R3 and S1-S3 breakout/reversion levels.", P_NONE, None),
    spec("pivot_woodie", "Woodie's Pivots", "WOODIE", IndicatorCategory::Levels, DisplayLocation::Overlay, "Open-weighted pivot points with R1/R2 and S1/S2.", P_NONE, None),
    spec("pivot_floor", "Floor Trader Pivots", "FLOOR", IndicatorCategory::Levels, DisplayLocation::Overlay, "Full floor pivot grid with R1-R3 and S1-S3.", P_NONE, None),
    spec("prev_day_hl", "Previous Day High / Low", "PDHL", IndicatorCategory::Levels, DisplayLocation::Overlay, "Prior trading day high and low horizontal levels.", P_NONE, None),
    spec("prev_week_hl", "Previous Week High / Low", "PWHL", IndicatorCategory::Levels, DisplayLocation::Overlay, "Prior ISO week high and low horizontal levels.", P_NONE, None),
    spec("prev_month_hl", "Previous Month High / Low", "PMHL", IndicatorCategory::Levels, DisplayLocation::Overlay, "Prior calendar month high and low horizontal levels.", P_NONE, None),
    spec("opening_range", "Opening Range High / Low", "ORB", IndicatorCategory::Levels, DisplayLocation::Overlay, "High and low of the first N bars of each session.", P_OR, None),
    spec("pivot_demark", "DeMark Pivot Points", "DEMARK", IndicatorCategory::Levels, DisplayLocation::Overlay, "Directional DeMark P, R1, and S1 levels.", P_NONE, None),
    spec("price_channel_hl", "Rolling High / Low Envelope", "HILO", IndicatorCategory::Levels, DisplayLocation::Overlay, "Rolling N-bar highest high and lowest low.", P_LEN_20, None),

    // F. Other & Chart Systems (15)
    spec("heikin_ashi", "Heikin Ashi", "HA", IndicatorCategory::Other, DisplayLocation::Overlay, "Smoothed Heikin Ashi open and close trend lines.", P_NONE, None),
    spec("renko", "Renko Brick Levels", "RENKO", IndicatorCategory::Other, DisplayLocation::Overlay, "Price-step Renko brick close levels (auto or fixed brick).", P_RENKO, None),
    spec("kagi", "Kagi Reversal Levels", "KAGI", IndicatorCategory::Other, DisplayLocation::Overlay, "Percentage-reversal Kagi trend levels.", P_PCT_REV, None),
    spec("zigzag", "Zig Zag", "ZIGZAG", IndicatorCategory::Other, DisplayLocation::Overlay, "Filters noise below N% deviation to mark swing pivots.", P_ZIGZAG, None),
    spec("fractals", "Bill Williams Fractals", "FRAC", IndicatorCategory::Other, DisplayLocation::Overlay, "5-bar swing high and swing low fractal markers.", P_NONE, None),
    spec("alligator", "Bill Williams Alligator", "GATOR-MA", IndicatorCategory::Other, DisplayLocation::Overlay, "Shifted SMMA Jaw (13,8), Teeth (8,5), and Lips (5,3).", P_NONE, None),
    spec("gator", "Gator Oscillator", "GATOR", IndicatorCategory::Other, DisplayLocation::Panel, "Histogram of Alligator Jaw-Teeth and Teeth-Lips spreads.", P_NONE, None),
    spec("bw_mfi", "Market Facilitation Index", "BWMFI", IndicatorCategory::Other, DisplayLocation::Panel, "Bill Williams (High - Low) / Volume efficiency histogram.", P_NONE, None),
    spec("choppiness", "Choppiness Index", "CHOP", IndicatorCategory::Other, DisplayLocation::Panel, "Measures market choppiness vs trendiness on [0, 100].", P_LEN_14, Some((0.0, 100.0))),
    spec("elder_impulse", "Elder Impulse System", "IMPULSE", IndicatorCategory::Other, DisplayLocation::Panel, "Combines EMA slope and MACD-Histogram slope (+1 Bull, -1 Bear).", P_LEN_14, Some((-1.5, 1.5))),
    spec("supertrend_bands", "Supertrend Bands", "ST-BAND", IndicatorCategory::Other, DisplayLocation::Overlay, "Dashed Supertrend upper and lower volatility bands.", P_SUPERTREND, None),
    spec("linreg_slope", "Linear Regression Slope", "LR-SLP", IndicatorCategory::Other, DisplayLocation::Panel, "Slope of the N-bar linear regression line.", P_LEN_14, None),
    spec("linreg_r2", "Linear Regression R-Squared", "LR-R2", IndicatorCategory::Other, DisplayLocation::Panel, "Coefficient of determination [0, 1] measuring trend linearity.", P_LEN_14, Some((0.0, 1.0))),
    spec("zscore", "Price Z-Score", "ZSCORE", IndicatorCategory::Other, DisplayLocation::Panel, "Standard deviations of close from its N-period SMA.", P_LEN_20, None),
    spec("hurst_proxy", "Variance Ratio (Trend/MR)", "VR", IndicatorCategory::Other, DisplayLocation::Panel, "2-lag return variance ratio (>1 trending, <1 mean-reverting).", P_LEN_20, None),
];

pub fn spec_by_id(id: &str) -> Option<&'static IndicatorSpec> {
    CATALOG.iter().find(|s| s.id == id)
}
