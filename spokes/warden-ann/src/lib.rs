//! HNSW index interface.
//!
//! The original scaffold exposed panic-only methods and a `new() -> Self`
//! signature that could not report invalid parameters. Until the port exists,
//! every operation returns an explicit unavailable error.

use warden_core::{Error, Result};

pub type Id = u64;
pub type DistanceName = String;

pub struct HnswIndex {
    _private: (),
}

impl HnswIndex {
    pub fn new(m: usize, ef_search: usize, distance: DistanceName) -> Result<Self> {
        if m == 0 || ef_search == 0 || distance.trim().is_empty() {
            return Err(Error::InvalidInput(
                "HNSW m, ef_search, and distance name must be non-zero/non-empty".to_owned(),
            ));
        }
        Err(Error::NotImplemented("HNSW index construction"))
    }

    pub fn add(&mut self, _id: Id, _vector: Vec<f32>) -> Result<()> {
        Err(Error::NotImplemented("HNSW insertion"))
    }

    pub fn search(&self, _query: &[f32], _k: usize) -> Result<Vec<(Id, f32)>> {
        Err(Error::NotImplemented("HNSW search"))
    }

    pub fn delete(&mut self, _id: Id) -> Result<bool> {
        Err(Error::NotImplemented("HNSW deletion"))
    }

    pub fn lookup(&self, _id: Id) -> Result<Option<&[f32]>> {
        Err(Error::NotImplemented("HNSW lookup"))
    }

    pub fn persist(&self, _writer: &mut dyn std::io::Write) -> Result<()> {
        Err(Error::NotImplemented("HNSW snapshot export"))
    }

    pub fn load(_reader: &mut dyn std::io::Read, max_dims: usize) -> Result<Self> {
        if max_dims == 0 {
            return Err(Error::InvalidInput(
                "maximum vector dimensions must be non-zero".to_owned(),
            ));
        }
        Err(Error::NotImplemented("bounded HNSW snapshot import"))
    }
}
