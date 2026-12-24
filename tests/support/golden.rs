// SPDX-License-Identifier: GPL-3.0-or-later

//! Golden snapshot and whole-vs-chunked equivalence helpers.

use corvnox_kernel::{
    Cell, CellWidth, CoreEvent, Modes, MouseMode, Terminal, TerminalConfig,
};
use corvnox_types::CellPos;

/// Public mode getters captured as a comparable plain data snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeSnapshot {
    pub application_cursor_keys: bool,
    pub application_keypad: bool,
    pub origin_mode: bool,
    pub auto_wrap: bool,
    pub insert_mode: bool,
    pub newline_mode: bool,
    pub cursor_visible: bool,
    pub cursor_blink: bool,
    pub cursor_style: u8,
    pub focus_events: bool,
    pub bracketed_paste: bool,
    pub sync_output: bool,
    pub grapheme_clustering: bool,
    pub mouse_mode: MouseMode,
    pub mouse_utf8: bool,
    pub mouse_sgr: bool,
    pub mouse_urxvt: bool,
    pub mouse_pixel: bool,
    pub left_right_margin: bool,
}

impl Default for ModeSnapshot {
    fn default() -> Self {
        Self {
            application_cursor_keys: false,
            application_keypad: false,
            origin_mode: false,
            auto_wrap: true,
            insert_mode: false,
            newline_mode: false,
            cursor_visible: true,
            cursor_blink: false,
            cursor_style: 0,
            focus_events: false,
            bracketed_paste: false,
            sync_output: false,
            grapheme_clustering: false,
            mouse_mode: MouseMode::Off,
            mouse_utf8: false,
            mouse_sgr: false,
            mouse_urxvt: false,
            mouse_pixel: false,
            left_right_margin: false,
        }
    }
}

impl From<&Modes> for ModeSnapshot {
    fn from(modes: &Modes) -> Self {
        Self {
            application_cursor_keys: modes.application_cursor_keys(),
            application_keypad: modes.application_keypad(),
            origin_mode: modes.origin_mode(),
            auto_wrap: modes.auto_wrap(),
            insert_mode: modes.insert_mode(),
            newline_mode: modes.newline_mode(),
            cursor_visible: modes.cursor_visible(),
            cursor_blink: modes.cursor_blink(),
            cursor_style: modes.cursor_style(),
            focus_events: modes.focus_events(),
            bracketed_paste: modes.bracketed_paste(),
            sync_output: modes.sync_output(),
            grapheme_clustering: modes.grapheme_clustering(),
            mouse_mode: modes.mouse_mode(),
            mouse_utf8: modes.mouse_utf8(),
            mouse_sgr: modes.mouse_sgr(),
            mouse_urxvt: modes.mouse_urxvt(),
            mouse_pixel: modes.mouse_pixel(),
            left_right_margin: modes.left_right_margin(),
        }
    }
}

/// Complete comparable terminal state; queues are drained into the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub cols: usize,
    pub rows: usize,
    pub lines: Vec<String>,
    pub cursor: CellPos,
    pub modes: ModeSnapshot,
    pub wrapped: Vec<bool>,
    pub scrollback_len: usize,
    pub events: Vec<CoreEvent>,
    pub replies: Vec<Vec<u8>>,
}

/// Captures screen/modes/scrollback plus and drains events and replies.
pub fn snapshot(terminal: &mut Terminal) -> Snapshot {
    let (cols, rows, lines, cursor, modes, wrapped, scrollback_len) = {
        let screen = terminal.screen();
        let size = screen.size();
        let lines = (0..size.rows)
            .map(|row| screen.row_text(row).trim_end().to_string())
            .collect();
        let wrapped = (0..size.rows)
            .map(|row| screen.row_wrapped(row))
            .collect();
        (
            size.cols,
            size.rows,
            lines,
            screen.cursor(),
            ModeSnapshot::from(terminal.modes()),
            wrapped,
            screen.scrollback_len(),
        )
    };
    Snapshot {
        cols,
        rows,
        lines,
        cursor,
        modes,
        wrapped,
        scrollback_len,
        events: terminal.take_events(),
        replies: terminal.take_replies(),
    }
}

/// Feeds `stream` whole and at every chunk size `1..=len`, comparing snapshots.
pub fn assert_chunk_invariant(config: &TerminalConfig, stream: &[u8]) {
    assert_chunk_invariant_with(config, stream, &|_| {});
}

/// Like [`assert_chunk_invariant`] with a post-feed action (e.g. resize).
pub fn assert_chunk_invariant_with<F: Fn(&mut Terminal)>(
    config: &TerminalConfig,
    stream: &[u8],
    after: &F,
) {
    let mut whole = Terminal::new(config.clone());
    whole.feed(stream);
    after(&mut whole);
    let expected = snapshot(&mut whole);
    for chunk in 1..=stream.len() {
        let mut split = Terminal::new(config.clone());
        for part in stream.chunks(chunk) {
            split.feed(part);
        }
        after(&mut split);
        assert_eq!(snapshot(&mut split), expected, "chunk size {chunk}");
    }
}

/// Asserts every wide cell has a continuation and vice versa.
pub fn assert_wide_invariants(terminal: &Terminal) {
    let screen = terminal.screen();
    let size = screen.size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let Some(cell) = screen.cell(CellPos::new(row, col)) else {
                continue;
            };
            match cell.width() {
                CellWidth::Wide => {
                    let next = col.saturating_add(1);
                    assert!(next < size.cols, "wide at row {row} col {col}");
                    let width = screen
                        .cell(CellPos::new(row, next))
                        .map(Cell::width);
                    assert_eq!(width, Some(CellWidth::Continuation));
                }
                CellWidth::Continuation => {
                    assert!(col > 0, "continuation at row {row} col 0");
                    let width = screen
                        .cell(CellPos::new(row, col.saturating_sub(1)))
                        .map(Cell::width);
                    assert_eq!(width, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}
