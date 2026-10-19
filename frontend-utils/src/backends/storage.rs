use ruffle_core::backend::storage::StorageBackend;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::{Component, PathBuf};

pub struct DiskStorageBackend {
    shared_objects_path: PathBuf,
}

impl DiskStorageBackend {
    pub fn new(shared_objects_path: PathBuf) -> Self {
        // Create a base dir if one doesn't exist yet
        if !shared_objects_path.exists() {
            tracing::info!("Creating storage dir");
            if let Err(r) = fs::create_dir_all(&shared_objects_path) {
                tracing::warn!("Unable to create storage dir {}", r);
            }
        }

        DiskStorageBackend {
            shared_objects_path,
        }
    }

    fn get_shared_object_path(&self, name: &str) -> Option<PathBuf> {
        let parts = name.split("/").collect::<Vec<&str>>();
        let path = format!("{}/{}", parts.first().unwrap(), parts.last().unwrap());
        Some(self.shared_objects_path.join(path))
    }
}

impl StorageBackend for DiskStorageBackend {
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        let path = self.get_shared_object_path(name)?;
        match std::fs::read(path) {
            Ok(data) => Some(data),
            Err(e) => {
                tracing::warn!("Unable to read file \"{}\": {:?}", name, e);
                None
            }
        }
    }

    fn put(&mut self, name: &str, value: &[u8]) -> bool {
        let Some(path) = self.get_shared_object_path(name) else {
            return false;
        };
        if let Some(parent_dir) = path.parent()
            && !parent_dir.exists()
            && let Err(r) = fs::create_dir_all(parent_dir)
        {
            tracing::warn!("Unable to create storage dir {}", r);
            return false;
        }

        match File::create(path) {
            Ok(mut file) => {
                if let Err(r) = file.write_all(value) {
                    tracing::warn!("Unable to write file content {:?}", r);
                    false
                } else {
                    true
                }
            }
            Err(r) => {
                tracing::warn!("Unable to save file {:?}", r);
                false
            }
        }
    }

    fn remove_key(&mut self, name: &str) {
        let Some(path) = self.get_shared_object_path(name) else {
            return;
        };
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn backend() -> DiskStorageBackend {
        DiskStorageBackend {
            shared_objects_path: PathBuf::from("base"),
        }
    }

    #[test]
    fn shared_object_path_inside_directory() {
        assert_eq!(
            backend().get_shared_object_path("localhost/game.swf/so"),
            Some(PathBuf::from("base/localhost/game.swf/so.sol"))
        );
    }

    #[test]
    fn shared_object_path_outside_directory() {
        let backend = backend();
        assert_eq!(backend.get_shared_object_path("../so"), None);
        assert_eq!(backend.get_shared_object_path("localhost/../../so"), None);
        assert_eq!(backend.get_shared_object_path("/so"), None);
        assert_eq!(backend.get_shared_object_path("./so"), None);
        #[cfg(windows)]
        {
            assert_eq!(backend.get_shared_object_path("C:/so"), None);
            assert_eq!(backend.get_shared_object_path("C:so"), None);
            assert_eq!(
                backend.get_shared_object_path("\\\\server\\share\\so"),
                None
            );
        }
    }
}
