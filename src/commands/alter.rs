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

//! Implementation of `mk alter`.
use super::MkdevCommand;

use crate::cli::completion::recipe_completer;
use crate::error::MkdevResult;
use crate::recipe::RecipeStore;
use crate::ui::run_editor;
use crate::warning;

use clap::Parser;
use clap_complete::ArgValueCompleter;
use rust_i18n::t;

#[derive(Parser, Debug)]
pub struct Alter {
    /// The recipe to edit
    #[arg(add = ArgValueCompleter::new(recipe_completer))]
    pub recipe: String,
}

impl MkdevCommand for Alter {
    fn execute(self, store: RecipeStore) -> MkdevResult<()> {
        alter_command(self, store)
    }
}

pub fn alter_command(args: Alter, mut store: RecipeStore) -> MkdevResult<()> {
    let original_recipe = store.pick_one(&args.recipe)?.recipe.clone();
    let original_is_external = store.is_external(&original_recipe.as_id()) == Some(true);

    if let Some(new_recipe) = run_editor(&original_recipe)? {
        // Issue a warning for changes to external data.
        if store.is_external(&new_recipe.as_id()) == Some(true) || original_is_external {
            warning!("{}", t!("recipes.external"));
        }

        // Store the recipe's new path.
        _ = store.replace(&original_recipe, new_recipe)?;
    }

    Ok(())
}
