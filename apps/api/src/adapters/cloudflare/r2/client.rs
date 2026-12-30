use s3::{Bucket, Region, creds::Credentials};

use crate::config::storage::ObjectStoreConfig;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("object store unavailable")]
    Unavailable,

    #[error("object store misconfigured")]
    Misconfigured,
}

#[derive(Debug, Clone)]
pub struct ObjectStore {
    bucket: Box<Bucket>,
}

impl ObjectStore {
    pub fn new(config: &ObjectStoreConfig) -> Result<Self, StorageError> {
        let region = Region::Custom {
            region: config.region.clone(),
            endpoint: config.endpoint.clone(),
        };
        let credentials = Credentials::new(
            Some(&config.access_key_id),
            Some(&config.secret_access_key),
            None,
            None,
            None,
        )
        .map_err(|error| {
            tracing::warn!(%error, "object store credentials rejected");
            StorageError::Misconfigured
        })?;

        let bucket = Bucket::new(&config.bucket, region, credentials)
            .map_err(|error| {
                tracing::warn!(%error, "object store bucket setup failed");
                StorageError::Misconfigured
            })?
            .with_path_style();

        Ok(Self { bucket })
    }

    pub async fn get_object(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        let response = self.bucket.get_object(key).await.map_err(|error| {
            tracing::warn!(%error, key, "object store download failed");
            StorageError::Unavailable
        })?;
        Ok(response.to_vec())
    }

    pub async fn put_object(
        &self,
        key: &str,
        bytes: &[u8],
        content_type: &str,
    ) -> Result<(), StorageError> {
        self.bucket
            .put_object_with_content_type(key, bytes, content_type)
            .await
            .map_err(|error| {
                tracing::warn!(%error, key, "object store upload failed");
                StorageError::Unavailable
            })?;
        Ok(())
    }
}
