// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell representation.

use corvnox_types::Attrs;

/// Horizontal extent classification of a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellWidth {
    /// A normal one-column cell (including blank cells).
    #[default]
    Narrow,
    /// The leading cell of a two-column grapheme.
    Wide,
    /// The trailing placeholder cell of a wide grapheme.
    Continuation,
}

/// One screen cell: optional interned cluster id, width class and attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    cluster: Option<u32>,
    width: CellWidth,
    attrs: Attrs,
}

impl Cell {
    pub(crate) fn blank(attrs: Attrs) -> Self {
        Self {
            cluster: None,
            width: CellWidth::Narrow,
            attrs,
        }
    }

    pub(crate) fn new(cluster: u32, width: CellWidth, attrs: Attrs) -> Self {
        Self {
            cluster: Some(cluster),
            width,
            attrs,
        }
    }

    pub(crate) fn continuation(attrs: Attrs) -> Self {
        Self {
            cluster: None,
            width: CellWidth::Continuation,
            attrs,
        }
    }

    pub(crate) fn cluster_id(&self) -> Option<u32> {
        self.cluster
    }

    pub(crate) fn set_cluster(&mut self, cluster: u32) {
        self.cluster = Some(cluster);
    }

    pub(crate) fn set_width(&mut self, width: CellWidth) {
        self.width = width;
    }

    pub(crate) fn clear(&mut self, attrs: Attrs) {
        self.cluster = None;
        self.width = CellWidth::Narrow;
        self.attrs = attrs;
    }

    /// Returns the cell's width classification.
    #[must_use]
    pub fn width(&self) -> CellWidth {
        self.width
    }

    /// Returns the cell's attributes.
    #[must_use]
    pub fn attrs(&self) -> Attrs {
        self.attrs
    }

    /// Returns `true` when the cell is blank and not a continuation cell.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.cluster.is_none() && self.width == CellWidth::Narrow
    }
}
