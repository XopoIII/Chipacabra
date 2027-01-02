//! One quarantine cleanup operation and its manifest writer.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{Item, MAX_AGE, MAX_BYTES, Manifest, move_path, prune_in, root};
use crate::state::now_unix;

/// A single cleanup operation writing into the quarantine store.
#[derive(Debug)]
pub struct Session {
    root: PathBuf,
    manifest: Manifest,
    counter: usize,
    finished: bool,
}

impl Session {
    /// Starts a quarantine operation under the default root.
    ///
    /// # Errors
    /// Returns the I/O error when the operation directory cannot be created.
    pub fn new(label: &str) -> std::io::Result<Self> {
        Self::new_in(&root(), label)
    }

    /// Starts a quarantine operation under an explicit root.
    ///
    /// # Errors
    /// Returns the I/O error when the operation directory cannot be created.
    pub fn new_in(root: &Path, label: &str) -> std::io::Result<Self> {
        prune_in(root, MAX_AGE, MAX_BYTES);
        let id = format!(
            "{}-{}",
            now_unix(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.subsec_nanos())
        );
        let root = root.to_path_buf();
        let dir = root.join(&id);
        std::fs::create_dir_all(&dir)?;
        Ok(Self {
            root,
            manifest: Manifest {
                id,
                created_at: now_unix(),
                label: label.to_owned(),
                items: Vec::new(),
            },
            counter: 0,
            finished: false,
        })
    }

    /// Moves a file or directory into quarantine.
    ///
    /// # Errors
    /// Returns an I/O error when neither rename nor copy-and-remove works.
    /// The original remains in place on error.
    pub fn quarantine_path(&mut self, path: &Path) -> std::io::Result<()> {
        let stored = format!("file-{}", self.counter);
        self.counter += 1;
        let destination = self.root.join(&self.manifest.id).join(&stored);
        move_path(path, &destination)?;
        self.manifest.items.push(Item::File {
            original: path.to_path_buf(),
            stored,
        });
        Ok(())
    }

    /// Path where a registry key should be exported before deletion, and the
    /// stored name to pass to [`Session::record_registry`].
    pub fn registry_export_path(&mut self) -> (PathBuf, String) {
        let stored = format!("registry-{}.reg", self.counter);
        self.counter += 1;
        let path = self.root.join(&self.manifest.id).join(&stored);
        (path, stored)
    }

    /// Records a successful registry export after it was written to disk.
    pub fn record_registry(&mut self, key: &str, stored: String) {
        self.manifest.items.push(Item::Registry {
            key: key.to_owned(),
            stored,
        });
    }

    /// Reserves a stored file name inside this operation and returns the
    /// destination path plus the stored name for [`Session::record_file`].
    pub fn file_path_for(&mut self, _original: &Path) -> (PathBuf, String) {
        let stored = format!("file-{}", self.counter);
        self.counter += 1;
        let destination = self.root.join(&self.manifest.id).join(&stored);
        (destination, stored)
    }

    /// Records a file backed up by a helper after it was written to the path
    /// returned by [`Session::file_path_for`].
    pub fn record_file(&mut self, original: &Path, stored: String) {
        self.manifest.items.push(Item::File {
            original: original.to_path_buf(),
            stored,
        });
    }

    /// Reserves a stored XML file path for a Windows scheduled task backup.
    pub fn scheduled_task_export_path(&mut self) -> (PathBuf, String) {
        let stored = format!("task-{}.xml", self.counter);
        self.counter += 1;
        let path = self.root.join(&self.manifest.id).join(&stored);
        (path, stored)
    }

    /// Records a Windows scheduled task XML export for [`super::undo`].
    pub fn record_scheduled_task(&mut self, name: &str, stored: String) {
        self.manifest.items.push(Item::ScheduledTask {
            name: name.to_owned(),
            stored,
        });
    }

    /// Finishes the operation and returns its id, or `None` when nothing was
    /// quarantined (the empty directory is removed).
    ///
    /// # Errors
    /// Returns the I/O error when the manifest cannot be written.
    pub fn finish(mut self) -> std::io::Result<Option<String>> {
        self.finished = true;
        let dir = self.root.join(&self.manifest.id);
        if self.manifest.items.is_empty() {
            let _ = std::fs::remove_dir_all(&dir);
            return Ok(None);
        }
        let bytes = serde_json::to_vec_pretty(&self.manifest).map_err(std::io::Error::other)?;
        std::fs::write(dir.join("manifest.json"), bytes)?;
        Ok(Some(self.manifest.id.clone()))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.finished && self.manifest.items.is_empty() {
            let dir = self.root.join(&self.manifest.id);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn dropping_unfinished_empty_session_removes_directory() {
        let root = std::env::temp_dir().join(format!(
            "chipacabra-quarantine-drop-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        {
            let _session = Session::new_in(&root, "cancelled-op").expect("session creates dir");
            let count = std::fs::read_dir(&root).expect("read root").count();
            assert_eq!(count, 1);
        }
        let count_after = std::fs::read_dir(&root).expect("read root").count();
        assert_eq!(count_after, 0);
        let _ = std::fs::remove_dir_all(&root);
    }
}
