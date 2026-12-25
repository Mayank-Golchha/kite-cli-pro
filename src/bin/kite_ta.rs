use anyhow::Result;
use clap::Parser;
use kite::tui::data::ChartInterval;

#[derive(Parser, Debug)]
#[command(
    name = "kite-ta",
    about = "Technical analysis & Pine Script charting extension backed by the official prebuilt `kite` CLI"
)]
struct Args {
    /// Instrument symbol (e.g. NSE:INFY, NSE:RELIANCE, BSE:SENSEX)
    #[arg(default_value = "NSE:INFY")]
    symbol: String,

    /// Candle interval: 1m, 5m, 15m, 1h, day
    #[arg(short, long, default_value = "5m")]
    interval: String,

    /// Path to the official prebuilt `kite` binary (or set `KITE_BIN`)
    #[arg(long)]
    kite_bin: Option<String>,

    /// Verify instrument resolution and historical candle loading without starting the TUI
    #[arg(long)]
    check: bool,
}

fn parse_interval(raw: &str) -> ChartInterval {
    match raw.to_lowercase().as_str() {
        "1m" | "minute" | "m1" => ChartInterval::M1,
        "15m" | "15minute" | "m15" => ChartInterval::M15,
        "1h" | "60m" | "60minute" | "h1" => ChartInterval::H1,
        "1d" | "d" | "day" => ChartInterval::Day,
        _ => ChartInterval::M5,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let interval = parse_interval(&args.interval);
    let kite_bin = args
        .kite_bin
        .or_else(|| std::env::var("KITE_BIN").ok())
        .unwrap_or_else(|| "kite".to_string());
    if args.check {
        let (target, count) =
            kite::tui::bridge::check_prebuilt_bridge(kite_bin, args.symbol, interval)?;
        println!(
            "OK: {} (token={}) loaded {} candles ({})",
            target.label(),
            target.instrument_token,
            count,
            interval.label()
        );
        return Ok(());
    }
    kite::tui::bridge::run_prebuilt_bridge(kite_bin, args.symbol, interval).await
}
