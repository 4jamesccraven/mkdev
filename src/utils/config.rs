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

//! mkdev's user configuration file.
use crate::cli::Cli;
use crate::error::{Error, ErrorContext, MkdevResult};
use crate::fs;
use crate::presentation::FormatConfig;
use crate::recipe::RecipeStore;

use std::collections::HashMap;
use std::default::Default;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use confique::Config as Confique;
use serde::{Deserialize, Serialize};

pub const MKDEV_CONFIG_VAR: &str = "MKDEV_CONFIG";
static CONFIG: OnceLock<Config> = OnceLock::new();

// These doc comments are used to generate the `mkdev-config(5)` man page. They must remain
// formatted this way as they are parsed directly.
#[derive(Confique, Serialize, Deserialize, Debug)]
pub struct Config {
    /// Path to a directory which contains mkdev recipes. New recipes will be written here.
    ///
    /// Default:
    /// Absent (evaluates to ~/.local/share/mkdev on Linux)
    #[serde(default = "RecipeStore::default_recipe_dir")]
    pub recipe_dir: PathBuf,
    /// Directories that contain additional mkdev recipes. New recipes will not be written here, but
    /// if manually added, mkdev can track existing ones. Directories should be specified from lowest
    /// to highest precedence, as subsequent recipes will override previous ones, potentially
    /// without warning.
    ///
    /// Default:
    /// Empty
    #[serde(default = "Vec::new")]
    pub extra_dirs: Vec<PathBuf>,
    /// Whether multiselect prompts in interactive mode should allow for vim keybindings. Note that
    /// this can make filtering more difficult (because h, j, k, and l will be reserved).
    ///
    /// Default:
    /// false
    #[serde(default = "default_vim")]
    pub vim: bool,
    /// A mapping of key-value pairs used when building a recipe that defines what a token should
    /// evaluate to. For example, {{date}} => "date +%D".
    ///
    /// Default:
    /// \[subs\]
    /// user = "whoami"
    /// name = "mk::name"
    /// dir = "mk::dir"
    /// year = "date +%Y"
    /// month = "date +%m"
    /// day = "date +%d"
    #[serde(default = "default_subs")]
    pub subs: HashMap<String, String>,
    /// User defined formatting for recipes.
    /// Default: See `DisplayConfig::default`
    #[serde(default)]
    #[config(nested)]
    pub recipe_fmt: FormatConfig,
}

impl Config {
    /// Gets a reference to the global [`Config`] struct.
    ///
    /// This method must **not** be called before one of the initialisers has been called (e.g.,
    /// [`Config::init`] or [`Config::from_args`]). If it is, the main thread will exit with an
    /// error code. See [`crate::borked`].
    pub fn get() -> &'static Self {
        match CONFIG.get() {
            Some(cfg) => cfg,
            None => crate::borked!("`Config::get` called before initialisation"),
        }
    }

    /// Initialise the config using the the CLI. The path to the config is resolved in this order
    /// (Highest to lowest precedence):
    /// 1. The value of `--config` on the command
    /// 2. The value of the environment variable `MKDEV_CONFIG`
    /// 3. The default path (see [`Config::default_path`])
    ///
    /// ## Environment Variables
    /// The environment variables are read into the `config` attribute of the [`Cli`] struct, so no
    /// manual parsing happens in this method. It is CLAP that establishes the precedence of the
    /// manually specified flag over the environment variable.
    pub fn from_args(args: &Cli) -> MkdevResult<&'static Self> {
        let cfg_arg = args.config.as_deref();
        Self::from_file(cfg_arg.map_or_else(Self::default_path, Path::to_path_buf))
    }

    /// Initialise the config from the resolved config path.
    ///
    /// The path is either the value of the environment variable `MKDEV_CONFIG` or the default path
    /// (see [`Config::default_path`]).
    pub fn init() -> MkdevResult<&'static Self> {
        let override_path = std::env::var(MKDEV_CONFIG_VAR).map(PathBuf::from).ok();
        Self::from_file(override_path.unwrap_or_else(Self::default_path))
    }

    /// Reads the config from the given path, or, if it doesn't exist, provides the default values.
    /// If the file did not exist, the defaults are written to the given path.
    ///
    /// If the config is already loaded, then the provided path is ignored.
    ///
    /// ## Errors
    /// Errors are returned if the path exists but does not contain valid TOML, or if any IO-based
    /// errors occur.
    pub fn from_file<P>(path: P) -> MkdevResult<&'static Self>
    where
        P: AsRef<Path>,
    {
        if let Some(config) = CONFIG.get() {
            return Ok(config);
        }

        let path = path.as_ref();
        if path.is_file() {
            let contents = fs::read_to_string(path, ErrorContext::Config)?;
            let config = toml::from_str(&contents).map_err(|e| Error::Deserialisation {
                cause: e.to_string(),
                context: ErrorContext::Config,
            })?;
            CONFIG
                .set(config)
                .expect("CONFIG is guaranteed to not be set by prior check");
            return Ok(CONFIG.get().unwrap());
        }

        if let Some(parent) = path.parent()
            && !parent.is_dir()
        {
            fs::create_dir_all(parent, ErrorContext::Config)?;
        }

        let default = Self::default();
        fs::write(path, default.to_toml()?, ErrorContext::Config)?;

        CONFIG
            .set(default)
            .expect("CONFIG is guaranteed to not be set by prior check");
        Ok(CONFIG.get().unwrap())
    }

    /// Serialise this [`Config`] to a TOML [`String`].
    ///
    /// This is a convenience method to avoid littering the codebase with calls to `map_err`.
    pub fn to_toml(&self) -> MkdevResult<String> {
        toml::to_string(&self).map_err(|e| Error::Serialisation {
            cause: e.to_string(),
            context: ErrorContext::Config,
        })
    }

    /// Serialise and print `self`.
    ///
    /// Returns an [`Error::Serialisation`] if serialisation fails.
    pub fn print(&self) -> MkdevResult<()> {
        let self_str = self.to_toml()?;
        println!("{self_str}");
        Ok(())
    }

    /// Gets the default config file path. Typically resolves to `$HOME/.config/mkdev/config.toml`.
    pub fn default_path() -> PathBuf {
        let cfg_dir = dirs::config_dir()
            .expect("$XDG_CONFIG_HOME is not set; cannot determine config directory.");

        PathBuf::from_iter([
            cfg_dir.as_path(),
            Path::new("mkdev"),
            Path::new("config.toml"),
        ])
    }
}

/// The default substitutions to be used at build time.
///
/// mk::dir and mk::name are special reserved values provided directly by mkdev. The other values
/// are some simple defaults to get the currently logged in user's username or to get the
/// components of the date.
fn default_subs() -> HashMap<String, String> {
    HashMap::from_iter(
        [
            ("dir", "mk::dir"),
            ("name", "mk::name"),
            ("user", "whoami"),
            ("day", "date +%d"),
            ("month", "date +%m"),
            ("year", "date +%Y"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string())),
    )
}

/// Whether menus should use vim keybindings by default.
fn default_vim() -> bool {
    false
}

impl Default for Config {
    fn default() -> Self {
        let recipe_dir = RecipeStore::default_recipe_dir();
        let extra_dirs = Vec::new();
        let vim = default_vim();
        let subs = default_subs();
        let recipe_fmt = FormatConfig::default();

        Self {
            recipe_dir,
            extra_dirs,
            vim,
            subs,
            recipe_fmt,
        }
    }
}
