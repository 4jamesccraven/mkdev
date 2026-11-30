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

//! High level operations on the store.
//!
//! These operations are expected to be consumed as CLI subcommands, but in general they are the
//! bridge between some user interface and low-level store operations.
mod alter;
mod delete;
mod evoke;
mod examine;
mod imprint;
mod info;
mod list;
mod store;

pub use alter::*;
pub use delete::*;
pub use evoke::*;
pub use examine::*;
pub use imprint::*;
pub use info::*;
pub use list::*;
pub use store::*;

use crate::error::MkdevResult;
use crate::recipe::RecipeStore;

/// A trait that represents a command to be run against a [`RecipeStore`].
///
/// This enforces the type signature of the command, ensuring uniformity.
pub trait MkdevCommand {
    fn execute(self, store: RecipeStore) -> MkdevResult<()>;
}
