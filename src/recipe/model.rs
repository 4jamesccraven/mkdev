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

//! Definitions for the metadata and declarative data of a standard Recipe.
//!
//! # Recipe IDs
//! mkdev recipes are always part of exactly one namespace: either the global, nameless one, or a
//! custom one specified by the user, e.g.:
//! - `::foo` (global)
//! - `python::foo` (custom)
//!
//! The namespace in an ID is everything preceding the **last** double colon, including colon
//! characters:
//! ```text
//! foo_namespace::bar_recipe
//! ^            ^ ^
//! |            | |
//! |            | +-- recipe name
//! |            +---- delimiter
//! +----------------- namespace
//! ```
//!
//! As mentioned above, if the delimiter appears multiple times, only the last one is respected:
//! ```text
//! let the id equal "foo::bar::baz::qux":
//!
//! foo::bar::baz ::qux
//! ^^^^^^^^^^^^^ ^ ^
//! |             | |
//! |             | +-- recipe name: qux
//! |             +---- the only delimiter that is honoured
//! +------------------ namespace: "foo::bar::baz"
//! ```
use super::version::deserialise_declarative_recipe;
use super::{Language, RecipeItem};

use crate::error::MkdevResult;
use crate::recipe::detection::languages_for;
use crate::recipe::version::RecipeKind;

use std::fmt::Display;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// A mkdev recipe (v2).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Recipe {
    /// A unique identifier for the recipe.
    ///
    /// Determines both the name of the file the recipe is stored in as well as how mkdev will
    /// display information about it.
    pub name: String,

    /// A description of the recipe (Optional)
    #[serde(default = "String::new")]
    pub description: String,

    /// The programming languages (or file formats) found in the recipe's contents.
    #[serde(default = "Vec::new")]
    pub languages: Vec<Language>,

    /// The contents the recipe holds.
    pub contents: Vec<RecipeItem>,
}

impl Recipe {
    // ------------------------------------------------------------
    // Conversion
    // ------------------------------------------------------------
    pub fn from_toml(toml: &str) -> MkdevResult<(Self, RecipeKind)> {
        deserialise_declarative_recipe(toml)
    }

    // ------------------------------------------------------------
    // Identity
    // ------------------------------------------------------------

    /// Get `self.name` as structured data.
    pub fn as_id(&self) -> RecipeId {
        self.into()
    }

    /// Get the recipe's short name with no namespace component.
    pub fn shortname(&self) -> &str {
        destructure_id_str(&self.name).1
    }

    /// Get the recipe's namespace.
    ///
    /// Returns `Some(namespace)` if it belongs to a named namespace, or `None` if it belongs to the
    /// global namespace.
    pub fn namespace(&self) -> Option<&str> {
        destructure_id_str(&self.name).0
    }

    // ------------------------------------------------------------
    // Content alteration
    // ------------------------------------------------------------

    /// Replaces a specific item in a recipe with a new one.
    ///
    /// Returns `true` if the value was successfully found and replaced. Returns `false` if no matching
    /// item was found or if the item was a different type (i.e., setting a File to a Directory and vice
    /// versa)
    pub fn replace_content(&mut self, old_name: &Path, new_item: RecipeItem) -> bool {
        use crate::set_if_changed;
        match self
            .contents
            .iter_mut()
            .find(|item| item.as_path() == old_name)
        {
            Some(item) => match (item, new_item) {
                (RecipeItem::File(f), RecipeItem::File(other)) => {
                    set_if_changed!(f.name, other.name) || set_if_changed!(f.content, other.content)
                }
                (RecipeItem::Directory(d), RecipeItem::Directory(other)) => {
                    set_if_changed!(*d, other)
                }
                _ => false,
            },
            None => false,
        }
    }

    // ------------------------------------------------------------
    // Canonicalisation
    // ------------------------------------------------------------

    /// Takes a partially canonical recipe and enforces canonicalisation.
    ///
    /// A recipe is canonical when:
    /// - The language metadata accurately reflects the languages present in the recipe's contents.
    /// - The contents model all file paths, including intermediate directories.
    ///
    /// This concept is important specifically for editing recipes that already exist. When a recipe
    /// is first imprinted, all of these things are inherently true. But, in particular, if a user
    /// deletes a content item, it may be the only one containing one of the detected languages, or
    /// it may be a directory that has children.
    ///
    /// These distinctions often don't matter in practice---most functionality is programmed
    /// defensively (e.g., checking for parent directories), or in the case of language metadata it
    /// is just that, metadata.
    pub fn canonicalise(&mut self) {
        self.canonicalise_languages();
        self.canonicalise_contents();
    }

