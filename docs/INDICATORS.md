# Technical Indicators & Pine Script Guide

Kite CLI includes a modular technical analysis engine with **110 built-in indicators** across 6 categories, plus local **Pine Script v4/v5** execution powered by [`pine-lang`](https://crates.io/crates/pine-lang) (MPL-2.0).

## Keyboard Shortcuts (Chart Context)

All shortcuts are non-overlapping with existing Kite CLI workspace, order, and navigation bindings:

| Key | Action |
|---|---|
| `I` | Open Indicator Browser (search, categories, favorites, recent, Pine Script) |
| `M` | Open Active Indicator Manager (toggle, reorder, configure parameters/colors/panel, remove) |
| `P` | Open Pine Script Editor & Script Manager |
| `Ctrl-I` | Cycle legacy quick indicator (SMA / EMA / Bollinger / RSI / MACD) |
| `i` | Cycle chart interval |
| `v` | Toggle volume bars |
| `h` / `l` | Scan older / newer candles |

### Inside Indicator Browser (`I`)
- `/` or `Ctrl-F`: Focus search bar
- `←` / `→` (or click tab): Switch category (`All`, `Trend`, `Momentum`, `Volatility`, `Volume`, `S/R`, `Other`, `★ Fav`, `Recent`, `Pine`)
- `↑` / `↓` or `j` / `k`: Navigate list
- `s`: Toggle alphabetical vs. default sorting
- `f`: Toggle favorite (`★`)
- `Enter` / `Space` (or double-click): Add indicator to chart
- `m`: Switch to Active Indicator Manager
- `p` / `e`: Open Pine Script Editor
- `Esc` / `q`: Close

### Inside Active Indicator Manager (`M`)
- `↑` / `↓` or `j` / `k`: Select active indicator
- `Space`: Toggle visibility
- `Enter` / `e` (or double-click): Open indicator settings (Visibility, Location: Main Chart / Subpanel, Color, Line Style, Thickness, Parameters)
- `K` / `J`: Reorder indicator up / down
- `Delete` / `d` / `x`: Remove indicator
- `a` / `i`: Open Indicator Browser
- `Esc` / `q`: Close

### Inside Pine Script Editor (`P`)
- `Tab` / `Shift+Tab`: Cycle focus between Saved Scripts, Script Name, Source Editor, and Import `.pine` Path
- `Ctrl-S`: Validate and save script locally (`<config_dir>/kite/pine_scripts/<id>.pine`)
- `Ctrl-E` or `Ctrl-Enter`: Validate, save, and apply to active chart
- `Ctrl-N`: New script from template
- `Ctrl-O`: Focus Saved Scripts list (`Enter` loads, `Delete` removes)
- `Ctrl-I`: Focus `.pine` file import path (`Enter` imports)
- `Ctrl-Z` / `Ctrl-Shift-Z` (or `Ctrl-Y`): Undo / Redo
- `Esc`: Close

## Built-in Indicators (110)

- **Trend (25):** SMA, EMA, WMA, VWMA, HMA, DEMA, TEMA, ZLEMA, KAMA, ALMA, SMMA (RMA), T3, McGinley Dynamic, FRAMA, VIDYA, Supertrend, Ichimoku Cloud, Parabolic SAR, ADX (+DI/-DI), Aroon, Vortex Indicator, Linear Regression Line, Donchian Channels, Keltner Channels, Moving Average Ribbon.
- **Momentum (24):** RSI, Stochastic, Stochastic RSI, MACD, CCI, ROC, Momentum, Williams %R, Ultimate Oscillator, Awesome Oscillator, TRIX, TSI, Fisher Transform, Chande Momentum Oscillator (CMO), Relative Vigor Index (RVI), PPO, DPO, Elder Ray, Connors RSI, Relative Strength (Price/SMA), Know Sure Thing (KST), Coppock Curve, Balance of Power (BOP), Stochastic Momentum Index (SMI).
- **Volatility (14):** ATR, NATR, Bollinger Bands, Bollinger Band Width, Bollinger %B, Historical Volatility, Chaikin Volatility, Standard Deviation, True Range, Ulcer Index, Donchian Channel Width, Keltner Channel Width, Mass Index, Relative Volatility Index.
- **Volume (20):** OBV, Session VWAP, Anchored VWAP, MFI, CMF, ADL, Chaikin Oscillator, Force Index, Ease of Movement, Volume ROC, Volume SMA, Volume EMA, Relative Volume (RVOL), PVT, NVI, PVI, Volume Oscillator, Raw Money Flow, Klinger Volume Oscillator, Volume Profile (POC / VAH / VAL).
- **Support, Resistance & Price Levels (12):** Standard Pivots, Fibonacci Retracement, Fibonacci Extension, Camarilla Pivots, Woodie's Pivots, Floor Trader Pivots, Previous Day High/Low, Previous Week High/Low, Previous Month High/Low, Opening Range High/Low, DeMark Pivots, Rolling High/Low Envelope.
- **Other & Chart Systems (15):** Heikin Ashi, Renko Levels, Kagi Levels, Zig Zag, Bill Williams Fractals, Alligator, Gator Oscillator, Market Facilitation Index, Choppiness Index, Elder Impulse System, Supertrend Bands, Linear Regression Slope, Linear Regression R², Price Z-Score, Variance Ratio.

## Pine Script Compatibility & Sandboxing

- **Engine:** `pine-lang` `0.2.6` (from `ferranbt/pinecone`), licensed under **MPL-2.0** (commercial use and redistribution permitted).
- **Supported:** Pine Script v4 and v5 (`//@version=4`, `//@version=5`), `indicator(...)` / `study(...)` metadata (`overlay=true/false`), `ta.*` built-ins, `math.*`, `plot(...)` series outputs, `var` state persistence, and `input.*` declarations.
- **Sandboxing & Safety:** Scripts execute locally in-process over Kite OHLCV bars with **no filesystem, network, or OS access** and a per-execution **750ms timeout** guard.
- **Unsupported / Limitations:** `request.security` external symbol fetching, `strategy.*` order execution on live Kite accounts, and rich drawing primitives (`box.new`, `label.new`, `table.new`, `bgcolor`) are not rendered in the terminal chart; compilation and runtime errors are surfaced directly in the editor status bar.

## Building & Testing

```sh
cargo build --release
cargo test --lib
```
