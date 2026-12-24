// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_kernel::{Terminal, TerminalConfig};

fn main() {
    let mut payload = Vec::new();
    for i in 0..1_000 {
        payload.extend_from_slice(
            format!("line {i}: \x1b[31mred\x1b[0m \x1b[1;4mstyle\x1b[0m \x1b[38;2;10;20;30mrgb\x1b[0m\r\n")
                .as_bytes(),
        );
    }
    let runs = 20;
    let start = Instant::now();
    for _ in 0..runs {
        let mut terminal = Terminal::new(TerminalConfig::new(120, 40));
        terminal.feed(&payload);
        black_box(terminal.screen().row_text(0));
        black_box(terminal.take_events());
        black_box(terminal.take_replies());
    }
    let elapsed = start.elapsed();
    let bytes = payload.len() * runs;
    let mib_s = bytes as f64 / (1024.0 * 1024.0) / elapsed.as_secs_f64();
    println!(
        "kernel_screen: {bytes} bytes, {:.2} ms, {mib_s:.2} MiB/s",
        elapsed.as_secs_f64() * 1000.0
    );
}
