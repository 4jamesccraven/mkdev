// mkdev - Save your boilerplate instead of writing it
// Copyright (C) 2026  James C. Craven <4jamesccraven@gmail.com>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Utilities for displaying recipes on the command line.
mod content_tree;
mod format_aliases;
mod format_config;
mod output_format;
mod recipe_list;
mod render_stat;

pub use content_tree::recipe_treefmt;
pub use format_aliases::format_aliases;
pub use format_config::FormatConfig;
pub use output_format::OutputFormat;
pub use recipe_list::format_recipe_list;
pub use render_stat::render_stat;

use std::fmt::Display;
use std::path::{Path, PathBuf};

/// A helper that displays an option as "??" when it is [`None`].
pub struct DisplayQuestion<T>(pub Option<T>);

impl<T: Display> Display for DisplayQuestion<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Some(ref val) => f.pad(&val.to_string()),
            None => f.pad("??"),
        }
    }
}

/// Strips common prefices paths and displays only the different parts.
pub fn truncate_path_delta<P>(paths: &[P]) -> Vec<String>
where
    P: AsRef<Path>,
{
    let common = paths
        .iter()
        .filter_map(|p| p.as_ref().parent())
        .map(PathBuf::from)
        .reduce(|a, b| {
            a.components()
                .zip(b.components())
                .take_while(|(x, y)| x == y)
                .map(|(x, _)| x.as_os_str())
                .collect::<PathBuf>()
        })
        .unwrap_or_default();

    paths
        .iter()
        .map(|p| p.as_ref().strip_prefix(&common).unwrap_or(p.as_ref()))
        .map(|p| format!("[...]/{}", p.display()))
        .collect()
}
