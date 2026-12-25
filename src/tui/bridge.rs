#![allow(clippy::missing_errors_doc, clippy::needless_pass_by_value)]
use crate::tui::app::{App, ChartTarget};
use crate::tui::candles::SeriesKey;
use crate::tui::data::{Candle, ChartInterval, DataEvent};
use crate::tui::event::{self, AppEvent};
use crate::tui::marketwatch::State as WatchState;
use crate::tui::notes::Pad;
use crate::tui::settings::Settings;
use crate::tui::workspace::{PaneId, Preset};
use anyhow::{Context, Result, bail};
use kiteconnect::KiteConnect;
use kiteconnect::ticker::{Tick, TickerEvent};
use serde::Deserialize;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;

pub fn check_prebuilt_bridge(
    kite_bin: String,
    symbol: String,
    interval: ChartInterval,
) -> Result<(ChartTarget, usize)> {
    let kite_bin = resolve_kite_bin(kite_bin);
    let target = resolve_symbol(&kite_bin, &symbol)?;
    let candles = fetch_candles(&kite_bin, target.instrument_token, interval)?;
    Ok((target, candles.len()))
}

pub async fn run_prebuilt_bridge(
    kite_bin: String,
    symbol: String,
    interval: ChartInterval,
) -> Result<()> {
    let kite_bin = resolve_kite_bin(kite_bin);
    let target = resolve_symbol(&kite_bin, &symbol)?;
    let candles = fetch_candles(&kite_bin, target.instrument_token, interval)?;

    let (events_tx, mut events_rx) = mpsc::channel::<AppEvent>(256);
    let client = KiteConnect::builder("bridge-client").build()?;
    let settings = Settings::default();
    let mut app = App::new(
        client,
        events_tx.clone(),
        WatchState::remote(None, "KiteBridge".to_string(), None),
        Pad::default(),
        true,
        &settings,
    );
    app.bridge_mode = true;

    app.switch_workspace(Preset::Trading);
    app.focus_pane(PaneId::TradingChart);
    app.toggle_maximize();
    app.trading_chart.resolve(Some(target.clone()));
    while app.trading_chart.interval() != interval {
        app.trading_chart.cycle_interval();
    }
    app.candles
        .insert(SeriesKey::new(target.instrument_token, interval), candles);

    spawn_tick_stream(kite_bin.clone(), target.instrument_token, events_tx.clone());

    let _input = event::spawn_terminal_events(events_tx.clone());
    let _timer = event::spawn_timer(events_tx.clone());

    let mut terminal = super::setup_terminal()?;
    let mut last_interval = interval;

    let res = loop {
        let cur_interval = app.trading_chart.interval();
        if cur_interval != last_interval {
            last_interval = cur_interval;
            let key = SeriesKey::new(target.instrument_token, cur_interval);
            if !app.candles.contains(key) {
                let bin = kite_bin.clone();
                let tok = target.instrument_token;
                let tx = events_tx.clone();
                std::thread::spawn(move || {
                    if let Ok(bars) = fetch_candles(&bin, tok, cur_interval) {
                        let _ = tx.blocking_send(AppEvent::Data(DataEvent::Candles {
                            token: tok,
                            interval: cur_interval,
                            result: Ok(bars),
                        }));
                    }
                });
            }
        }

        if app.trading_chart.target().is_none() {
            app.trading_chart.resolve(Some(target.clone()));
        }
        if let Err(err) = terminal.draw(|frame| super::ui::draw(frame, &app)) {
            break Err(err.into());
        }
        let Some(ev) = events_rx.recv().await else {
            break Ok(());
        };
        app.on_event(ev);
        while let Ok(ev) = events_rx.try_recv() {
            app.on_event(ev);
        }
        if app.should_quit {
            break Ok(());
        }
    };

    super::restore_terminal(&mut terminal);
    res
}

fn resolve_kite_bin(kite_bin: String) -> String {
    if kite_bin == "kite"
        && let Ok(local_app) = std::env::var("LOCALAPPDATA")
    {
        let candidate = std::path::PathBuf::from(local_app)
            .join("Programs")
            .join("kite")
            .join("kite.exe");
        if candidate.exists() {
            return candidate.to_string_lossy().into_owned();
        }
    }
    kite_bin
}

