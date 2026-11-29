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

//! The error type for mkdev.
use crate::borked;
use std::io;
use std::path::PathBuf;

use rust_i18n::t;

pub type MkdevResult<T> = Result<T, Error>;

/// Monolithic error type for mkdev.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    // ------------------------------------------------------------
    //  Recipe Resolution
    // ------------------------------------------------------------
    /// Recipe(s) were not specified.
    #[error("{}", t!("errors.none_specified", subject => .subject))]
    NoneSpecified { subject: String },

    /// The value is invalid in the context it was received.
    #[error(
        "{}{}",
        t!("errors.invalid", subject => .subject),
        if let Some(eg) = .examples && !eg.is_empty() {
            format!(":\n{}", eg.join("\n"))
        } else {
            String::new()
        }
    )]
    Invalid {
        subject: String,
        examples: Option<Vec<String>>,
    },

    /// The query does not uniquely identify a single recipe.
    #[error(
        "{} '{}' ({})",
        t!("errors.ambiguous"),
        .query,
        .possibilities.join(", "),
    )]
    AmbiguousShortRecipe {
        query: String,
        possibilities: Vec<String>,
    },

    // ------------------------------------------------------------
    //  CLI Mode
    // ------------------------------------------------------------
    /// The action would be destructive.
    #[error("{}", t!("errors.destruction", name => .name))]
    DestructiveAction { name: String },

    /// The user-defined exclude arguments were malformed.
    ///
    /// Note: this is effectively an ignore error, which is itself effectively an IO error.
    #[error("{}: {}", t!("errors.exclude"), .cause)]
    Exclude { cause: String },

    // ------------------------------------------------------------
    //  Interactive Mode
    // ------------------------------------------------------------
    /// The input device was not a TTY (during interactive mode).
    #[error("{}", t!("errors.not_tty"))]
    NotTTY,

    /// The user canceled an interactive process.
    #[error("{}", t!("errors.interrupted"))]
    InteractiveCancelled,

    // ------------------------------------------------------------
    //  Backup Archive Validation
    // ------------------------------------------------------------
    /// A backup archive has no manifest payload.
    #[error(
        "{}",
        t!("errors.no_archive_manifest", manifest => crate::store::backup::MANIFEST_FILE)
    )]
    NoArchiveManifest,

    /// A pseudo-path in a backup archive has no parent directory.
    #[error("{}", t!("errors.orphaned_archive_member", path => .0.display()))]
    OrphanedArchiveMember(PathBuf),

    /// A pseudo-path in a backup archive has a parent index which does not correspond to any known
    /// parent.
    #[error(
        "{}",
        t!(
            "errors.invalid_archive_index",
            index => .parsed_index,
            path => .pseudo_path.display()
        )
    )]
    InvalidArchiveIndex {
        parsed_index: u32,
        pseudo_path: PathBuf,
    },

    // ------------------------------------------------------------
    //  (De)serialisation
    // ------------------------------------------------------------
    /// The value failed to serialise.
    #[error("{}\n{}", t!("errors.serialise", context => .context), .cause)]
    Serialisation {
        cause: String,
        context: ErrorContext,
    },

    /// The value failed to deserialise.
    #[error("{}\n{}", t!("errors.deserialise", context => .context), .cause)]
    Deserialisation {
        cause: String,
        context: ErrorContext,
    },

    // ------------------------------------------------------------
    //  Compression
    // ------------------------------------------------------------
    /// Could not compress something.
    #[error("{}", t!("errors.compression_failure", cause => .0))]
    CompressionFailure(std::io::Error),

    // ------------------------------------------------------------
    //  Child Processes
    // ------------------------------------------------------------
    /// Could not spawn the child process.
    #[error("{}:\n{}", t!("errors.spawn_failure", what => .what), .why)]
    SpawnFailure { what: String, why: io::Error },

    /// Could not write to child process.
    #[error("{}:\n{}", t!("errors.pipe_failure"), .why)]
    PipeFailure { why: io::Error },

    /// Could not collect child exit status.
    #[error("{}:\n{}", t!("errors.wait_failure"), .why)]
    WaitFailure { why: io::Error },

    /// Child exited with a non-zero status.
    #[error(
        "{}",
        match .code {
            Some(code) => format!("{}: {}", t!("errors.child_failed_with"), code),
            None => t!("errors.child_failed_unknown").into_owned(),
        }
    )]
    UnsuccessfulChild { code: Option<i32> },

    // ------------------------------------------------------------
    //  Filesystem
    // ------------------------------------------------------------
    /// The filesystem operation lacked the necessary privileges to complete.
    #[error("{}", t!("errors.fs_denied", which => .which.display(), context => .context))]
    FsDenied {
        which: PathBuf,
        context: ErrorContext,
    },

    /// The file's contents were not UTF-8 encoded.
    #[error("{}", t!("errors.not_utf8", file => .which.display()))]
    NotUTF8 { which: PathBuf },

    /// The file's name was empty or `..`.
    #[error("{}", t!("errors.no_file_name"))]
    NoFileName,

    // ------------------------------------------------------------
    //  Miscellaneous
    // ------------------------------------------------------------
    #[error(transparent)]
    ParseInt(#[from] std::num::ParseIntError),
}

impl From<ignore::Error> for Error {
    fn from(e: ignore::Error) -> Self {
        Error::Exclude {
            cause: e.to_string(),
        }
    }
}

impl From<inquire::error::InquireError> for Error {
    fn from(value: inquire::error::InquireError) -> Self {
        match value {
            inquire::InquireError::NotTTY => Error::NotTTY,
            inquire::InquireError::OperationCanceled => Error::InteractiveCancelled,
            inquire::InquireError::OperationInterrupted => Error::InteractiveCancelled,
            _ => borked!(value),
        }
    }
}

/// A context for more generic error types.
#[derive(Clone, Copy, Debug)]
pub enum ErrorContext {
    /// while importing or exporting a backup
    Backup,
    /// While loading the config
    Config,
    /// While deleting a recipe
    Delete,
    /// While instantiating a recipe
    Evoke,
    /// While loading a recipe or something related to it
    Gather,
    /// While creating a new recipe
    Imprint,
    /// While generating a man page
    Man,
    /// While working with a temporary file
    Tempfile,
}

impl std::fmt::Display for ErrorContext {
    #[rustfmt::skip]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ErrorContext::Backup   => t!("contexts.backup"),
                ErrorContext::Config   => t!("contexts.config"),
                ErrorContext::Delete   => t!("contexts.delete"),
                ErrorContext::Evoke    => t!("contexts.evoke"),
                ErrorContext::Gather   => t!("contexts.gather"),
                ErrorContext::Imprint  => t!("contexts.imprint"),
                ErrorContext::Man      => t!("contexts.man"),
                ErrorContext::Tempfile => t!("contexts.tempfile"),
            }
        )
    }
}
