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

//! Render metadata about a [`ManifestEntry`] with output similar to GNU stat.
use super::DisplayQuestion;
use crate::store::EntryStat;

#[expect(unused, reason = "docs only")]
use crate::store::model::ManifestEntry;

use std::fmt::Write;

use colored::Colorize;
use indicatif::HumanBytes;

/// The names of each stat "ID" in order of appearance in the output.
const STAT_IDS: [&str; 8] = [
    "PATH", "ID", "FORMAT", "SIZE", "EXTERNAL", "FILES", "DIRS", "LANGS",
];
const MAX_ID_LEN: usize = max_id_len(&STAT_IDS);

/// Render metadata about a [`ManifestEntry`] with output similar to GNU stat.
///
/// It may be more convenient to call [`EntryStat::render_stat`] instead.
pub fn render_stat(stat: &EntryStat) -> String {
    let rows = [
        vec![StatField {
            label: STAT_IDS[0],
            value: format!("{}", stat.path.display()),
        }],
        vec![StatField {
            label: STAT_IDS[1],
            value: stat.id.to_string(),
        }],
        vec![StatField {
            label: STAT_IDS[2],
            value: format!("{}", stat.format),
        }],
        vec![
            StatField {
                label: STAT_IDS[3],
                value: format!(
                    "{:<10}",
                    DisplayQuestion(stat.size.map(HumanBytes)).to_string()
                ),
            },
            StatField {
                label: STAT_IDS[4],
                value: DisplayQuestion(stat.external).to_string(),
            },
        ],
        vec![
            StatField {
                label: STAT_IDS[5],
                value: format!("{:<10}", stat.files),
            },
            StatField {
                label: STAT_IDS[6],
                value: format!("{:<10}", stat.dirs),
            },
        ],
        vec![StatField {
            label: STAT_IDS[7],
            value: stat
                .langs
                .iter()
                .map(|l| l.name.clone())
                .collect::<Vec<String>>()
                .join(", "),
        }],
    ];

    let mut out = String::new();

    for row in rows {
        if let Some((first, rest)) = row.split_first() {
            let first_pad = " ".repeat(MAX_ID_LEN - first.label.len());
            let first_row = first.to_coloured_row();
            let rest_rows = rest
                .iter()
                .map(|s| s.to_coloured_row())
                .collect::<Vec<String>>()
                .join(" ");

            _ = writeln!(&mut out, "{first_pad}{first_row} {rest_rows}");
        }
    }
    out
}

/// Retrieves the length (in bytes) of the maximum ID
const fn max_id_len(strings: &[&str]) -> usize {
    let mut max = 0;
    let mut i = 0;
    while i < strings.len() {
        let len = strings[i].len();
        if len > max {
            max = len;
        }
        i += 1;
    }
    max
}

struct StatField {
    label: &'static str,
    value: String,
}

impl StatField {
    pub fn to_coloured_row(&self) -> String {
        format!("{}: {}", self.label.bold().dimmed(), self.value)
    }
}
