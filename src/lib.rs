//! A minimal in-memory vector store.

use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    ZeroDimension,
    DimensionMismatch { expected: usize, actual: usize },
    NonFiniteValue,
    DuplicateId,
}

#[derive(Debug)]
pub struct VectorStore {
    dimension: usize,
    vectors: HashMap<String, Vec<f32>>,
}

impl VectorStore {
    pub fn new(dimension: usize) -> Result<Self, StoreError> {
        if dimension == 0 {
            return Err(StoreError::ZeroDimension);
        }
        Ok(Self {
            dimension,
            vectors: HashMap::new(),
        })
    }

    pub fn insert(&mut self, id: impl Into<String>, vector: Vec<f32>) -> Result<(), StoreError> {
        if vector.len() != self.dimension {
            return Err(StoreError::DimensionMismatch {
                expected: self.dimension,
                actual: vector.len(),
            });
        }
        if vector.iter().any(|value| !value.is_finite()) {
            return Err(StoreError::NonFiniteValue);
        }
        let id = id.into();
        if self.vectors.contains_key(&id) {
            return Err(StoreError::DuplicateId);
        }
        self.vectors.insert(id, vector);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&[f32]> {
        self.vectors.get(id).map(Vec::as_slice)
    }

    pub fn delete(&mut self, id: &str) -> Option<Vec<f32>> {
        self.vectors.remove(id)
    }

    pub fn len(&self) -> usize {
        self.vectors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.vectors.is_empty()
    }
}
