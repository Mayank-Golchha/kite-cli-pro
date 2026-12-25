#![allow(
    clippy::too_many_lines,
    clippy::redundant_closure_for_method_calls,
    dead_code
)]
use super::modal_block;
use crate::tui::app::{
    App, BrowserCategory, BrowserItemKind, IndicatorBrowserState, IndicatorManagerState, Modal,
    PineEditorState, PineFocus,
};
use crate::tui::format;
use crate::tui::indicators::{IndicatorKind, spec_by_id};
use crate::tui::ui::{HitAction, HitList};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, ListState, Paragraph, Wrap};

fn centered_rect(pct_x: u16, pct_y: u16, area: Rect) -> Rect {
    let w = (u32::from(area.width) * u32::from(pct_x) / 100)
        .max(40)
        .min(u32::from(area.width));
    let h = (u32::from(area.height) * u32::from(pct_y) / 100)
        .max(12)
        .min(u32::from(area.height));
    let w = u16::try_from(w).unwrap_or(area.width);
    let h = u16::try_from(h).unwrap_or(area.height);
    Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    }
}

fn key_ev(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl_ev(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

pub(super) fn draw_indicator_browser(frame: &mut Frame, state: &IndicatorBrowserState, app: &App) {
    let area = centered_rect(86, 84, frame.area());
    let entries = state.entries(app);
    let active_count = app
        .acting_chart(app.focused_pane())
        .and_then(|p| app.chart_of(p))
        .map_or(0, |c| c.active_indicators().len());

    let inner = modal_block(
        frame,
        app,
        area,
        format!(
            "Indicators ({} shown · {} active)",
            entries.len(),
            active_count
        ),
        format::border_style(),
    );
    if inner.height < 8 || inner.width < 30 {
        return;
    }

    let [search_area, cat_area, list_area, desc_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    // Search + Sort row
    let search_style = if state.search_focused {
        Style::default()
            .fg(format::accent())
            .add_modifier(Modifier::BOLD)
    } else {
        format::dim()
    };
    let sort_label = if state.sort_alpha { "A-Z" } else { "Default" };
    let search_line = Line::from(vec![
        Span::styled(" Search [/]: ", search_style),
        Span::styled(
            if state.query.is_empty() {
                if state.search_focused {
                    "type to filter…"
                } else {
                    "(press / to search)"
                }
            } else {
                state.query.as_str()
            },
            if state.query.is_empty() {
                format::dim()
            } else {
                Style::default().fg(Color::White)
            },
        ),
        Span::styled(format!("   [s] Sort: {sort_label}"), format::dim()),
    ]);
    frame.render_widget(Paragraph::new(search_line), search_area);
    app.hit
        .borrow_mut()
        .push(search_area, HitAction::Key(key_ev(KeyCode::Char('/'))));

    // Category tabs
    let mut cat_spans = Vec::new();
    let mut cx = cat_area.x;
    for &cat in BrowserCategory::ALL {
        let label = format!(" {} ", cat.label());
        let w = u16::try_from(label.chars().count()).unwrap_or(8);
        let selected = cat == state.category;
        let style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(format::accent())
                .add_modifier(Modifier::BOLD)
        } else {
            format::dim()
        };
        cat_spans.push(Span::styled(label, style));
        cat_spans.push(Span::raw(" "));
        if cx + w <= cat_area.right() {
            let rect = Rect::new(cx, cat_area.y, w, 1);
            let target_idx = BrowserCategory::ALL
                .iter()
                .position(|&c| c == cat)
                .unwrap_or(0);
            let cur_idx = BrowserCategory::ALL
                .iter()
                .position(|&c| c == state.category)
                .unwrap_or(0);
            let step_key = if target_idx > cur_idx {
                KeyCode::Right
            } else {
                KeyCode::Left
            };
            if target_idx != cur_idx {
                app.hit
                    .borrow_mut()
                    .push(rect, HitAction::Key(key_ev(step_key)));
            }
        }
        cx = cx.saturating_add(w + 1);
    }
    frame.render_widget(Paragraph::new(Line::from(cat_spans)), cat_area);

    // List
    let visible_rows = usize::from(list_area.height);
    let sel = state.selected.min(entries.len().saturating_sub(1));
    let offset = sel.saturating_sub(visible_rows.saturating_sub(1));
    let items: Vec<ListItem> = entries
        .iter()
        .skip(offset)
        .take(visible_rows)
        .map(|entry| {
            let star = if entry.is_favorite { "★ " } else { "  " };
            let loc = entry.default_location.label();
            ListItem::new(Line::from(vec![
                Span::styled(star, Style::default().fg(format::warning())),
                Span::styled(
                    format!("{:<8}", entry.short_name),
                    Style::default()
                        .fg(format::info())
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::raw(format!("{:<32}", entry.name)),
                Span::styled(format!(" {:<13}", entry.category_label), format::dim()),
                Span::styled(format!(" [{loc}]"), format::dim()),
            ]))
        })
        .collect();
    let mut list_state = ListState::default();
    if !entries.is_empty() {
        list_state.select(Some(sel - offset));
    }
    frame.render_stateful_widget(
        List::new(items).highlight_style(format::selection_style()),
        list_area,
        &mut list_state,
    );
    app.hit.borrow_mut().push(
        list_area,
        HitAction::Rows {
            list: HitList::IndicatorBrowser,
            offset,
        },
    );

    // Description & params preview
    if let Some(entry) = entries.get(sel) {
        let mut lines = vec![Line::from(Span::styled(
            entry.description.as_str(),
            Style::default().fg(Color::White),
        ))];
        if let BrowserItemKind::Builtin(id) = entry.kind
            && let Some(spec) = spec_by_id(id)
        {
            let p_str: Vec<String> = spec
                .params
                .iter()
                .map(|p| {
                    let def = crate::tui::indicators::ParamValue::default_for(p.kind);
                    format!("{}={}", p.name, def.format_short())
                })
                .collect();
            let summary = if p_str.is_empty() {
                "Defaults: none".to_string()
            } else {
                format!("Defaults: {}", p_str.join(", "))
            };
            lines.push(Line::from(Span::styled(summary, format::dim())));
        }
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), desc_area);
    }

    // Footer
    draw_clickable_footer(
        frame,
        footer_area,
        app,
        &[
            ("Enter", "Add", key_ev(KeyCode::Enter)),
            ("f", "Fav", key_ev(KeyCode::Char('f'))),
            ("s", "Sort", key_ev(KeyCode::Char('s'))),
            ("m", "Manage Active", key_ev(KeyCode::Char('m'))),
            ("p", "Pine Editor", key_ev(KeyCode::Char('p'))),
            ("Esc", "Close", key_ev(KeyCode::Esc)),
        ],
    );
}

pub(super) fn draw_indicator_manager(frame: &mut Frame, state: &IndicatorManagerState, app: &App) {
    let area = centered_rect(76, 72, frame.area());
    let active = app
        .acting_chart(app.focused_pane())
        .and_then(|p| app.chart_of(p))
        .map(|c| c.active_indicators().to_vec())
        .unwrap_or_default();

    let title = if state.editing.is_some() {
        "Indicator Settings".to_string()
    } else {
        format!("Active Indicators ({})", active.len())
    };
    let inner = modal_block(frame, app, area, title, format::border_style());
    if inner.height < 6 || inner.width < 30 {
        return;
    }

    let [body_area, footer_area] =
        Layout::vertical([Constraint::Min(4), Constraint::Length(1)]).areas(inner);

    if let Some(ref settings) = state.editing {
        let inst = &settings.instance;
        let mut rows: Vec<(String, String)> = vec![
            (
                "Visible".to_string(),
                if inst.visible { "Yes ●" } else { "No ○" }.to_string(),
            ),
            ("Location".to_string(), inst.location.label().to_string()),
            ("Color".to_string(), inst.color.label().to_string()),
            (
                "Line Style".to_string(),
                inst.line_style.label().to_string(),
            ),
            ("Thickness".to_string(), format!("{} px", inst.thickness)),
        ];
        if let IndicatorKind::Builtin(id) = &inst.kind
            && let Some(spec) = spec_by_id(id)
        {
            for (idx, pspec) in spec.params.iter().enumerate() {
                let val = inst
                    .params
                    .get(idx)
                    .map_or_else(|| "-".to_string(), |v| v.format_short());
                rows.push((pspec.name.to_string(), val));
            }
        }
        let items: Vec<ListItem> = rows
            .iter()
            .enumerate()
            .map(|(idx, (k, v))| {
                let prefix = if idx == settings.field { "▸ " } else { "  " };
                ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(format::accent())),
                    Span::styled(format!("{k:<18}"), format::dim()),
                    Span::styled(
                        format!("< {v} >"),
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]))
            })
            .collect();
        let mut ls = ListState::default();
        ls.select(Some(settings.field.min(rows.len().saturating_sub(1))));
        frame.render_stateful_widget(
            List::new(items).highlight_style(format::selection_style()),
            body_area,
            &mut ls,
        );
        draw_clickable_footer(
            frame,
            footer_area,
            app,
            &[
                ("←/→", "Adjust", key_ev(KeyCode::Right)),
                ("↑/↓", "Field", key_ev(KeyCode::Down)),
                ("Esc", "Back", key_ev(KeyCode::Esc)),
            ],
        );
        return;
    }

    if active.is_empty() {
        frame.render_widget(
            Paragraph::new("No active indicators on this chart. Press [a] to add one.")
                .style(format::dim()),
            body_area,
        );
    } else {
        let sel = state.selected.min(active.len() - 1);
        let items: Vec<ListItem> = active
            .iter()
            .map(|inst| {
                let vis = if inst.visible { "● " } else { "○ " };
                let vis_style = if inst.visible {
                    Style::default().fg(format::up())
                } else {
                    format::dim()
                };
                ListItem::new(Line::from(vec![
                    Span::styled(vis, vis_style),
                    Span::styled(
                        format!("{:<24}", inst.short_label()),
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(" {:<11}", inst.location.label()),
                        Style::default().fg(format::info()),
                    ),
                    Span::styled(
                        format!(" {:<8}", inst.color.label()),
                        Style::default().fg(inst.color.to_color()),
                    ),
                    Span::styled(format!(" {}", inst.line_style.label()), format::dim()),
                ]))
            })
            .collect();
        let mut ls = ListState::default();
        ls.select(Some(sel));
        frame.render_stateful_widget(
            List::new(items).highlight_style(format::selection_style()),
            body_area,
            &mut ls,
        );
        app.hit.borrow_mut().push(
            body_area,
            HitAction::Rows {
                list: HitList::IndicatorManager,
                offset: 0,
            },
        );
    }

    draw_clickable_footer(
        frame,
        footer_area,
        app,
        &[
            ("Space", "Toggle", key_ev(KeyCode::Char(' '))),
            ("Enter", "Settings", key_ev(KeyCode::Enter)),
            ("K/J", "Reorder", key_ev(KeyCode::Char('K'))),
            ("Del", "Remove", key_ev(KeyCode::Delete)),
            ("a", "Add", key_ev(KeyCode::Char('a'))),
            ("Esc", "Close", key_ev(KeyCode::Esc)),
        ],
    );
}