fn resolve_symbol(kite_bin: &str, symbol: &str) -> Result<ChartTarget> {
    let out = Command::new(kite_bin)
        .args(["market", "resolve", symbol, "--json"])
        .output()
        .with_context(|| format!("failed to execute `{kite_bin} market resolve`"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("`{kite_bin} market resolve` failed: {err}");
    }
    let val: Value =
        serde_json::from_slice(&out.stdout).context("invalid JSON from `kite market resolve`")?;
    let first = val
        .get("matches")
        .and_then(|m| m.as_array())
        .and_then(|arr| arr.first())
        .context("no matching instrument found")?;

    let token = first
        .get("instrument_token")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .context("missing instrument_token in resolve output")?;
    let exchange = first
        .get("exchange")
        .and_then(Value::as_str)
        .unwrap_or("NSE")
        .to_string();
    let tradingsymbol = first
        .get("tradingsymbol")
        .and_then(Value::as_str)
        .unwrap_or(symbol)
        .to_string();

    Ok(ChartTarget {
        exchange: exchange.clone(),
        tradingsymbol: tradingsymbol.clone(),
        instrument_token: token,
        row_identity: format!("{exchange}:{tradingsymbol}:{token}"),
    })
}

fn interval_api_name(interval: ChartInterval) -> &'static str {
    match interval {
        ChartInterval::M1 => "minute",
        ChartInterval::M5 => "5minute",
        ChartInterval::M15 => "15minute",
        ChartInterval::H1 => "60minute",
        ChartInterval::Day => "day",
    }
}

fn lookback_secs(interval: ChartInterval) -> u64 {
    let days = match interval {
        ChartInterval::M1 => 5,
        ChartInterval::M5 | ChartInterval::M15 => 20,
        ChartInterval::H1 => 60,
        ChartInterval::Day => 365,
    };
    days * 86_400
}

fn format_utc_datetime(secs: u64) -> String {
    let days_since_epoch = secs / 86_400;
    let sod = secs % 86_400;
    let hh = sod / 3_600;
    let mm = (sod % 3_600) / 60;
    let ss = sod % 60;

    let z = days_since_epoch.cast_signed() + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097).cast_unsigned();
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe.cast_signed() + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}

fn fetch_candles(kite_bin: &str, token: u32, interval: ChartInterval) -> Result<Vec<Candle>> {
    let now_ist_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
        + 19_800;
    let from = format_utc_datetime(now_ist_secs.saturating_sub(lookback_secs(interval)));
    let to = format_utc_datetime(now_ist_secs);
    let tok = token.to_string();
    let iv = interval_api_name(interval);

    let out = Command::new(kite_bin)
        .args([
            "historical",
            "candles",
            "--instrument-token",
            &tok,
            "--interval",
            iv,
            "--from",
            &from,
            "--to",
            &to,
            "--json",
        ])
        .output()
        .with_context(|| format!("failed to execute `{kite_bin} historical candles`"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        bail!("`{kite_bin} historical candles` failed: {stderr} {stdout}");
    }
    let val: Value = serde_json::from_slice(&out.stdout)
        .context("invalid JSON from `kite historical candles`")?;
    let rows = val
        .get("candles")
        .or_else(|| val.get("data").and_then(|d| d.get("candles")))
        .and_then(Value::as_array)
        .context("missing candles array in historical response")?;

    let mut candles = Vec::with_capacity(rows.len());
    for row in rows {
        if let Some(arr) = row.as_array()
            && arr.len() >= 6
            && let (Some(ts), Some(o), Some(h), Some(l), Some(c), Some(v)) = (
                arr[0].as_str(),
                arr[1].as_f64(),
                arr[2].as_f64(),
                arr[3].as_f64(),
                arr[4].as_f64(),
                arr[5].as_u64(),
            )
            && let Ok(date) = ts.parse()
        {
            let mut candle = Candle::new(date, c);
            candle.open = o;
            candle.high = h;
            candle.low = l;
            candle.volume = v;
            candles.push(candle);
        } else if let Ok(c) = serde_json::from_value::<Candle>(row.clone()) {
            candles.push(c);
        }
    }
    Ok(candles)
}

#[derive(Deserialize)]
struct BridgeTick {
    instrument_token: u32,
    #[serde(default)]
    last_price: Option<f64>,
}

fn spawn_tick_stream(kite_bin: String, token: u32, tx: mpsc::Sender<AppEvent>) {
    std::thread::spawn(move || {
        let tok = token.to_string();
        let Ok(mut child) = Command::new(&kite_bin)
            .args([
                "stream", "ticks", "--token", &tok, "--mode", "full", "--limit", "0", "--json",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let Some(stdout) = child.stdout.take() else {
            return;
        };
        let _ = tx.blocking_send(AppEvent::Ws(TickerEvent::Connected));
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(bt) = serde_json::from_str::<BridgeTick>(&line) {
                let mut tick = Tick::default();
                tick.instrument_token = bt.instrument_token;
                tick.last_price = bt.last_price;
                if tx
                    .blocking_send(AppEvent::Ws(TickerEvent::Ticks(vec![tick])))
                    .is_err()
                {
                    break;
                }
            }
        }
        let _ = child.kill();
    });
}
