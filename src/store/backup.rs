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

use crate::error::{Error, ErrorContext};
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
                context: ErrorContext::Backup,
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
        let backup = StoreBackup::from_tar(tar_bytes)?;
        backup.install(on_progress, self)
    }
}

/// An in-memory representation of a backup.
///
/// Allows for importing and exporting.
#[derive(Debug)]
pub struct StoreBackup {
    /// The mapping of parent IDs to real fs paths.
    pub manifest: HashMap<u32, PathBuf>,
    /// The data stored for a single recipe in the backup.
    pub entries: Vec<BackupEntry>,
}

impl StoreBackup {
    /// Read a backup from a tar archive.
    pub fn from_tar(bytes: &[u8]) -> Result<Self, Error> {
        let mut archive = tar::Archive::new(bytes);
        let mut manifest: Option<HashMap<u32, PathBuf>> = None;
        let mut pending_entries = Vec::new();
        let manifest_path = Path::new(MANIFEST_FILE);

        for entry in archive
            .entries()
            .expect("infallible on newly constructed archive")
        {
            let (path, contents) = read_tar_entry(entry)?;

            if path == manifest_path {
                manifest = Some(serde_json::from_slice(&contents).map_err(|e| {
                    Error::Deserialisation {
                        cause: e.to_string(),
                        context: ErrorContext::Backup,
                    }
                })?);
            } else {
                pending_entries.push((path, contents));
            }
        }

        let manifest = manifest.ok_or_else(|| Error::Deserialisation {
            cause: format!("no '{MANIFEST_FILE}' in archive"),
            context: ErrorContext::Backup,
        })?;

        let entries = pending_entries
            .into_iter()
            .map(|(path, contents)| BackupEntry::resolved_from(path, contents, &manifest))
            .collect::<Result<Vec<_>, Error>>()?;

        Ok(Self { manifest, entries })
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
            e.contents = fs::read(&e.source, ErrorContext::Backup)?;
            Ok(())
        })
    }

    /// Serialise the manifest to json.
    fn to_manifest_json(&self) -> Result<Vec<u8>, Error> {
        serde_json::to_vec(&self.manifest).map_err(|e| Error::Serialisation {
            cause: e.to_string(),
            context: ErrorContext::Backup,
        })
    }

    /// Install all the entries in the backup using the given store.
    pub fn install(
        &self,
        on_progress: impl Fn(usize, &Path),
        store: &mut RecipeStore,
    ) -> Result<(), Error> {
        let existing_indices: HashSet<_> = store.pick_indices().cloned().collect();

        let target_len = self.entries.len();
        for entry in &self.entries {
            let dest = &entry.source;
            let content = &entry.contents;
            let index = &self.manifest[&entry.index];

            if !existing_indices.contains(index) {
                store.push_index(index);
            }

            // Ensure the index exists.
            fs::create_dir_all(index, ErrorContext::Backup)?;

            // Write the recipe.
            fs::write(dest, content, ErrorContext::Backup)?;

            on_progress(target_len, dest);
        }

        // TODO: This can probably be avoided if we give the store a way to subsume a file.
        store.synchronise()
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
                    context: ErrorContext::Backup,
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

impl BackupEntry {
    pub fn resolved_from(
        pseudo_path: PathBuf,
        contents: Vec<u8>,
        manifest: &HashMap<u32, PathBuf>,
    ) -> Result<Self, Error> {
        let Some(parent) = pseudo_path.parent() else {
            return Err(Error::Deserialisation {
                cause: format!(
                    "attempt to write orphaned recipe '{}'",
                    pseudo_path.display()
                ),
                context: ErrorContext::Backup,
            });
        };

        let index = parent //.
            .to_string_lossy()
            .parse::<u32>()
            .map_err(|e| Error::Deserialisation {
                cause: format!("could not parse parent index: {e}"),
                context: ErrorContext::Backup,
            })?;

        let name =
            pseudo_path
                .file_name()
                .map(PathBuf::from)
                .ok_or_else(|| Error::Deserialisation {
                    cause: "entry has no file name".to_string(),
                    context: ErrorContext::Backup,
                })?;

        let source = manifest
            .get(&index)
            .ok_or_else(|| Error::Deserialisation {
                cause: format!("no parent in manifest for id {index}"),
                context: ErrorContext::Backup,
            })?
            .join(&name);

        Ok(Self {
            index,
            name,
            source,
            contents,
        })
    }
}

/// Parses the path and file contents from a single entry in a tar archive.
fn read_tar_entry<'a, R>(
    entry: Result<tar::Entry<'a, R>, std::io::Error>,
) -> Result<(PathBuf, Vec<u8>), Error>
where
    R: std::io::Read + 'a,
{
    let mut entry = entry.map_err(|e| Error::Deserialisation {
        cause: format!("entry: {e}"),
        context: ErrorContext::Backup,
    })?;

    let path = match entry.path() {
        Ok(path) => path.into_owned(),
        Err(_) => {
            let path_string = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
            return Err(Error::NotUTF8 {
                which: PathBuf::from(path_string),
            });
        }
    };

    let mut contents = Vec::new();
    entry
        .read_to_end(&mut contents)
        .expect("read on in-memory archive data is infallible");

    Ok((path, contents))
}
