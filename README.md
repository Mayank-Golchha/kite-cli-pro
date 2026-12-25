# Kite CLI Pro

**Kite CLI Pro** is an extension of [Zerodha Kite CLI (`zerodha/kite-cli`)](https://github.com/zerodha/kite-cli) that upgrades the terminal charting workspace with **110+ built-in technical indicators**, **custom Pine Script v4/v5 support**, **multi-panel oscillators**, and **continuous box-drawing indicator lines** — all powered by live & historical market data from **Kite CLI**.

> Built on top of [`zerodha/kite-cli`](https://github.com/zerodha/kite-cli) · Uses Kite CLI's authenticated REST & WebSocket market data feed · Full keyboard & mouse support

---

## Screenshots

### 110+ Built-in Indicators Browser (`I`)
![Indicator Browser](images/indicators.png)

### Pine Script v4/v5 Editor & Live Charting (`P`)
![Pine Script Editor](images/pinescript.png)

---

## What's Added Over Official Kite CLI

Official `zerodha/kite-cli` ships with 5 basic indicators (`SMA`, `EMA`, `Bollinger Bands`, `RSI`, `MACD`) cycled with a single key. **Kite CLI Pro** extends it with:

- **110 Built-in Technical Indicators** across 6 categories ([full indicator list](docs/INDICATORS.md)):
  - **Trend (25):** SMA, EMA, WMA, VWMA, HMA, DEMA, TEMA, ZLEMA, KAMA, ALMA, SMMA (RMA), T3, McGinley Dynamic, FRAMA, VIDYA, Supertrend, Ichimoku Cloud, Parabolic SAR, ADX (+DI/-DI), Aroon, Vortex, Linear Regression, Donchian Channels, Keltner Channels, Moving Average Ribbon.
  - **Momentum (24):** RSI, Stochastic, Stochastic RSI, MACD, CCI, ROC, Momentum, Williams %R, Ultimate Oscillator, Awesome Oscillator, TRIX, TSI, Fisher Transform, CMO, RVI, PPO, DPO, Elder Ray, Connors RSI, Relative Strength, KST, Coppock Curve, Balance of Power, SMI.
  - **Volatility (14):** ATR, NATR, Bollinger Bands, BB Width, BB %B, Historical Volatility, Chaikin Volatility, Standard Deviation, True Range, Ulcer Index, Donchian Width, Keltner Width, Mass Index, Relative Volatility Index.
  - **Volume (20):** OBV, Session VWAP, Anchored VWAP, MFI, CMF, ADL, Chaikin Oscillator, Force Index, Ease of Movement, Volume ROC, Volume SMA, Volume EMA, Relative Volume, PVT, NVI, PVI, Volume Oscillator, Raw Money Flow, Klinger Volume Oscillator, Volume Profile (POC/VAH/VAL).
  - **Support, Resistance & Price Levels (12):** Standard, Camarilla, Woodie's, Floor, and DeMark Pivots; Fibonacci Retracement & Extension; Previous Day/Week/Month High/Low; Opening Range High/Low; Rolling High/Low Envelope.
  - **Other & Chart Systems (15):** Heikin Ashi, Renko Levels, Kagi Levels, Zig Zag, Bill Williams Fractals, Alligator, Gator Oscillator, Market Facilitation Index, Choppiness Index, Elder Impulse System, Supertrend Bands, Linear Regression Slope, Linear Regression R², Price Z-Score, Variance Ratio.
- **Pine Script v4/v5 Engine** (powered by [`pine-lang`](https://crates.io/crates/pine-lang), MPL-2.0):
  - Write, edit, import (`.pine`), validate, save locally, and apply custom Pine Script indicators directly to historical and live charts.
  - Sandboxed local execution over Kite CLI OHLCV candles with a 750ms timeout guard and clear compile/runtime error reporting.
- **Interactive Indicator Browser (`I`) & Active Manager (`M`)**:
  - Search (`/`), category tabs (`←`/`→`), alphabetical sort (`s`), favorites (`f`), recently used, multi-indicator overlays & independent oscillator subpanels, per-indicator colors, line styles, thickness, and live parameter editing.
- **Companion Data Bridge (`kite-ta`)**:
  - Also includes `kite-ta`, a standalone charting launcher that pulls historical candles and live WebSocket ticks directly from an existing official `kite` CLI installation.

---

## Installation (For Non-Programmers)

You do **not** need Rust, Git, or any programming tools to install Kite CLI Pro. Running the installer installs the **`kite` command itself** (with all standard Kite CLI features **plus** the 110+ indicators and Pine Script engine built in).

### Windows (PowerShell)

Open **PowerShell** and run:

```powershell
irm https://raw.githubusercontent.com/Mayank-Golchha/kite-cli-pro/main/scripts/install.ps1 | iex
```

### Linux & macOS

Open your terminal and run:

```sh
curl -fsSL https://raw.githubusercontent.com/Mayank-Golchha/kite-cli-pro/main/scripts/install.sh | sh
```

### Manual Download
Download the prebuilt archive for your platform from the [Releases](https://github.com/Mayank-Golchha/kite-cli-pro/releases) page, extract `kite` (or `kite.exe`), and place it in a folder on your `PATH`.

---

## How to Run & Login

1. **Log in to your Zerodha Kite account first** (required for live & historical market data):
   ```sh
   kite auth login
   ```
   Follow the prompts for your Kite User ID, password, and 2FA code. *(You can also run `kite` directly and sign in on the interactive login screen.)*

2. **Launch Kite CLI Pro**:
   ```sh
   kite
   ```
3. **Open a Chart & Use Indicators / Pine Script**:
   - Press `2` to switch to the **Trading** workspace (or press `c` on any holding/order row).
   - Press `Tab` until the **`> Chart`** pane is focused.
   - Press **`I`** → Open the **110+ Indicator Browser** (`/` to search, `←`/`→` for categories, `Enter` to add)
   - Press **`M`** → Open the **Active Indicator Manager** (`Space` to toggle, `Enter` for settings/colors/subpanel, `K`/`J` to reorder, `Delete` to remove)
   - Press **`P`** → Open the **Pine Script Editor** (`Ctrl+S` to save, **`Ctrl+E`** to validate & apply to chart, `Ctrl+I` to import `.pine`)
   - Press **`Ctrl+I`** → Quick-cycle the original 5 indicators (`SMA`, `EMA`, `Bollinger`, `RSI`, `MACD`)
   - Scroll the chart with the **mouse wheel**, **`H`/`L`** (10 bars), or **`h`/`l`** (1 bar)

### Example Pine Script

Paste this into the Pine Script Editor (`P`) and press **`Ctrl+E`** to apply:

```pinescript
//@version=5
indicator("Dual EMA Crossover", overlay=true)
fast = ta.ema(close, 9)
slow = ta.ema(close, 21)
plot(fast, title="Fast EMA", color=color.blue)
plot(slow, title="Slow EMA", color=color.orange)
```

More examples are included in [`examples/pine_scripts/`](examples/pine_scripts/).

---

## Building from Source (Developers)

Requires Rust 1.99+ (`rust-toolchain.toml`):

```sh
git clone --recursive https://github.com/Mayank-Golchha/kite-cli-pro.git
cd kite-cli-pro
cargo build --release
cargo test --lib
```

To embed Kite API endpoints into a source build (or configure via `config.json` / environment variables), set `KITE_API_ROOT`, `KITE_DEFAULT_API_KEY`, and `KITE_TICKER_URL` before building. See [docs/guide/configuration.md](docs/guide/configuration.md) and [docs/INDICATORS.md](docs/INDICATORS.md) for full details.

---

## Credits & License

- Built as an extension of **[Zerodha Kite CLI](https://github.com/zerodha/kite-cli)** (MIT License) — all core trading, portfolio, option chain, order execution, and market data connectivity come from `kite-cli`.
- Pine Script execution powered by **[`ferranbt/pinecone` (`pine-lang`)](https://github.com/ferranbt/pinecone)** (MPL-2.0 License).
- Licensed under the [MIT License](LICENSE).
