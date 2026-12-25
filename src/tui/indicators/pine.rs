use super::math::finite;
use super::types::{
    ColorChoice, DisplayLocation, IndicatorOutput, LineStyle, OutputLine, ParamValue,
};
use crate::tui::data::Candle;
use pine_lang::core::{Data, DefaultPineOutput, InputValue, Ohlcv};
use pine_lang::diagnostics::Severity;
use pine_lang::{RunResult, ScriptBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEFAULT_TIMEOUT_MS: u64 = 750;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PineScriptEntry {
    pub id: String,
    pub name: String,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub struct PineMetadata {
    pub title: Option<String>,
    pub overlay: bool,
    pub inputs: Vec<(String, ParamValue)>,
}

#[derive(Debug, Clone, Default)]
pub struct PineScriptStore {
    pub scripts: Vec<PineScriptEntry>,
    dir: Option<PathBuf>,
}

impl PineScriptStore {
    pub fn load_default() -> Self {
        let dir = dirs::config_dir().map(|d| d.join("kite").join("pine_scripts"));
        Self::load_from_dir(dir)
    }

    pub fn load_from_dir(dir: Option<PathBuf>) -> Self {
        let mut scripts = Vec::new();
        if let Some(ref path) = dir
            && let Ok(entries) = std::fs::read_dir(path)
        {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("pine")
                    && let Ok(source) = std::fs::read_to_string(&p)
                {
                    let stem = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("custom")
                        .to_string();
                    let name = extract_title(&source).unwrap_or_else(|| stem.clone());
                    scripts.push(PineScriptEntry {
                        id: stem,
                        name,
                        source,
                    });
                }
            }
        }
        scripts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Self { scripts, dir }
    }

    pub fn get(&self, id: &str) -> Option<&PineScriptEntry> {
        self.scripts.iter().find(|s| s.id == id)
    }

    pub fn save_script(
        &mut self,
        id: &str,
        name: &str,
        source: &str,
    ) -> Result<PineScriptEntry, String> {
        let clean_id = sanitize_id(id);
        let entry = PineScriptEntry {
            id: clean_id.clone(),
            name: if name.trim().is_empty() {
                clean_id.clone()
            } else {
                name.trim().to_string()
            },
            source: source.to_string(),
        };
        if let Some(ref dir) = self.dir {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("Failed to create pine_scripts dir: {e}"))?;
            let path = dir.join(format!("{clean_id}.pine"));
            std::fs::write(&path, source)
                .map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
        }
        if let Some(existing) = self.scripts.iter_mut().find(|s| s.id == clean_id) {
            *existing = entry.clone();
        } else {
            self.scripts.push(entry.clone());
            self.scripts
                .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        }
        Ok(entry)
    }

    pub fn delete_script(&mut self, id: &str) -> Result<(), String> {
        self.scripts.retain(|s| s.id != id);
        if let Some(ref dir) = self.dir {
            let path = dir.join(format!("{id}.pine"));
            if path.exists() {
                std::fs::remove_file(&path)
                    .map_err(|e| format!("Failed to remove {}: {e}", path.display()))?;
            }
        }
        Ok(())
    }

    pub fn import_file(&mut self, path: &Path) -> Result<PineScriptEntry, String> {
        let source = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("imported");
        let name = extract_title(&source).unwrap_or_else(|| stem.to_string());
        self.save_script(stem, &name, &source)
    }
}

fn sanitize_id(raw: &str) -> String {
    let s: String = raw
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() {
        "custom_script".to_string()
    } else {
        s
    }
}

pub fn extract_title(source: &str) -> Option<String> {
    for line in source.lines() {
        let trimmed = line.trim();
        if (trimmed.starts_with("indicator(") || trimmed.starts_with("study("))
            && let Some(start) = trimmed.find('"')
            && let Some(end) = trimmed[start + 1..].find('"')
        {
            return Some(trimmed[start + 1..start + 1 + end].to_string());
        }
    }
    None
}

pub fn validate_pine(source: &str) -> Result<PineMetadata, String> {
    let analysis = pine_lang::analyze(source, None).map_err(|e| e.to_string())?;
    let errors: Vec<String> = analysis
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(ToString::to_string)
        .collect();
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }

    // Run on 2 synthetic bars to extract `indicator(...)` metadata and `input.*(...)` declarations.
    let dummy_bars = vec![
        Ohlcv {
            time: 1_700_000_000_000,
            open: 100.0,
            high: 101.0,
            low: 99.0,
            close: 100.5,
            volume: 1000.0,
        },
        Ohlcv {
            time: 1_700_000_300_000,
            open: 100.5,
            high: 102.0,
            low: 100.0,
            close: 101.5,
            volume: 1200.0,
        },
    ];
    let data = Data::from_ohlcv(dummy_bars);
    let script = ScriptBuilder::<DefaultPineOutput>::with_code(source)
        .with_data(data)
        .compile()
        .map_err(|e| e.to_string())?;
    let run = script.run().map_err(|e| e.to_string())?;
    let res = RunResult::collect(&run.outputs);

    let mut meta = PineMetadata::default();
    if let Some(ind) = res.indicator {
        meta.title = Some(ind.title);
        meta.overlay = ind.overlay;
    } else {
        meta.title = extract_title(source);
    }
    for inp in res.inputs {
        let val = match inp.default {
            InputValue::Int(v) => Some(ParamValue::Int(v)),
            InputValue::Float(v) => Some(ParamValue::Float(v)),
            InputValue::Bool(v) => Some(ParamValue::Bool(v)),
            _ => None,
        };
        if let Some(v) = val {
            meta.inputs.push((inp.title, v));
        }
    }
    Ok(meta)
}

