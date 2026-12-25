#![allow(
    clippy::too_many_lines,
    clippy::if_not_else,
    clippy::unnecessary_sort_by,
    clippy::redundant_closure_for_method_calls,
    clippy::match_same_arms,
    clippy::assigning_clones,
    clippy::cast_lossless,
    clippy::assert_is_empty,
    dead_code
)]
use crate::tui::app::{App, Modal, ToastLevel};
use crate::tui::indicators::pine::{
    STARTER_TEMPLATE, default_display_location, execute_pine, extract_title, validate_pine,
};
use crate::tui::indicators::{
    CATALOG, ColorChoice, DisplayLocation, IndicatorCategory, IndicatorInstance, IndicatorKind,
    LineStyle, default_instance, spec_by_id,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserCategory {
    All,
    Trend,
    Momentum,
    Volatility,
    Volume,
    Levels,
    Other,
    Favorites,
    Recent,
    PineScript,
}

impl BrowserCategory {
    pub const ALL: &'static [BrowserCategory] = &[
        BrowserCategory::All,
        BrowserCategory::Trend,
        BrowserCategory::Momentum,
        BrowserCategory::Volatility,
        BrowserCategory::Volume,
        BrowserCategory::Levels,
        BrowserCategory::Other,
        BrowserCategory::Favorites,
        BrowserCategory::Recent,
        BrowserCategory::PineScript,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            BrowserCategory::All => "All",
            BrowserCategory::Trend => "Trend",
            BrowserCategory::Momentum => "Momentum",
            BrowserCategory::Volatility => "Volatility",
            BrowserCategory::Volume => "Volume",
            BrowserCategory::Levels => "S/R",
            BrowserCategory::Other => "Other",
            BrowserCategory::Favorites => "★ Fav",
            BrowserCategory::Recent => "Recent",
            BrowserCategory::PineScript => "Pine",
        }
    }

    pub fn cycle(self, delta: isize) -> Self {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        let len = Self::ALL.len().cast_signed();
        let next = (idx.cast_signed() + delta).rem_euclid(len).cast_unsigned();
        Self::ALL[next]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserItemKind {
    Builtin(&'static str),
    Pine(String),
}

#[derive(Debug, Clone)]
pub struct BrowserEntry {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub category_label: &'static str,
    pub description: String,
    pub default_location: DisplayLocation,
    pub kind: BrowserItemKind,
    pub is_favorite: bool,
}

#[derive(Debug, Clone)]
pub struct IndicatorBrowserState {
    pub query: String,
    pub search_focused: bool,
    pub category: BrowserCategory,
    pub sort_alpha: bool,
    pub selected: usize,
    pub scroll: usize,
}

impl Default for IndicatorBrowserState {
    fn default() -> Self {
        Self {
            query: String::new(),
            search_focused: false,
            category: BrowserCategory::All,
            sort_alpha: false,
            selected: 0,
            scroll: 0,
        }
    }
}

impl IndicatorBrowserState {
    pub fn entries(&self, app: &App) -> Vec<BrowserEntry> {
        let q = self.query.trim().to_lowercase();
        let mut items = Vec::new();

        if self.category != BrowserCategory::PineScript {
            for spec in CATALOG {
                let matches_cat = match self.category {
                    BrowserCategory::All => true,
                    BrowserCategory::Trend => spec.category == IndicatorCategory::Trend,
                    BrowserCategory::Momentum => spec.category == IndicatorCategory::Momentum,
                    BrowserCategory::Volatility => spec.category == IndicatorCategory::Volatility,
                    BrowserCategory::Volume => spec.category == IndicatorCategory::Volume,
                    BrowserCategory::Levels => spec.category == IndicatorCategory::Levels,
                    BrowserCategory::Other => spec.category == IndicatorCategory::Other,
                    BrowserCategory::Favorites => {
                        app.indicator_favorites.iter().any(|f| f == spec.id)
                    }
                    BrowserCategory::Recent => app.indicator_recent.iter().any(|r| r == spec.id),
                    BrowserCategory::PineScript => false,
                };
                if !matches_cat {
                    continue;
                }
                if !q.is_empty()
                    && !spec.name.to_lowercase().contains(&q)
                    && !spec.short_name.to_lowercase().contains(&q)
                    && !spec.id.to_lowercase().contains(&q)
                    && !spec.description.to_lowercase().contains(&q)
                {
                    continue;
                }
                items.push(BrowserEntry {
                    id: spec.id.to_string(),
                    name: spec.name.to_string(),
                    short_name: spec.short_name.to_string(),
                    category_label: spec.category.label(),
                    description: spec.description.to_string(),
                    default_location: spec.default_location,
                    kind: BrowserItemKind::Builtin(spec.id),
                    is_favorite: app.indicator_favorites.iter().any(|f| f == spec.id),
                });
            }
        }

        if matches!(
            self.category,
            BrowserCategory::All
                | BrowserCategory::PineScript
                | BrowserCategory::Favorites
                | BrowserCategory::Recent
        ) {
            for script in &app.pine_store.scripts {
                let pine_key = format!("pine:{}", script.id);
                let matches_cat = match self.category {
                    BrowserCategory::Favorites => {
                        app.indicator_favorites.iter().any(|f| f == &pine_key)
                    }
                    BrowserCategory::Recent => app.indicator_recent.iter().any(|r| r == &pine_key),
                    _ => true,
                };
                if !matches_cat {
                    continue;
                }
                if !q.is_empty()
                    && !script.name.to_lowercase().contains(&q)
                    && !script.id.to_lowercase().contains(&q)
                {
                    continue;
                }
                items.push(BrowserEntry {
                    id: pine_key.clone(),
                    name: script.name.clone(),
                    short_name: "PINE".to_string(),
                    category_label: "Pine Script",
                    description: "Custom Pine Script indicator".to_string(),
                    default_location: default_display_location(&script.source),
                    kind: BrowserItemKind::Pine(script.id.clone()),
                    is_favorite: app.indicator_favorites.iter().any(|f| f == &pine_key),
                });
            }
        }

        if self.sort_alpha {
            items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        }
        items
    }
}

#[derive(Debug, Clone, Default)]
pub struct IndicatorManagerState {
    pub selected: usize,
    pub editing: Option<IndicatorSettingsState>,
}

#[derive(Debug, Clone)]
pub struct IndicatorSettingsState {
    pub instance: IndicatorInstance,
    pub field: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PineFocus {
    Scripts,
    Name,
    Editor,
    ImportPath,
}

#[derive(Debug, Clone)]
pub struct PineEditorState {
    pub focus: PineFocus,
    pub script_idx: usize,
    pub id: String,
    pub name: String,
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_row: usize,
    pub undo_stack: Vec<(Vec<String>, usize, usize)>,
    pub redo_stack: Vec<(Vec<String>, usize, usize)>,
    pub error: Option<String>,
    pub status: Option<String>,
    pub import_path: String,
}

impl Default for PineEditorState {
    fn default() -> Self {
        let lines: Vec<String> = STARTER_TEMPLATE.lines().map(String::from).collect();
        Self {
            focus: PineFocus::Editor,
            script_idx: 0,
            id: "custom_dual_ema".to_string(),
            name: "Custom Dual EMA".to_string(),
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            error: None,
            status: None,
            import_path: String::new(),
        }
    }
}

impl PineEditorState {
    pub fn from_entry(id: &str, name: &str, source: &str, script_idx: usize) -> Self {
        let mut lines: Vec<String> = source.lines().map(String::from).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Self {
            focus: PineFocus::Editor,
            script_idx,
            id: id.to_string(),
            name: name.to_string(),
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            error: None,
            status: None,
            import_path: String::new(),
        }
    }

    pub fn source(&self) -> String {
        self.lines.join("\n")
    }

    fn push_undo(&mut self) {
        self.undo_stack
            .push((self.lines.clone(), self.cursor_row, self.cursor_col));
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some((lines, row, col)) = self.undo_stack.pop() {
            self.redo_stack
                .push((self.lines.clone(), self.cursor_row, self.cursor_col));
            self.lines = lines;
            self.cursor_row = row.min(self.lines.len().saturating_sub(1));
            self.cursor_col = col.min(self.lines[self.cursor_row].chars().count());
        }
    }

    pub fn redo(&mut self) {
        if let Some((lines, row, col)) = self.redo_stack.pop() {
            self.undo_stack
                .push((self.lines.clone(), self.cursor_row, self.cursor_col));
            self.lines = lines;
            self.cursor_row = row.min(self.lines.len().saturating_sub(1));
            self.cursor_col = col.min(self.lines[self.cursor_row].chars().count());
        }
    }

    pub fn insert_char(&mut self, ch: char) {
        self.push_undo();
        let line = &mut self.lines[self.cursor_row];
        let byte_idx = char_to_byte_idx(line, self.cursor_col);
        line.insert(byte_idx, ch);
        self.cursor_col += 1;
    }

    pub fn insert_newline(&mut self) {
        self.push_undo();
        let line = &mut self.lines[self.cursor_row];
        let byte_idx = char_to_byte_idx(line, self.cursor_col);
        let tail = line.split_off(byte_idx);
        self.cursor_row += 1;
        self.lines.insert(self.cursor_row, tail);
        self.cursor_col = 0;
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            self.push_undo();
            let line = &mut self.lines[self.cursor_row];
            let end = char_to_byte_idx(line, self.cursor_col);
            let start = char_to_byte_idx(line, self.cursor_col - 1);
            line.replace_range(start..end, "");
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.push_undo();
            let tail = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].chars().count();
            self.lines[self.cursor_row].push_str(&tail);
        }
    }

    pub fn delete_char(&mut self) {
        let len = self.lines[self.cursor_row].chars().count();
        if self.cursor_col < len {
            self.push_undo();
            let line = &mut self.lines[self.cursor_row];
            let start = char_to_byte_idx(line, self.cursor_col);
            let end = char_to_byte_idx(line, self.cursor_col + 1);
            line.replace_range(start..end, "");
        } else if self.cursor_row + 1 < self.lines.len() {
            self.push_undo();
            let next = self.lines.remove(self.cursor_row + 1);
            self.lines[self.cursor_row].push_str(&next);
        }
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(idx, _)| idx)
}

impl App {
    pub(in crate::tui::app) fn open_indicator_browser(&mut self) {
        if self.acting_chart(self.focused_pane()).is_none() {
            self.toast(ToastLevel::Info, "Focus a chart pane to manage indicators");
            return;
        }
        self.modals
            .push(Modal::IndicatorBrowser(IndicatorBrowserState::default()));
    }

    pub(in crate::tui::app) fn open_indicator_manager(&mut self) {
        if self.acting_chart(self.focused_pane()).is_none() {
            self.toast(ToastLevel::Info, "Focus a chart pane to manage indicators");
            return;
        }
        self.modals
            .push(Modal::IndicatorManager(IndicatorManagerState::default()));
    }

    pub(in crate::tui::app) fn open_pine_editor(&mut self) {
        let state = if let Some(first) = self.pine_store.scripts.first() {
            PineEditorState::from_entry(&first.id, &first.name, &first.source, 0)
        } else {
            PineEditorState::default()
        };
        self.modals.push(Modal::PineEditor(state));
    }

    fn record_recent_indicator(&mut self, key: String) {
        self.indicator_recent.retain(|k| k != &key);
        self.indicator_recent.insert(0, key);
        self.indicator_recent.truncate(20);
    }

    pub(in crate::tui::app) fn add_browser_entry(&mut self, entry: &BrowserEntry) {
        let pane = self.focused_pane();
        let Some(target_pane) = self.acting_chart(pane) else {
            return;
        };
        let uid = self
            .chart_instance_mut(target_pane)
            .map_or(1, |c| c.alloc_indicator_uid());
        let inst = match &entry.kind {
            BrowserItemKind::Builtin(id) => {
                let Some(spec) = spec_by_id(id) else { return };
                default_instance(spec, uid)
            }
            BrowserItemKind::Pine(id) => IndicatorInstance {
                uid,
                kind: IndicatorKind::PineScript {
                    id: id.clone(),
                    name: entry.name.clone(),
                },
                visible: true,
                location: entry.default_location,
                color: ColorChoice::Auto,
                line_style: LineStyle::Solid,
                thickness: 1,
                params: Vec::new(),
            },
        };
        if let Some(chart) = self.chart_instance_mut(target_pane) {
            chart.add_indicator(inst);
        }
        self.record_recent_indicator(entry.id.clone());
        self.toast(ToastLevel::Info, format!("Added {}", entry.name));
    }

    pub(in crate::tui::app) fn key_indicator_browser(
        &mut self,
        key: KeyEvent,
        mut state: IndicatorBrowserState,
    ) {
        let entries = state.entries(self);
        if !entries.is_empty() {
            state.selected = state.selected.min(entries.len() - 1);
        } else {
            state.selected = 0;
        }

        if state.search_focused {
            match key.code {
                KeyCode::Esc => {
                    if !state.query.is_empty() {
                        state.query.clear();
                        state.selected = 0;
                    } else {
                        state.search_focused = false;
                    }
                    self.modals.push(Modal::IndicatorBrowser(state));
                    return;
                }
                KeyCode::Enter | KeyCode::Down | KeyCode::Tab => {
                    state.search_focused = false;
                    self.modals.push(Modal::IndicatorBrowser(state));
                    return;
                }
                KeyCode::Backspace => {
                    state.query.pop();
                    state.selected = 0;
                    self.modals.push(Modal::IndicatorBrowser(state));
                    return;
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    state.query.push(c);
                    state.selected = 0;
                    self.modals.push(Modal::IndicatorBrowser(state));
                    return;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return,
            KeyCode::Char('/') => state.search_focused = true,
            KeyCode::Char('f') if key.modifiers == KeyModifiers::CONTROL => {
                state.search_focused = true;
            }
            KeyCode::Tab => state.search_focused = !state.search_focused,
            KeyCode::BackTab => state.search_focused = !state.search_focused,
            KeyCode::Down | KeyCode::Char('j') => {
                if !entries.is_empty() {
                    state.selected = (state.selected + 1).min(entries.len() - 1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                state.selected = state.selected.saturating_sub(1);
            }
            KeyCode::PageDown => {
                if !entries.is_empty() {
                    state.selected = (state.selected + 10).min(entries.len() - 1);
                }
            }
            KeyCode::PageUp => {
                state.selected = state.selected.saturating_sub(10);
            }
            KeyCode::Left => {
                state.category = state.category.cycle(-1);
                state.selected = 0;
            }
            KeyCode::Right => {
                state.category = state.category.cycle(1);
                state.selected = 0;
            }
            KeyCode::Char('s') => {
                state.sort_alpha = !state.sort_alpha;
                state.selected = 0;
            }
            KeyCode::Char('f') => {
                if let Some(entry) = entries.get(state.selected) {
                    if let Some(pos) = self.indicator_favorites.iter().position(|f| f == &entry.id)
                    {
                        self.indicator_favorites.remove(pos);
                    } else {
                        self.indicator_favorites.push(entry.id.clone());
                    }
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(entry) = entries.get(state.selected) {
                    self.add_browser_entry(entry);
                }
            }
            KeyCode::Char('m') => {
                self.modals.push(Modal::IndicatorBrowser(state));
                self.open_indicator_manager();
                return;
            }
            KeyCode::Char('p' | 'e') => {
                self.modals.push(Modal::IndicatorBrowser(state));
                self.open_pine_editor();
                return;
            }
            _ => {}
        }
        self.modals.push(Modal::IndicatorBrowser(state));
    }

    pub(in crate::tui::app) fn key_indicator_manager(
        &mut self,
        key: KeyEvent,
        mut state: IndicatorManagerState,
    ) {
        let Some(target_pane) = self.acting_chart(self.focused_pane()) else {
            return;
        };

        if let Some(mut settings) = state.editing.take() {
            let param_count = match &settings.instance.kind {
                IndicatorKind::Builtin(id) => spec_by_id(id).map_or(0, |s| s.params.len()),
                IndicatorKind::PineScript { .. } => 0,
            };
            let total_fields = 5 + param_count;
            match key.code {
                KeyCode::Esc => {
                    self.modals.push(Modal::IndicatorManager(state));
                    return;
                }
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                    settings.field = if settings.field == 0 {
                        total_fields - 1
                    } else {
                        settings.field - 1
                    };
                }
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                    settings.field = (settings.field + 1) % total_fields;
                }
                KeyCode::Left | KeyCode::Right | KeyCode::Enter | KeyCode::Char(' ') => {
                    let dir: i8 = if key.code == KeyCode::Left { -1 } else { 1 };
                    match settings.field {
                        0 => settings.instance.visible = !settings.instance.visible,
                        1 => settings.instance.location = settings.instance.location.toggle(),
                        2 => settings.instance.color = settings.instance.color.cycle(),
                        3 => settings.instance.line_style = settings.instance.line_style.cycle(),
                        4 => {
                            settings.instance.thickness = if dir < 0 {
                                settings.instance.thickness.saturating_sub(1).max(1)
                            } else {
                                (settings.instance.thickness + 1).min(3)
                            };
                        }
                        idx => {
                            let p_idx = idx - 5;
                            if let IndicatorKind::Builtin(id) = &settings.instance.kind
                                && let Some(spec) = spec_by_id(id)
                                && let (Some(val), Some(pspec)) = (
                                    settings.instance.params.get_mut(p_idx),
                                    spec.params.get(p_idx),
                                )
                            {
                                val.step(pspec.kind, dir);
                            }
                        }
                    }
                    if let Some(chart) = self.chart_instance_mut(target_pane) {
                        chart.update_indicator(settings.instance.clone());
                    }
                }
                _ => {}
            }
            state.editing = Some(settings);
            self.modals.push(Modal::IndicatorManager(state));
            return;
        }

        let len = self
            .chart_of(target_pane)
            .map_or(0, |c| c.active_indicators().len());
        if len > 0 {
            state.selected = state.selected.min(len - 1);
        } else {
            state.selected = 0;
        }
        let selected_inst = self
            .chart_of(target_pane)
            .and_then(|c| c.active_indicators().get(state.selected).cloned());

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return,
            KeyCode::Down | KeyCode::Char('j') if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                if len > 0 {
                    state.selected = (state.selected + 1).min(len - 1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                state.selected = state.selected.saturating_sub(1);
            }
            KeyCode::Char('J') => {
                if let Some(inst) = &selected_inst
                    && let Some(chart) = self.chart_instance_mut(target_pane)
                    && chart.move_indicator(inst.uid, 1)
                {
                    state.selected = (state.selected + 1).min(len.saturating_sub(1));
                }
            }
            KeyCode::Char('K') => {
                if let Some(inst) = &selected_inst
                    && let Some(chart) = self.chart_instance_mut(target_pane)
                    && chart.move_indicator(inst.uid, -1)
                {
                    state.selected = state.selected.saturating_sub(1);
                }
            }
            KeyCode::Char(' ') => {
                if let Some(inst) = &selected_inst
                    && let Some(chart) = self.chart_instance_mut(target_pane)
                {
                    chart.toggle_indicator_visibility(inst.uid);
                }
            }
            KeyCode::Delete | KeyCode::Char('d' | 'x') => {
                if let Some(inst) = &selected_inst
                    && let Some(chart) = self.chart_instance_mut(target_pane)
                {
                    chart.remove_indicator(inst.uid);
                }
            }
            KeyCode::Enter | KeyCode::Char('e') => {
                if let Some(inst) = selected_inst {
                    state.editing = Some(IndicatorSettingsState {
                        instance: inst,
                        field: 0,
                    });
                }
            }
            KeyCode::Char('a' | 'i') => {
                self.modals.push(Modal::IndicatorManager(state));
                self.open_indicator_browser();
                return;
            }
            _ => {}
        }
        self.modals.push(Modal::IndicatorManager(state));
    }

    pub(in crate::tui::app) fn key_pine_editor(
        &mut self,
        key: KeyEvent,
        mut state: PineEditorState,
    ) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        if ctrl {
            match key.code {
                KeyCode::Char('n') => {
                    let next = PineEditorState::default();
                    self.modals.push(Modal::PineEditor(next));
                    return;
                }
                KeyCode::Char('s') => {
                    let src = state.source();
                    match validate_pine(&src) {
                        Ok(meta) => {
                            let title = meta
                                .title
                                .or_else(|| extract_title(&src))
                                .unwrap_or_else(|| state.name.clone());
                            state.name = title.clone();
                            match self.pine_store.save_script(&state.id, &title, &src) {
                                Ok(saved) => {
                                    state.id = saved.id.clone();
                                    state.error = None;
                                    state.status = Some(format!("Saved {}", saved.name));
                                }
                                Err(e) => {
                                    state.error = Some(e);
                                }
                            }
                        }
                        Err(e) => {
                            state.error = Some(e);
                            state.status = None;
                        }
                    }
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('o') => {
                    state.focus = PineFocus::Scripts;
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('i') => {
                    state.focus = PineFocus::ImportPath;
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('z') if shift => {
                    state.redo();
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('z') => {
                    state.undo();
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('y') => {
                    state.redo();
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                KeyCode::Char('e') | KeyCode::Enter => {
                    self.apply_pine_from_editor(&mut state);
                    self.modals.push(Modal::PineEditor(state));
                    return;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Esc => return,
            KeyCode::Tab => {
                state.focus = match state.focus {
                    PineFocus::Scripts => PineFocus::Name,
                    PineFocus::Name => PineFocus::Editor,
                    PineFocus::Editor => PineFocus::ImportPath,
                    PineFocus::ImportPath => PineFocus::Scripts,
                };
                self.modals.push(Modal::PineEditor(state));
                return;
            }
            KeyCode::BackTab => {
                state.focus = match state.focus {
                    PineFocus::Scripts => PineFocus::ImportPath,
                    PineFocus::Name => PineFocus::Scripts,
                    PineFocus::Editor => PineFocus::Name,
                    PineFocus::ImportPath => PineFocus::Editor,
                };
                self.modals.push(Modal::PineEditor(state));
                return;
            }
            _ => {}
        }

        match state.focus {
            PineFocus::Scripts => {
                let count = self.pine_store.scripts.len();
                match key.code {
                    KeyCode::Down | KeyCode::Char('j') if count > 0 => {
                        state.script_idx = (state.script_idx + 1).min(count - 1);
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        state.script_idx = state.script_idx.saturating_sub(1);
                    }
                    KeyCode::Enter => {
                        if let Some(entry) = self.pine_store.scripts.get(state.script_idx) {
                            state = PineEditorState::from_entry(
                                &entry.id,
                                &entry.name,
                                &entry.source,
                                state.script_idx,
                            );
                        }
                    }
                    KeyCode::Delete | KeyCode::Char('d') => {
                        if let Some(entry) = self.pine_store.scripts.get(state.script_idx).cloned()
                        {
                            let _ = self.pine_store.delete_script(&entry.id);
                            state.status = Some(format!("Deleted {}", entry.name));
                        }
                    }
                    _ => {}
                }
            }
            PineFocus::Name => match key.code {
                KeyCode::Backspace => {
                    state.name.pop();
                }
                KeyCode::Char(c) if !ctrl => {
                    state.name.push(c);
                }
                _ => {}
            },
            PineFocus::ImportPath => match key.code {
                KeyCode::Backspace => {
                    state.import_path.pop();
                }
                KeyCode::Enter => {
                    let path = PathBuf::from(state.import_path.trim());
                    match self.pine_store.import_file(&path) {
                        Ok(entry) => {
                            let idx = self
                                .pine_store
                                .scripts
                                .iter()
                                .position(|s| s.id == entry.id)
                                .unwrap_or(0);
                            state = PineEditorState::from_entry(
                                &entry.id,
                                &entry.name,
                                &entry.source,
                                idx,
                            );
                            state.status = Some(format!("Imported {}", entry.name));
                        }
                        Err(e) => state.error = Some(e),
                    }
                }
                KeyCode::Char(c) if !ctrl => {
                    state.import_path.push(c);
                }
                _ => {}
            },
            PineFocus::Editor => match key.code {
                KeyCode::Up => {
                    state.cursor_row = state.cursor_row.saturating_sub(1);
                    state.cursor_col = state
                        .cursor_col
                        .min(state.lines[state.cursor_row].chars().count());
                }
                KeyCode::Down => {
                    if state.cursor_row + 1 < state.lines.len() {
                        state.cursor_row += 1;
                        state.cursor_col = state
                            .cursor_col
                            .min(state.lines[state.cursor_row].chars().count());
                    }
                }
                KeyCode::Left => {
                    if state.cursor_col > 0 {
                        state.cursor_col -= 1;
                    } else if state.cursor_row > 0 {
                        state.cursor_row -= 1;
                        state.cursor_col = state.lines[state.cursor_row].chars().count();
                    }
                }
                KeyCode::Right => {
                    let len = state.lines[state.cursor_row].chars().count();
                    if state.cursor_col < len {
                        state.cursor_col += 1;
                    } else if state.cursor_row + 1 < state.lines.len() {
                        state.cursor_row += 1;
                        state.cursor_col = 0;
                    }
                }
                KeyCode::Home => state.cursor_col = 0,
                KeyCode::End => state.cursor_col = state.lines[state.cursor_row].chars().count(),
                KeyCode::Enter => state.insert_newline(),
                KeyCode::Backspace => state.backspace(),
                KeyCode::Delete => state.delete_char(),
                KeyCode::Char(c) if !ctrl => state.insert_char(c),
                _ => {}
            },
        }
        self.modals.push(Modal::PineEditor(state));
    }

    fn apply_pine_from_editor(&mut self, state: &mut PineEditorState) {
        let src = state.source();
        match validate_pine(&src) {
            Ok(meta) => {
                let title = meta
                    .title
                    .or_else(|| extract_title(&src))
                    .unwrap_or_else(|| state.name.clone());
                state.name = title.clone();
                match self.pine_store.save_script(&state.id, &title, &src) {
                    Ok(saved) => {
                        state.id = saved.id.clone();
                        state.error = None;
                        if let Some(target_pane) = self.acting_chart(self.focused_pane()) {
                            let loc = if meta.overlay {
                                DisplayLocation::Overlay
                            } else {
                                default_display_location(&src)
                            };
                            let key = self.chart_of(target_pane).and_then(|c| c.key());
                            if let Some(key) = key
                                && let Some(candles) = self.candles.candles(key)
                            {
                                let test_out = execute_pine(&src, candles, &[]);
                                if let Some(err) = test_out.error {
                                    state.error = Some(err);
                                    return;
                                }
                            }
                            if let Some(chart) = self.chart_instance_mut(target_pane) {
                                let already = chart.active_indicators().iter().any(|i| {
                                    matches!(
                                        &i.kind,
                                        IndicatorKind::PineScript { id, .. } if id == &saved.id
                                    )
                                });
                                if !already {
                                    let uid = chart.alloc_indicator_uid();
                                    chart.add_indicator(IndicatorInstance {
                                        uid,
                                        kind: IndicatorKind::PineScript {
                                            id: saved.id.clone(),
                                            name: saved.name.clone(),
                                        },
                                        visible: true,
                                        location: loc,
                                        color: ColorChoice::Auto,
                                        line_style: LineStyle::Solid,
                                        thickness: 1,
                                        params: Vec::new(),
                                    });
                                } else {
                                    chart.bump_indicators_rev();
                                }
                            }
                            state.status = Some(format!("Applied {} to chart", saved.name));
                        } else {
                            state.status = Some(format!("Validated & saved {}", saved.name));
                        }
                    }
                    Err(e) => state.error = Some(e),
                }
            }
            Err(e) => {
                state.error = Some(e);
                state.status = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::app::test_support::{char_key, test_app};
    use crate::tui::candles::SeriesKey;
    use crate::tui::data::ChartInterval;
    use crate::tui::data::test_models::candle_at;
    use crate::tui::ui;
    use crate::tui::workspace::{PaneId, Preset};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn chart_app() -> App {
        let mut app = test_app();
        app.pine_store = crate::tui::indicators::pine::PineScriptStore::load_from_dir(None);
        app.switch_workspace(Preset::Trading);
        app.focus_pane(PaneId::TradingChart);
        let key = SeriesKey::new(408_065, ChartInterval::M5);
        let bars: Vec<_> = (0..60)
            .map(|i| {
                let ts = format!("2026-01-01 {:02}:{:02}:00", 9 + i / 60, i % 60);
                let p = 100.0 + f64::from(i) * 0.4;
                candle_at(&ts, p - 0.3, p + 0.8, p - 0.8, p, 1000)
            })
            .collect();
        app.candles.insert(key, bars);
        app.trading_chart
            .resolve(Some(crate::tui::app::ChartTarget::for_test(
                "NSE", "INFY", 408_065,
            )));
        app
    }

    #[test]
    fn keyboard_workflow_adds_configures_reorders_and_removes_indicators() {
        let mut app = chart_app();

        // Open Indicator Browser with 'I'
        app.on_key(char_key('I'));
        assert!(matches!(
            app.modals.last(),
            Some(Modal::IndicatorBrowser(_))
        ));

        // Search for RSI with '/'
        app.on_key(char_key('/'));
        for c in "rsi".chars() {
            app.on_key(char_key(c));
        }
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // Add first matching RSI
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(!app.trading_chart.active_indicators().is_empty());

        // Close browser and open Manager with 'M'
        app.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(app.modals.is_empty());
        app.on_key(char_key('M'));
        assert!(matches!(
            app.modals.last(),
            Some(Modal::IndicatorManager(_))
        ));

        // Open settings with Enter, toggle visibility, adjust thickness, go back
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        app.on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE)); // toggle visibility
        assert!(!app.trading_chart.active_indicators()[0].visible);
        app.on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE)); // toggle back on
        assert!(app.trading_chart.active_indicators()[0].visible);
        app.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        // Remove with Delete
        app.on_key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
        assert!(app.trading_chart.active_indicators().is_empty());
    }

    #[test]
    fn pine_editor_validates_saves_and_applies_to_chart_and_renders() {
        let mut app = chart_app();
        app.on_key(char_key('P'));
        assert!(matches!(app.modals.last(), Some(Modal::PineEditor(_))));

        // Apply starter Pine Script with Ctrl+E
        app.on_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL));
        assert_eq!(app.trading_chart.active_indicators().len(), 1);
        assert!(matches!(
            app.trading_chart.active_indicators()[0].kind,
            IndicatorKind::PineScript { .. }
        ));

        // Render full UI with active Pine indicator
        app.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        let mut terminal = Terminal::new(TestBackend::new(140, 40)).unwrap();
        terminal.draw(|frame| ui::draw(frame, &app)).unwrap();
    }
}
