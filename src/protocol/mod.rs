// SPDX-License-Identifier: GPL-3.0-or-later

//! Protocol dispatch: C0/ESC/CSI/SGR/OSC handlers for the kernel engine.

mod control;
mod csi;
mod dispatcher;
mod esc;
mod osc;
mod sgr;
