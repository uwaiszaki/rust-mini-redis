use bytes::Bytes;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use super::StorageError;
use chrono::{Utc, Duration};

// pub trait Db {
    // fn get(&self, key: &[u8]) -> Result<Option<Bytes>, StorageError>;

    // fn set(&mut self, key: &[u8], value: &[u8], ttl: u64);

    // fn del(&mut self, key: &[u8]);
// }

struct HashValue(Bytes, Option<i64>);

#[derive(Clone)]
pub struct Db {
    store: Arc<RwLock<HashMap<Bytes, HashValue>>>
}

impl Db {
    pub fn new() -> Self {
        Db {
            store: Arc::new(RwLock::new(HashMap::new()))
        }
    }

    pub async fn get(&self, key: &[u8]) -> Result<Option<Bytes>, StorageError> {
        let store = self.store.read().await;
        let Some(value) = store.get(key) else {
            return Ok(None);
        };

        if let Some(expires_at) = value.1 {
            if expires_at < Utc::now().timestamp() {
                drop(store);
                self.del(key).await;
                return Ok(None);
            }
        }

        Ok(Some(value.0.clone()))
    }

    pub async fn set(&self, key: &[u8], value: &Bytes, ttl: Option<i64>) {
        let mut store = self.store.write().await;
        let expires_at = ttl.map(|seconds| (Utc::now() + Duration::seconds(seconds)).timestamp());
        store.insert(
            Bytes::copy_from_slice(key),
            HashValue(value.clone(), expires_at)
        );
    }

    pub async fn del(&self, key: &[u8]) {
        let mut store = self.store.write().await;
        store.remove(key);
    }
}


