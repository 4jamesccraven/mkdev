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

//! Implementation of `mk store scry`.
//!
//! This command has output similar to GNU stat.
use clap_complete::ArgValueCompleter;

use crate::cli::completion::recipe_completer;

use super::*;

#[derive(Parser, Debug)]
pub struct Scry {
    /// The recipe to display.
    #[arg(add = ArgValueCompleter::new(recipe_completer))]
    pub recipe: String,

    /// Output as JSON.
    #[arg(short, long)]
    pub json: bool,
}

impl MkdevCommand for Scry {
    fn execute(self, store: RecipeStore) -> MkdevResult<()> {
        scry_command(self, store)
    }
}

pub fn scry_command(args: Scry, store: RecipeStore) -> MkdevResult<()> {
    let id = store.pick_id(args.recipe)?;
    let stat = store.stat(id)?;

    if args.json {
        println!("{}", stat.to_json()?);
    } else {
        print!("{}", stat.render_stat());
    }

    Ok(())
}
