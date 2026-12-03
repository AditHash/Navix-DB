# Learning roadmap

This is a hobby project. Implement and understand each component before adding another.

- v0.1.0: In-memory vector storage, insert/get/delete, dimension validation and tests.
- v0.2.0: Dot product, Euclidean distance, cosine similarity and exact top-k search.
- v0.3.0: Binary file format, persistence and reload.
- v0.4.0: Metadata and filters.
- Later, only if interesting: approximate indexes (HNSW), write-ahead logs, crash recovery, concurrency, SIMD and benchmarks.

Use Rust's standard library initially. Do not replace the learning components with an existing database or ANN library. No service, UI, embedding models or Python bindings until the core works.

Use version-only branches for active development. Start each version from the preceding completed version. Do not publish or create releases without the maintainer's approval.
