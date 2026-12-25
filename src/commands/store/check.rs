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

//! Implementation of `mk store check`.
use super::*;

use crate::{
    error::MkdevResult, presentation::truncate_path_delta, recipe::RecipeId,
    store::model::ManifestEntry,
};

#[derive(Parser, Debug)]
pub struct Check {
    /// Allow older recipes to retain older formats.
    ///
    /// Without this option, older formats get converted to newer ones.
    #[arg(short = 'D', long, conflicts_with = "show_kind")]
    pub ignore_deprecated: bool,

    /// Allow recipes files to differ from their IDs.
    ///
    /// Without this option, a recipe `foo` in `bar.toml` gets moved to `foo.toml`.
    #[arg(short = 'F', long, conflicts_with = "show_kind")]
    pub ignore_filename: bool,

    /// Print the backing format of each recipe and exit.
    ///
    /// This skips other checks, and writes no changes.
    #[arg(short = 'k', long)]
    pub show_kind: bool,

    /// Forcibly allow destructive actions.
    #[arg(short = 'f', long = "force", requires = "write_changes")]
    pub force_destructive: bool,

    /// Write fixes to the store.
    ///
    /// It is recommended to first create a backup with `mk store export`.
    #[arg(short = 'W', long, conflicts_with = "show_kind")]
    pub write_changes: bool,
}

impl MkdevCommand for Check {
    fn execute(self, store: RecipeStore) -> MkdevResult<()> {
        check_command(self, store)
    }
}

pub fn check_command(args: Check, mut store: RecipeStore) -> MkdevResult<()> {
    let manifest_copy: Vec<_> = store
        .pick_values()
        .map(|(i, e)| (i.clone(), e.clone()))
        .collect();

    // If `--show-kind` is provided, print the kind of each recipe and exit.
    if args.show_kind {
        manifest_copy
            .into_iter()
            .for_each(|(id, e)| println!("{id}: {}", e.kind));
        return Ok(());
    }

    // Perform the checks without making any changes.
    let check_results = manifest_copy
        .into_iter()
        .map(|(id, src)| -> Result<CheckEntry, Error> {
            Ok(CheckEntry {
                correct_filename: !(args.ignore_filename || store.filename_matches_id(&id)?),
                outdated_format: !(args.ignore_deprecated || store.recipe_is_modern(&id)?),
                id,
                src,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    // Perform safety checks to ensure data isn't overwritten, if necessary.
    let safe_mode = args.write_changes && !args.force_destructive;
    let final_changes = if safe_mode {
        let (destructive_changes, safe_changes): (Vec<_>, Vec<_>) = check_results
            .into_iter()
            .partition(CheckEntry::rename_is_destructive);

        if destructive_changes.is_empty() {
            safe_changes
        } else {
            return report_destructive_changes(destructive_changes);
        }
    } else {
        check_results
    };

    for change in final_changes {
        if change.has_changes() {
            eprintln!("CHANGE: '{}'", change.id);
        } else {
            continue;
        }

        let e = change.src;
        if change.correct_filename {
            let new_filename = RecipeStore::store_name(&e.recipe);
            let mut fs_path = e.store_path.clone();
            fs_path.set_file_name(&new_filename);

            let [from, to] = truncate_path_delta(&[&e.store_path, &fs_path])
                .try_into()
                .expect("output length is the same as input length");

            eprintln!("  RENAME  : '{from}' -> '{to}'",);
            if args.write_changes {
                store.rename_file(&change.id, &new_filename)?;
            }
        }

        if change.outdated_format {
            eprintln!("  REFORMAT: from outdated '{}'", e.kind);
            if args.write_changes {
                _ = store.replace_in_place(&change.id, e.recipe)?;
            }
        }

        eprintln!()
    }

    Ok(())
}

#[derive(Clone, Debug)]
struct CheckEntry {
    pub id: RecipeId,
    pub src: ManifestEntry,
    pub correct_filename: bool,
    pub outdated_format: bool,
}

impl CheckEntry {
    /// Determines whether there are any changes to make.
    fn has_changes(&self) -> bool {
        self.correct_filename || self.outdated_format
    }

    /// Determines whether renaming the source file of this recipe would overwrite an existing file.
    fn rename_is_destructive(&self) -> bool {
        if !self.correct_filename {
            return false;
        }

        let new_filename = RecipeStore::store_name(&self.src.recipe);
        let mut new_path = self.src.store_path.clone();
        new_path.set_file_name(&new_filename);

        new_path.exists()
    }
}

// TODO: convert to `MkdevResult<!>` on 1.100
fn report_destructive_changes(destructive: Vec<CheckEntry>) -> MkdevResult<()> {
    let mut destructive: Vec<_> = destructive
        .into_iter()
        .map(|e| format!("{}", RecipeStore::store_name(&e.src.recipe).display()))
        .collect();

    let list = destructive.join("\n");

    let err_msg = match destructive.len() {
        1 => destructive.remove(0),
        2.. => format!("{}, ...", destructive[0]),
        0 => unreachable!(),
    };

    // TODO: i18n
    crate::warning!(
        "Renaming these file(s) would overwrite existing data. Resolve the conflicts manually, or pass `--force` to overwrite the data."
    );
    eprintln!("{list}");
    Err(Error::DestructiveAction { name: err_msg })
}
