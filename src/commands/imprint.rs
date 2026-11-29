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

//! Implementation of `mk imprint`.
//!
//! Imprinting creates a recipe from the current directory by recursively capturing its files and
//! subdirectories. The resulting paths and file contents are collected into a [`Recipe`] and
//! saved to the recipe directory.
use super::MkdevCommand;

use crate::error::{Error, ErrorContext, MkdevResult};
use crate::recipe::capture::{CaptureOpts, capture_contents_with};
use crate::recipe::{Recipe, RecipeStore};
use crate::ui::{self, confirm_recipe_overwrite};
use crate::{fs, recipe};
use crate::{render_doc, render_doc_short, warning};

use std::path::PathBuf;

use clap::{ArgAction, Parser};
use documented::DocumentedFields;
use rust_i18n::t;

#[derive(Parser, Debug, Default, DocumentedFields)]
pub struct Imprint {
    /// Use &lt;RECIPE&gt; as the recipe ID.
    ///
    /// Everything to the left of the last "::" will be considered a namespace.
    ///
    /// Any valid UTF-8 characters are allowed (including emojis).
    #[arg(
        default_value = "",
        required_unless_present = "interactive",
        help = render_doc_short!(Imprint, "recipe"),
        long_help = render_doc!(Imprint, "recipe"),
    )]
    pub recipe: String,

    /// Use &lt;DESCRIPTION&gt; as the recipe's description.
    #[arg(
        short, long,
        help = render_doc_short!(Imprint, "description"),
        long_help = render_doc!(Imprint, "description"),
    )]
    pub description: Option<String>,

    /// Imprint the recipe in interactive mode.
    #[arg(short, long)]
    pub interactive: bool,

    /// Paths/globs to exclude from the recipe.
    #[arg(short, long, value_name = "FILE/GLOB", action = ArgAction::Append)]
    pub exclude: Vec<String>,

    /// Disable default filters.
    ///
    /// By default the following sources are ignored:
    /// - Hidden files (beginning with .)
    /// - The contents of .gitignore
    /// - The contents of .ignore files
    #[arg(long, verbatim_doc_comment)]
    pub no_filter: bool,

    /// Forcibly allow destructive actions.
    #[arg(
        short = 'f',
        long = "force",
        // Retain -s for backwards compatibility.
        short_alias = 's',
        alias = "suppress-warnings"
    )]
    pub force_destructive: bool,

    /// Write the recipe as a Nix expression & save it to &lt;FILE&gt;
    #[arg(
        short = 'n',
        long,
        value_name = "FILE",
        help = render_doc_short!(Imprint, "to_nix"),
        long_help = render_doc!(Imprint, "to_nix"),
    )]
    pub to_nix: Option<PathBuf>,
}

impl MkdevCommand for Imprint {
    fn execute(self, store: RecipeStore) -> MkdevResult<()> {
        imprint_command(self, store)
    }
}

/// Imprints a recipe using arguments from the command line, and post processes it accordingly.
pub fn imprint_command(args: Imprint, mut store: RecipeStore) -> MkdevResult<()> {
    // Generate the new recipe
    let new = if args.interactive {
        ui::run_imprinter()?
    } else {
        // Capture the current directory with filters (unless the user disables them) and with any
        // additional exclusion globs the user provides.
        let overrides = args.exclude.iter().map(|e| format!("!{e}")).collect();
        let contents = capture_contents_with(CaptureOpts {
            filtered: !args.no_filter,
            overrides,
            ..Default::default()
        })?;

        Recipe {
            name: args.recipe,
            description: args.description.unwrap_or("".into()),
            languages: recipe::language::languages_for(&contents),
            contents,
        }
    };

    // If the user wants a nix expression, we write that file and bail early.
    if let Some(path) = args.to_nix {
        return write_to_nix(path, new);
    }

    // Is the action going to overwrite an existing recipe?
    let destructive = store.recipe_exists(&new.name);

    // We can proceed if no data will be overwritten...
    let can_proceed = !destructive
        // ... or if the user overrides safety warnings.
        || args.force_destructive
        || (args.interactive && confirm_recipe_overwrite(&new.name)?);

    // Warn the user if the original source was a symlink instead of a file.
    //
    // This allows, e.g., home-manager users to know that the file was only changed locally instead
    // of in the source of whatever program externally manages it.
    let is_external = store.is_external(&new.as_id()) == Some(true);
    if destructive && is_external {
        warning!("{}", t!("recipes.external"));
    }

    if !can_proceed {
        return Err(Error::DestructiveAction { name: new.name });
    }

    let save_location = store.save(new)?;
    println!("{}", save_location.display());

    Ok(())
}

/// Writes a recipe to a Nix file.
fn write_to_nix(path: PathBuf, recipe: Recipe) -> MkdevResult<()> {
    let recipe_as_nix = ser_nix::to_string(&recipe)
        .expect("ser_nix's serialisation is infallible with non-path types.");

    fs::write(path, recipe_as_nix, ErrorContext::Imprint)
}
