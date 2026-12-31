// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen state: active/primary grids, attributes, charset, clusters, damage.

mod colors;
mod model;
mod queries;

pub(crate) use model::MAX_CLUSTER_ENTRIES;
pub use model::{DEFAULT_SCROLLBACK_LINES, Screen};
