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

//! Backup creation and restoration for store indices.
//!
//!
//! ## Backup Archive Format
//! Mkdev's backup format is a gzipped tarball containing recipe files, and a single json payload,
//! `mk::manifest.json`.
//!
//! Because the tarball cannot contain absolute paths, the json manifest maps each recipe's
//! absolute parent to unsigned integers composed of 32 bits (u32). These IDs are themselves used as
//! pseudo-parents inside of the tarball. The integer ID 0 denotes a recipe that has no parent,
//! something that should, in practice, be impossible.
//!
//! ### Example Manifest Mapping:
//! ```json
//! {
//!     1: "/usr/share/mkdev",
//!     2: "/home/user/.local/share/mkdev",
//!     3: "/home/user/my-special-recipes"
//! }
//! ```
//!
//! Then, individual recipes might be stored like so:
//! ```text
//! 1/shellscript.toml
//! 2/python::default.toml
//! 2/python::lib.toml
//! 2/rust.toml
//! 3/my-secret-recipe.toml
//! ```
use super::RecipeStore;

use crate::error::{Context, Error};
use crate::{fs, warning};

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

const MANIFEST_FILE: &str = "mk::manifest.json";

impl RecipeStore {
    // ------------------------------------------------------------
    //  Backup Creation (export)
    // ------------------------------------------------------------

    /// Creates backup archive data from a list of indices.
    ///
    /// Returns the bytes of a tar archive.
    ///
    /// Returns an [`Err`] if the indices are not inside the store, or if the paths cannot be read.
    pub fn tar_indices(&self, indices: &[impl AsRef<Path>]) -> Result<Vec<u8>, Error> {
        self.tar_indices_with_progress(indices, |_, _| ())
    }

    /// Creates backup archive data from a list of indices. The provided callback runs as each
    /// recipe is added to the archive, reporting the number of paths being backed up (i.e., the
    /// total) and the path that was just backed up.
    ///
    /// Returns the bytes of a tar archive.
    ///
    /// Returns an [`Err`] if the indices are not inside the store, or if the paths cannot be read.
    pub fn tar_indices_with_progress(
        &self,
        indices: &[impl AsRef<Path>],
        on_progress: impl Fn(usize, &Path),
    ) -> Result<Vec<u8>, Error> {
        let existing: HashSet<_> = self.pick_indices().cloned().collect();
        let (selected, non_existent): (Vec<_>, Vec<_>) = indices
            .iter()
            .map(|p| p.as_ref())
            .partition(|&p| existing.contains(p));

        if !non_existent.is_empty() {
            let false_indices = non_existent
                .into_iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join(", ");

            return Err(Error::Serialisation {
                // TODO: i18n
                cause: format!(
                    "attempted to serialise non-existent store indices: {}",
                    false_indices
                ),
                context: Context::Backup,
            });
        }

        let selected: HashSet<_> = selected.into_iter().collect();
        let paths: Vec<_> = self
            .pick_all()
            .paths()
            .filter_map(|p| selected.contains(p.parent()?).then_some(p))
            .collect();

        let backup = StoreBackup::from_paths(&paths);
        backup.into_tar(on_progress)
    }

    // ---------------------------------------------------
    //  Backup Restoration (Import)
    // ---------------------------------------------------
    /// Installs a backup into the store from tar data.
    ///
    /// Returns [`Err`] if the archive is corrupt or the data can't be written to disk.
    pub fn install_tar(&mut self, tar_bytes: &[u8]) -> Result<(), Error> {
        self.install_tar_with_progress(tar_bytes, |_, _| ())
    }