pub fn execute_pine(source: &str, candles: &[Candle], _params: &[ParamValue]) -> IndicatorOutput {
    execute_pine_with_timeout(source, candles, HashMap::new(), DEFAULT_TIMEOUT_MS)
}

pub fn execute_pine_with_timeout(
    source: &str,
    candles: &[Candle],
    inputs: HashMap<String, InputValue>,
    timeout_ms: u64,
) -> IndicatorOutput {
    if candles.is_empty() {
        return IndicatorOutput::default();
    }
    let rows = candles.iter().map(|c| Ohlcv {
        time: c.date.timestamp_millis(),
        open: c.open,
        high: c.high,
        low: c.low,
        close: c.close,
        #[expect(clippy::cast_precision_loss)]
        volume: c.volume as f64,
    });
    let data = Data::from_ohlcv(rows);
    let bars = data.bars.clone();

    let mut script = match ScriptBuilder::<DefaultPineOutput>::with_code(source)
        .with_data(data)
        .with_inputs(inputs)
        .compile()
    {
        Ok(s) => s,
        Err(e) => {
            return IndicatorOutput {
                error: Some(e.to_string()),
                ..Default::default()
            };
        }
    };

    let started = Instant::now();
    let deadline = Duration::from_millis(timeout_ms.max(50));
    let mut outputs = Vec::with_capacity(bars.len());
    for (idx, bar) in bars.iter().enumerate() {
        if idx % 32 == 0 && started.elapsed() > deadline {
            return IndicatorOutput {
                error: Some(format!(
                    "Pine Script execution timed out after {timeout_ms}ms"
                )),
                ..Default::default()
            };
        }
        let last_bar = idx.checked_sub(1).and_then(|p| bars.get(p));
        match script.execute(bar, last_bar) {
            Ok(out) => outputs.push(out),
            Err(e) => {
                return IndicatorOutput {
                    error: Some(e.to_string()),
                    ..Default::default()
                };
            }
        }
    }

    let collected = RunResult::collect(&outputs);
    let palette = [
        ColorChoice::Cyan,
        ColorChoice::Orange,
        ColorChoice::Green,
        ColorChoice::Magenta,
        ColorChoice::Yellow,
        ColorChoice::Red,
    ];
    let lines: Vec<OutputLine> = collected
        .plots
        .into_iter()
        .enumerate()
        .map(|(idx, (name, values))| OutputLine {
            name: if name.is_empty() {
                format!("Plot {}", idx + 1)
            } else {
                name
            },
            values: values.into_iter().map(|v| v.and_then(finite)).collect(),
            style: LineStyle::Solid,
            color: Some(palette[idx % palette.len()]),
        })
        .collect();

    IndicatorOutput {
        lines,
        fixed_bounds: None,
        error: None,
    }
}

pub fn default_display_location(source: &str) -> DisplayLocation {
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("indicator(") || trimmed.starts_with("study(") {
            if trimmed.contains("overlay=true") || trimmed.contains("overlay = true") {
                return DisplayLocation::Overlay;
            }
            if trimmed.contains("overlay=false") || trimmed.contains("overlay = false") {
                return DisplayLocation::Panel;
            }
        }
    }
    DisplayLocation::Overlay
}

pub const STARTER_TEMPLATE: &str = r#"//@version=5
indicator("Custom Dual EMA", overlay=true)
fast = ta.ema(close, 9)
slow = ta.ema(close, 21)
plot(fast, title="Fast EMA", color=color.blue)
plot(slow, title="Slow EMA", color=color.orange)
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::data::test_models::candle_at;

    fn sample_bars(n: usize) -> Vec<Candle> {
        (0..n)
            .map(|i| {
                let ts = format!("2026-01-01 {:02}:{:02}:00", 9 + i / 60, i % 60);
                #[expect(clippy::cast_precision_loss)]
                let p = 100.0 + (i as f64) * 0.5;
                candle_at(&ts, p - 0.2, p + 0.6, p - 0.6, p, 1000)
            })
            .collect()
    }

    #[test]
    fn executes_valid_pine_script_over_kite_candles() {
        let src = r#"
//@version=5
indicator("SMA Test", overlay=true)
s = ta.sma(close, 5)
plot(s, title="SMA5")
"#;
        let meta = validate_pine(src).expect("valid pine");
        assert!(meta.overlay);
        assert_eq!(meta.title.as_deref(), Some("SMA Test"));

        let bars = sample_bars(20);
        let out = execute_pine(src, &bars, &[]);
        assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
        assert_eq!(out.lines.len(), 1);
        assert_eq!(out.lines[0].name, "SMA5");
        assert_eq!(out.lines[0].values.len(), 20);
        assert!(out.lines[0].values[4].is_some());
    }

    #[test]
    fn reports_compile_and_runtime_errors_cleanly() {
        let bad_syntax = r#"
//@version=5
indicator("Bad")
plot(unknown_var_xyz)
"#;
        let err = validate_pine(bad_syntax).expect_err("should fail");
        assert!(!err.is_empty());

        let bars = sample_bars(10);
        let out = execute_pine(bad_syntax, &bars, &[]);
        assert!(out.error.is_some());
    }

    #[test]
    fn supports_multiple_plot_outputs_and_subpanel_detection() {
        let src = r#"
//@version=5
indicator("RSI Subpanel", overlay=false)
r = ta.rsi(close, 14)
plot(r, title="RSI")
plot(70, title="OB")
plot(30, title="OS")
"#;
        assert_eq!(default_display_location(src), DisplayLocation::Panel);
        let bars = sample_bars(30);
        let out = execute_pine(src, &bars, &[]);
        assert!(out.error.is_none(), "err: {:?}", out.error);
        assert_eq!(out.lines.len(), 3);
    }
}
