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

//! Implementation of `mk delete`.
//!
//! Used to delete recipes.
use super::MkdevCommand;

use crate::cli::completion::recipe_completer;
use crate::error::MkdevResult;
use crate::recipe::RecipeStore;
use crate::warn_if_external;

use clap::Parser;
use clap_complete::ArgValueCompleter;
use rust_i18n::t;

#[derive(Parser, Debug)]
pub struct Delete {
    /// The recipe(s) to delete, or namespace(s) if `--namespace` is specified.
    #[arg(add = ArgValueCompleter::new(recipe_completer))]
    pub targets: Vec<String>,

    /// Delete an entire namespace. [alias: -r]
    #[arg(short, short_alias = 'r', long)]
    pub namespace: bool,
}

impl MkdevCommand for Delete {
    fn execute(self, store: RecipeStore) -> MkdevResult<()> {
        delete_command(self, store)
    }
}

/// Deletes recipes based on command line arguments.
pub fn delete_command(args: Delete, mut store: RecipeStore) -> MkdevResult<()> {
    let ids: Vec<_> = if !args.namespace {
        store.pick_many(&args.targets)?.ids().collect()
    } else {
        args.targets
            .iter()
            .flat_map(|ns_id| store.pick_namespace(ns_id).ids())
            .collect()
    };

    ids.into_iter().try_for_each(|id| {
        // Warn the user if the store_path is a symlink.
        warn_if_external!(&id, store);

        // Delete and confirm the path deleted.
        let deleted_file = store.delete(id)?;
        println!(
            "{}",
            t!("recipes.delete_msg", path => &deleted_file.display())
        );
        Ok(())
    })
}