    /// Installs a backup into the store from tar data, calling the provided callback with the total
    /// number of entries to be unpacked and the most recently unpacked path.
    ///
    /// Returns [`Err`] if the archive is corrupt or the data can't be written to disk.
    pub fn install_tar_with_progress(
        &mut self,
        tar_bytes: &[u8],
        on_progress: impl Fn(usize, &Path),
    ) -> Result<(), Error> {
        let mut archive = tar::Archive::new(tar_bytes);
        let entries = archive
            .entries()
            .expect("infallible on newly constructed Archive object");

        let mut pseudo_paths = Vec::new();
        let mut contents = Vec::new();
        let mut manifest: Option<HashMap<u32, PathBuf>> = None;

        for entry in entries {
            let mut entry = entry.map_err(|e| Error::Deserialisation {
                cause: format!("entry: {e}"),
                context: Context::Backup,
            })?;

            let pseudo_path = entry
                .path()
                .map_err(|e| Error::Deserialisation {
                    cause: format!("invalid path in archive: {e}"),
                    context: Context::Backup,
                })?
                .to_path_buf();

            let mut content_bytes = Vec::new();
            entry
                .read_to_end(&mut content_bytes)
                .expect("read on Vec<u8> is infallible.");

            if pseudo_path == Path::new(MANIFEST_FILE) {
                manifest = Some(serde_json::from_slice(&content_bytes).map_err(|e| {
                    Error::Deserialisation {
                        cause: e.to_string(),
                        context: Context::Backup,
                    }
                })?);
                continue;
            }

            pseudo_paths.push(pseudo_path);
            contents.push(content_bytes);
        }

        let Some(manifest) = manifest else {
            return Err(Error::Deserialisation {
                cause: "no 'mk::manifest.json' in backup".into(),
                context: Context::Backup,
            });
        };

        let real_paths = StoreBackupOld {
            manifest,
            paths: pseudo_paths,
        }
        .to_real_paths()
        .ok_or_else(|| Error::Deserialisation {
            cause: "one or more invalid paths in backup".into(),
            context: Context::Backup,
        })?;

        let targets: Vec<_> = real_paths.into_iter().zip(contents).collect();
        self.install_backup_with_progress(&targets, on_progress)
    }

    /// Installs each recipe and its data, calling the provided callback with the total
    /// number of entries to be unpacked and the most recently unpacked path.
    ///
    /// Returns an [`Err`] if a path is not absolute, or if the user doesn't have permission to
    /// write the provided files.
    pub fn install_backup_with_progress(
        &mut self,
        targets: &[(PathBuf, Vec<u8>)],
        on_progress: impl Fn(usize, &Path),
    ) -> Result<(), Error> {
        let existing_indices: HashSet<_> = self.indices.iter().cloned().collect();

        let target_len = targets.len();
        for (target, content) in targets {
            // Get the target index.
            let index = target.parent().ok_or_else(|| Error::Deserialisation {
                // TODO: i18n
                cause: format!("attempted to write orphaned recipe: {}", target.display()),
                context: Context::Backup,
            })?;

            if !existing_indices.contains(index) {
                self.push_index(index);
            }

            // Ensure the index exists.
            fs::create_dir_all(index, Context::Backup)?;

            // Write the recipe.
            fs::write(target, content, Context::Backup)?;

            on_progress(target_len, target);
        }

        self.synchronise()
    }
}

#[derive(Debug)]
pub struct StoreBackup {
    pub manifest: HashMap<u32, PathBuf>,
    pub entries: Vec<BackupEntry>,
}

impl StoreBackup {
    pub fn from_tar(bytes: &[u8], on_progress: impl Fn(usize, &Path)) -> Result<Self, Error> {
        todo!()
    }

    /// Create a backup representation from a list of paths.
    ///
    /// ## Input Paths
    /// These paths should correspond to ones that actually exist on the file system, and they must
    /// have at least one parent to avoid unspecified behaviour. The paths **should** be absolute by
    /// convention, but this is not enforced here for simplicity.
    ///
    /// Paths without parents get mapped to ID zero. The handling of such entries is unspecified,
    /// and will lead to confusing or undesired behaviour.
    ///
    /// ## Output
    /// The entries created in this method do **not** read the contents of the source.
    /// ```
    /// use mkdev::store::StoreBackup;
    /// // These files are never read, only used to calculate what _should_ be read.
    /// let backup = StoreBackup::from_paths(&["/etc/a.toml", "/etc/b.toml"]);
    ///
    /// assert!(backup.entries.iter().all(|e| e.contents.is_empty()));
    /// ```
    pub fn from_paths(paths: &[impl AsRef<Path>]) -> Self {
        let mut dir_manifest: HashMap<PathBuf, u32> = HashMap::new();
        let mut entries = Vec::new();
        let mut curr_idx = 1u32;

        for path in paths.iter().map(AsRef::as_ref) {
            let dir = path
                .parent()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("0"));

            if !dir_manifest.contains_key(&dir) {
                dir_manifest.insert(dir.clone(), curr_idx);
                curr_idx += 1;
            }

            let index = dir_manifest[&dir];
            let Some(name) = path.file_name().map(Into::into) else {
                warning!("skipping empty path");
                continue;
            };
            let source = path.to_path_buf();

            let entry = BackupEntry {
                index,
                name,
                source,
                contents: Vec::new(),
            };

            entries.push(entry);
        }