    /// Updates the recipe's language metadata to reflect its contents.
    pub fn canonicalise_languages(&mut self) {
        let new_langs = languages_for(&self.contents);
        self.languages = new_langs;
    }

    /// Updates the recipe's contents with missing intermediate values.
    pub fn canonicalise_contents(&mut self) {
        let new_contents = canonicalise_with_tree(&self.contents);
        self.contents = new_contents;
    }

    /// Converts a [`Recipe`] to an owned, canonical clone.
    pub fn to_canonical(&self) -> Self {
        let languages = languages_for(&self.contents);
        let contents = canonicalise_with_tree(&self.contents);

        Self {
            contents,
            languages,
            ..self.clone()
        }
    }

    /// Converts this [`Recipe`] into its canonical representation, consuming the original.
    pub fn into_canonical(self) -> Self {
        let languages = languages_for(&self.contents);
        let contents = canonicalise_with_tree(&self.contents);

        Self {
            contents,
            languages,
            ..self
        }
    }
}

fn canonicalise_with_tree(contents: &[RecipeItem]) -> Vec<RecipeItem> {
    super::tree::RecipeItemTree::from_iter(contents).into_items()
}

// RecipeId

/// A destructured unique identifier for a recipe.
///
/// RecipeIDs are read/parsed from the right.
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RecipeId {
    /// A custom grouping for a recipe.
    /// Example:
    /// ```text
    ///        `foo::bar` -> namespace is `Some(foo)`
    /// `::foo::bar::baz` -> namespace is `Some(::foo::bar)`
    ///           `::bar` -> namespace is `None`
    ///             `bar` -> namespace is `None`
    /// ```
    pub namespace: Option<String>,

    /// The primary "name" of the recipe.
    ///
    /// This comes after the namespace, if there is one.
    /// Example
    /// ```text
    ///        `foo::bar` -> shortname is `bar`
    /// `::foo::bar::baz` -> shortname is `baz`
    ///           `::bar` -> shortname is `bar`
    ///             `bar` -> shortname is `bar`
    /// ```
    pub shortname: String,

    /// The ID explicitly marked itself as global.
    /// Example:
    /// ```text
    ///        `foo::bar` -> explicit_global is `false`
    /// `::foo::bar::baz` -> explicit_global is `false`
    ///           `::bar` -> explicit_global is `true`
    ///             `bar` -> explicit_global is `false`
    /// ```
    pub explicit_global: bool,
}

impl RecipeId {
    /// Destructure the ID into its constituent parts.
    pub fn into_parts(self) -> (Option<String>, String) {
        (self.namespace, self.shortname)
    }

    /// Destructure the ID into its constituent parts, converting the [`Option`] namespace to an
    /// empty [`String`] on [`None`].
    pub fn into_strings(self) -> (String, String) {
        let (maybe_ns, shortname) = self.into_parts();
        (maybe_ns.unwrap_or_else(String::new), shortname)
    }
}

impl Display for RecipeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let id = match &self.namespace {
            Some(ns) => format!("{}::{}", ns, self.shortname),
            None if self.explicit_global => format!("::{}", self.shortname),
            None => self.shortname.to_string(),
        };

        f.pad(&id)
    }
}

impl<T: AsRef<str>> From<T> for RecipeId {
    fn from(id: T) -> Self {
        let id = destructure_id_str(id.as_ref());
        let namespace = id.0.map(str::to_owned);
        let shortname = id.1.to_owned();
        let explicit_global = id.2;

        Self {
            namespace,
            shortname,
            explicit_global,
        }
    }
}

impl From<&Recipe> for RecipeId {
    fn from(recipe: &Recipe) -> Self {
        Self::from(recipe.name.as_str())
    }
}

impl From<&RecipeId> for RecipeId {
    fn from(id: &RecipeId) -> Self {
        id.clone()
    }
}

// Helper Functions

/// Destructures a recipe id string.
///
/// This function performs the parsing without allocating new memory, for an owned representation,
/// use [`RecipeId::from`].
fn destructure_id_str(id: &str) -> (Option<&str>, &str, bool) {
    match id.rsplit_once("::") {
        // Explicit global namespace
        Some(("", shortname)) => (None, shortname, true),
        // Explicit non-global namespace
        Some((namespace, shortname)) => (Some(namespace), shortname, false),
        // Implicit namespace
        _ => (None, id, false),
    }
}
