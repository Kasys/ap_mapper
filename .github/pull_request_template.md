## Summary

Describe the change and its intended behavior.

## Implementation and verification

- [ ] The change is focused and contains no unrelated modifications.
- [ ] Relevant tests were added or updated.
- [ ] `cargo fmt --check` passes.
- [ ] `cargo check` passes.
- [ ] `cargo test --locked` passes.
- [ ] Rust documentation was built with `cargo doc --no-deps` when Rustdoc changed.
- [ ] The required GitHub Actions checks pass.

## Documentation review

- [ ] I reviewed all existing files under `docs/` for information affected by this change.
- [ ] I updated every affected document and left unrelated documents untouched.
- [ ] I updated Rustdoc for changed Rust contracts, invariants, and behavior.
- [ ] I regenerated `docs/backend/openapi.json` when the HTTP contract changed.
- [ ] I updated the API design, implementation roadmap, source reference, and test documentation where applicable.
- [ ] I removed or revised obsolete plans, examples, links, and contradictory statements.
- [ ] Documentation now matches the implementation and tests.
