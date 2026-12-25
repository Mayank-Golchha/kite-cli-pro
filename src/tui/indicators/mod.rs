#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    clippy::manual_midpoint,
    clippy::needless_range_loop,
    clippy::if_not_else,
    clippy::used_underscore_binding,
    clippy::type_complexity,
    clippy::manual_memcpy,
    clippy::manual_clamp,
    dead_code
)]
pub mod catalog;
pub mod legacy;
pub mod levels;
pub mod math;
pub mod momentum;
pub mod other;
pub mod pine;
pub mod trend;
pub mod types;
pub mod volatility;
pub mod volume;

pub use catalog::{CATALOG, spec_by_id};
pub use legacy::*;
pub use types::{
    ColorChoice, ComputedIndicator, DisplayLocation, IndicatorCategory, IndicatorInstance,
    IndicatorKind, IndicatorOutput, IndicatorSpec, LineStyle, ParamValue,
};

use crate::tui::data::Candle;

pub fn compute_builtin(id: &str, params: &[ParamValue], candles: &[Candle]) -> IndicatorOutput {
    trend::compute(id, params, candles)
        .or_else(|| momentum::compute(id, params, candles))
        .or_else(|| volatility::compute(id, params, candles))
        .or_else(|| volume::compute(id, params, candles))
        .or_else(|| levels::compute(id, params, candles))
        .or_else(|| other::compute(id, params, candles))
        .unwrap_or_else(|| IndicatorOutput {
            error: Some(format!("Unknown built-in indicator: {id}")),
            ..Default::default()
        })
}

pub fn default_instance(spec: &IndicatorSpec, uid: u64) -> IndicatorInstance {
    IndicatorInstance {
        uid,
        kind: IndicatorKind::Builtin(spec.id.to_string()),
        visible: true,
        location: spec.default_location,
        color: ColorChoice::Auto,
        line_style: LineStyle::Solid,
        thickness: 1,
        params: spec
            .params
            .iter()
            .map(|p| ParamValue::default_for(p.kind))
            .collect(),
    }
}

#[cfg(test)]
mod engine_tests {
    use super::*;
    use crate::tui::data::test_models::candle_at;
    use std::collections::HashSet;

    fn sample_candles(n: usize) -> Vec<Candle> {
        (0..n)
            .map(|i| {
                let day = 1 + (i / 10);
                let min = (i % 10) * 5;
                let ts = format!("2026-01-{day:02} 09:{min:02}:00");
                #[expect(clippy::cast_precision_loss)]
                let x = i as f64;
                let base = 100.0 + (x * 0.25).sin() * 5.0 + x * 0.15;
                candle_at(
                    &ts,
                    base - 0.5,
                    base + 1.5,
                    base - 1.5,
                    base + 0.4,
                    1000 + (i as u64) * 50,
                )
            })
            .collect()
    }

    #[test]
    fn catalog_has_at_least_100_unique_indicators() {
        assert!(
            CATALOG.len() >= 100,
            "expected >= 100 indicators, found {}",
            CATALOG.len()
        );
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for spec in CATALOG {
            assert!(ids.insert(spec.id), "duplicate id: {}", spec.id);
            assert!(names.insert(spec.name), "duplicate name: {}", spec.name);
        }
    }

    #[test]
    fn all_catalog_indicators_compute_cleanly_on_sample_and_empty_data() {
        let candles = sample_candles(120);
        for spec in CATALOG {
            let inst = default_instance(spec, 1);
            let out = compute_builtin(spec.id, &inst.params, &candles);
            assert!(
                out.error.is_none(),
                "indicator {} errored: {:?}",
                spec.id,
                out.error
            );
            assert!(
                !out.lines.is_empty(),
                "indicator {} returned no output lines",
                spec.id
            );
            for line in &out.lines {
                assert_eq!(
                    line.values.len(),
                    candles.len(),
                    "indicator {} line {} length mismatch",
                    spec.id,
                    line.name
                );
                for v in line.values.iter().flatten() {
                    assert!(
                        v.is_finite(),
                        "indicator {} line {} produced non-finite value {v}",
                        spec.id,
                        line.name
                    );
                }
            }

            // Degenerate empty input should never panic
            let empty = compute_builtin(spec.id, &inst.params, &[]);
            assert!(empty.error.is_none(), "empty input errored on {}", spec.id);
            for line in &empty.lines {
                assert_eq!(line.values, []);
            }
        }
    }

    #[test]
    fn legacy_and_new_engine_agree_on_core_indicators() {
        let candles = sample_candles(60);
        let sma_new = compute_builtin("sma", &[ParamValue::Int(20)], &candles);
        assert_eq!(sma_new.lines[0].values, sma(&candles, 20));

        let ema_new = compute_builtin("ema", &[ParamValue::Int(20)], &candles);
        assert_eq!(ema_new.lines[0].values, ema(&candles, 20));

        let rsi_new = compute_builtin("rsi", &[ParamValue::Int(14)], &candles);
        assert_eq!(rsi_new.lines[0].values, rsi(&candles, 14));

        let bb_new = compute_builtin(
            "bollinger",
            &[ParamValue::Int(20), ParamValue::Float(2.0)],
            &candles,
        );
        let bb_old = bollinger(&candles, 20, 2.0);
        assert_eq!(bb_new.lines[0].values, bb_old.middle);
        assert_eq!(bb_new.lines[1].values, bb_old.upper);
        assert_eq!(bb_new.lines[2].values, bb_old.lower);
    }
}
