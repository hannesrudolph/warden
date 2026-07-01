//! warden-ann — real sub-linear HNSW index.  The memory-cluster SUBSTRATE.
//!
//! PORT FROM: coder/hnsw  (pure-Go ~1,090 LOC, CC0 — the Go-native ANN substrate)
//!   - graph.go:82-165    layerNode.search: ef-bounded SEARCH-LAYER w/ correct early termination
//!   - graph.go:348       Graph.Add + randomLevel elevator descent
//!   - graph.go:194-202   layerNode.isolate: delete = unlink + replenish neighbors
//!   - graph.go:504,540   Graph.Delete / Graph.Lookup
//!   - distance.go:22-43  distance-func-BY-NAME registry (closures survive serialization)
//!   - encode.go:133,205  Export/Import: crash-safe single-file binary persist
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §hnsw): the memory cluster markets "ANN"
//! but rides sqlite-vec vec0 — an O(n) flat scan in `MATCH...k=N` clothing. This is the cure.
//! FOOTGUNS TO FIX IN THE PORT (grep-verified in the Go, both real):
//!   1. NOT concurrency-safe — zero locking (graph.go mutates maps in-place). Add &mut / a lock.
//!   2. import trusts wire-supplied lengths -> unbounded alloc/OOM on a hostile file
//!      (encode.go:54 `make([]float32, ln)`, encode.go:229 `make([]K, nNeighbors)`). Bound it.
#![allow(dead_code, unused)]

use warden_core::Result;

/// Node key. Go uses `cmp.Ordered K`; the memory cluster keys facts by u64 (warden-memory Fact.id).
pub type Id = u64;
/// Distance-func-by-NAME (distance.go:22-43) — the name persists so a decoded graph re-binds its fn.
pub type DistanceName = &'static str;

/// The primary substrate. Replaces warden-memory's O(n) sqlite-vec similarity step.
pub struct HnswIndex {
    // layers: Vec<Layer> (graph.go layers []*layer[K]); m, ml, ef_search params (graph.go:246-257);
    // distance bound by name (distance.go registry); dims asserted on first add (graph.go assertDims).
    // FOOTGUN #1: guard mutation behind a lock — Go ships none.
}

impl HnswIndex {
    /// graph.go:269 NewGraph — m (default 16), ml (0.25), ef_search (20), distance-by-name.
    pub fn new(m: usize, ef_search: usize, distance: DistanceName) -> Self {
        todo!("port NewGraph defaults + bind DistanceName from the registry (distance.go:22)")
    }

    /// graph.go:348 Add — roll randomLevel, grow layers, elevator-descend + splice neighbors.
    /// PORT NOTE: takes &mut self (FOOTGUN #1 fix — the Go races on concurrent Add).
    pub fn add(&mut self, id: Id, vec: Vec<f32>) -> Result<()> {
        todo!("port Graph.Add: assertDims, randomLevel elevator, addNeighbor prune to m")
    }

    /// graph.go:82-165 + 452 — ef-bounded SEARCH-LAYER, return k nearest (id, distance), sorted.
    pub fn search(&self, q: &[f32], k: usize) -> Vec<(Id, f32)> {
        todo!("port layerNode.search: ef>=k budget, early-terminate on result.max, take k")
    }

    /// graph.go:504 Delete — unlink from every layer + isolate/replenish (graph.go:194-202).
    pub fn delete(&mut self, id: Id) -> bool {
        todo!("port Graph.Delete: drop from each layer, isolate() then replenish neighbors")
    }

    /// graph.go:540 Lookup — fetch a stored vector from layer 0.
    pub fn lookup(&self, id: Id) -> Option<&[f32]> {
        todo!("port Graph.Lookup on layer[0].nodes")
    }

    /// encode.go:133 Export — crash-safe single-file binary snapshot (params + name + layers).
    pub fn persist(&self, w: &mut dyn std::io::Write) -> Result<()> {
        todo!("port Export: version, m/ml/ef, distance NAME, then layers+nodes+neighbors")
    }

    /// encode.go:205 Import — FOOTGUN #2 fix: bound every wire-supplied length before alloc.
    pub fn load(r: &mut dyn std::io::Read, max_dims: usize) -> Result<Self> {
        todo!("port Import BUT reject ln > max_dims / nNeighbors > m BEFORE make() — no OOM")
    }
}
