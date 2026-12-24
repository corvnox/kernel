// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_kernel::{Terminal, TerminalConfig};

fn main() {
    let stream = b"\x1b[?1h\x1b[?2004h\x1b[?1000h\x1b[?1006h\x1b[31mhello\x1b[0m\r\n\x1b[2J\x1b[H\x1b[?25l\x1b[?25h";
    let runs = 100_000;
    let mut terminal = Terminal::new(TerminalConfig::new(80, 24));
    let start = Instant::now();
    for _ in 0..runs {
        terminal.feed(stream);
        black_box(terminal.take_events());
        black_box(terminal.take_replies());
    }
    let elapsed = start.elapsed();
    black_box(terminal.screen().row_text(0));
    let bytes = stream.len() * runs;
    println!(
        "kernel_input: {bytes} bytes, {:.2} ms, {:.2} MiB/s",
        elapsed.as_secs_f64() * 1000.0,
        bytes as f64 / (1024.0 * 1024.0) / elapsed.as_secs_f64()
    );
}