pub(super) fn draw_pine_editor(frame: &mut Frame, state: &PineEditorState, app: &App) {
    let area = centered_rect(90, 88, frame.area());
    let inner = modal_block(
        frame,
        app,
        area,
        format!("Pine Script Editor — {}", state.name),
        format::border_style(),
    );
    if inner.height < 10 || inner.width < 40 {
        return;
    }

    let [top_area, mid_area, status_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(inner);

    // Top bar: Name + Import path
    let name_style = if state.focus == PineFocus::Name {
        Style::default()
            .fg(format::accent())
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let import_style = if state.focus == PineFocus::ImportPath {
        Style::default()
            .fg(format::accent())
            .add_modifier(Modifier::BOLD)
    } else {
        format::dim()
    };
    let top_line = Line::from(vec![
        Span::styled(" Name: ", format::dim()),
        Span::styled(format!("{:<22}", state.name), name_style),
        Span::styled("  Import .pine [Ctrl+I]: ", format::dim()),
        Span::styled(
            if state.import_path.is_empty() {
                "<path>"
            } else {
                state.import_path.as_str()
            },
            import_style,
        ),
    ]);
    frame.render_widget(Paragraph::new(top_line), top_area);

    // Mid area: Sidebar (saved scripts) + Source editor
    let [side_area, editor_area] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(20)]).areas(mid_area);

    let side_items: Vec<ListItem> = app
        .pine_store
        .scripts
        .iter()
        .map(|s| ListItem::new(Line::from(Span::raw(s.name.as_str()))))
        .collect();
    let mut side_ls = ListState::default();
    if !side_items.is_empty() {
        side_ls.select(Some(state.script_idx.min(side_items.len() - 1)));
    }
    let side_block =
        crate::tui::ui::focus_panel("Saved [Ctrl+O]", state.focus == PineFocus::Scripts);
    let side_inner = side_block.inner(side_area);
    frame.render_widget(side_block, side_area);
    frame.render_stateful_widget(
        List::new(side_items).highlight_style(format::selection_style()),
        side_inner,
        &mut side_ls,
    );
    app.hit.borrow_mut().push(
        side_inner,
        HitAction::Rows {
            list: HitList::PineScripts,
            offset: 0,
        },
    );

    let ed_block = crate::tui::ui::focus_panel("Source [Tab]", state.focus == PineFocus::Editor);
    let ed_inner = ed_block.inner(editor_area);
    frame.render_widget(ed_block, editor_area);
    let visible_h = usize::from(ed_inner.height);
    let scroll = state.cursor_row.saturating_sub(visible_h.saturating_sub(1));
    let ed_lines: Vec<Line> = state
        .lines
        .iter()
        .enumerate()
        .skip(scroll)
        .take(visible_h)
        .map(|(r, text)| {
            let num = Span::styled(format!("{:>3} │ ", r + 1), format::dim());
            if r == state.cursor_row && state.focus == PineFocus::Editor {
                let chars: Vec<char> = text.chars().collect();
                let c = state.cursor_col.min(chars.len());
                let before: String = chars[..c].iter().collect();
                let cursor_ch = chars.get(c).copied().unwrap_or(' ').to_string();
                let after: String = if c < chars.len() {
                    chars[c + 1..].iter().collect()
                } else {
                    String::new()
                };
                Line::from(vec![
                    num,
                    Span::raw(before),
                    Span::styled(
                        cursor_ch,
                        Style::default().bg(format::accent()).fg(Color::Black),
                    ),
                    Span::raw(after),
                ])
            } else {
                Line::from(vec![num, Span::raw(text.as_str())])
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(ed_lines), ed_inner);

    // Status / Error bar
    let status_line = if let Some(ref err) = state.error {
        Line::from(Span::styled(
            format!(" Error: {err}"),
            Style::default().fg(format::error()),
        ))
    } else if let Some(ref ok) = state.status {
        Line::from(Span::styled(
            format!(" {ok}"),
            Style::default().fg(format::up()),
        ))
    } else {
        Line::from(Span::styled(
            " Pine Script v4/v5 · Sandboxed local execution",
            format::dim(),
        ))
    };
    frame.render_widget(
        Paragraph::new(status_line).wrap(Wrap { trim: true }),
        status_area,
    );

    draw_clickable_footer(
        frame,
        footer_area,
        app,
        &[
            ("Ctrl+S", "Save", ctrl_ev('s')),
            ("Ctrl+E", "Apply", ctrl_ev('e')),
            ("Ctrl+Z", "Undo", ctrl_ev('z')),
            ("Ctrl+N", "New", ctrl_ev('n')),
            ("Esc", "Close", key_ev(KeyCode::Esc)),
        ],
    );
}

fn draw_clickable_footer(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    items: &[(&str, &str, KeyEvent)],
) {
    let mut spans = Vec::new();
    let mut x = area.x;
    for (k, label, ev) in items {
        let key_span = Span::styled(
            format!(" {k} "),
            Style::default()
                .fg(Color::Black)
                .bg(format::accent())
                .add_modifier(Modifier::BOLD),
        );
        let lbl_span = Span::styled(format!(" {label}  "), format::dim());
        let w = u16::try_from(k.chars().count() + label.chars().count() + 5).unwrap_or(10);
        if x + w <= area.right() {
            app.hit
                .borrow_mut()
                .push(Rect::new(x, area.y, w, 1), HitAction::Key(*ev));
        }
        x = x.saturating_add(w);
        spans.push(key_span);
        spans.push(lbl_span);
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

pub(super) fn has_indicator_modal(modal: &Modal) -> bool {
    matches!(
        modal,
        Modal::IndicatorBrowser(_) | Modal::IndicatorManager(_) | Modal::PineEditor(_)
    )
}
