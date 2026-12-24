// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_kernel::{Terminal, TerminalConfig};

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(120, 40));
    let line = b"\x1b[32mscrollback-line\x1b[0m\r\n";
    let lines = 20_000;
    let start = Instant::now();
    for _ in 0..lines {
        terminal.feed(line);
    }
    let elapsed = start.elapsed();
    black_box(terminal.screen().row_text(0));
    println!(
        "kernel_scroll: {lines} lines, {:.2} ms, {:.0} lines/s",
        elapsed.as_secs_f64() * 1000.0,
        lines as f64 / elapsed.as_secs_f64()
    );
}