        let manifest = dir_manifest.into_iter().map(|(k, v)| (v, k)).collect();

        Self { manifest, entries }
    }

    /// Reads the source of all entries, ensuring that their contents are loaded into memory.
    pub fn read_entries(&mut self) -> Result<(), Error> {
        self.entries.iter_mut().try_for_each(|e| {
            let contents = fs::read(&e.source, Context::Backup)?;
            e.contents = contents;
            Ok(())
        })
    }

    /// Serialise the manifest to json.
    fn to_manifest_json(&self) -> Result<Vec<u8>, Error> {
        serde_json::to_vec(&self.manifest).map_err(|e| Error::Serialisation {
            cause: e.to_string(),
            context: Context::Backup,
        })
    }

    /// Converts the backup into a tar file returned as bytes.
    ///
    /// Returns an error if any of the backup source files cannot be read.
    pub fn into_tar(self, on_progress: impl Fn(usize, &Path)) -> Result<Vec<u8>, Error> {
        let mut archive = tar::Builder::new(Vec::new());

        // Serialise the manifest for the pseudo-parents as json, and write that data into the
        // tarball.
        let backup_manifest = self.to_manifest_json()?;
        let mut header = tar::Header::new_gnu();
        header.set_size(backup_manifest.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive
            .append_data(&mut header, MANIFEST_FILE, backup_manifest.as_slice())
            .expect("Write on `Vec<u8>` is infallible");

        // Append each file to the tarball.
        let backup_len = self.entries.len();
        for entry in self.entries {
            let tar_path = PathBuf::from(entry.index.to_string()).join(&entry.name);

            archive
                .append_path_with_name(&entry.source, &tar_path)
                .inspect_err(|e| eprintln!("{e}"))
                .map_err(|_| Error::FsDenied {
                    which: entry.source.clone(),
                    context: Context::Backup,
                })?;

            on_progress(backup_len, &entry.source);
        }

        let tar_bytes = archive
            .into_inner()
            .expect("Write on `Vec<u8>` is infallible");

        Ok(tar_bytes)
    }
}

#[derive(Debug)]
pub struct BackupEntry {
    /// The numerical parent ID used in the pseudo path.
    pub index: u32,
    /// The base name of the pseudo path.
    pub name: PathBuf,
    /// The real path to the source file.
    pub source: PathBuf,
    /// The contents of the file.
    /// NOTE: This may be empty, particularly during export.
    pub contents: Vec<u8>,
}

/// A tar friendly representation of one or more store indices.
#[derive(Debug)]
struct StoreBackupOld {
    /// Maps index placeholders to their absolute path.
    pub manifest: HashMap<u32, PathBuf>,
    /// Pseudo-absolute paths to recipes.
    pub paths: Vec<PathBuf>,
}

impl StoreBackupOld {
    /// Unpack the backup into a list of real paths.
    pub fn to_real_paths(&self) -> Option<Vec<PathBuf>> {
        self.paths.iter().map(|p| self.real_path(p)).collect()
    }

    /// Resolve a backup entry to its original filesystem.
    ///
    /// Backup entries are stored in the tar with fake parents directories, in a form like
    /// `1/my_recipe.toml`. This decodes the parent into something real like
    /// `/home/user/.local/share/mkdev/my_recipe.toml`.
    ///
    /// This function returns for `None` in the following scenarios, which are all indicative of a
    /// corrupt backup:
    /// 1. The provided path has no parent directory in the tarball
    /// 2. The provided parent directory can't be parsed as a [`u32`]
    /// 3. The provided parent directory isn't in the manifest
    /// 4. The provided path has no file name component
    pub fn real_path(&self, path: &Path) -> Option<PathBuf> {
        let parent_id = path.parent()?.to_str()?.parse::<u32>().ok()?;
        let real_parent = self.manifest.get(&parent_id)?.clone();

        path.file_name().map(|f| real_parent.join(f))
    }
}
