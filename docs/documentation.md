# Rust Documentation Guidelines

This document defines how documentation is written and maintained in the AP Mapper Rust codebase.

The goal is to make the code understandable through its documented responsibilities and contracts without requiring readers to inspect every implementation detail. Documentation should explain **what a component does, why it exists, and what callers can rely on**. It should not narrate code that is already self-explanatory.

## 1. Sources of Documentation

Use the documentation mechanism that matches the information being described.

### Rustdoc

Document Rust code directly in the source files with Rust documentation comments:

- `///` documents the item that follows it, such as a function, type, field, or module declaration.
- `//!` documents the enclosing module or crate.

Documentation must be written directly in these comments. Do not load documentation from external Markdown files with `include_str!` or similar indirection.

Rustdoc is the source of truth for:

- The responsibilities of modules, types, and functions.
- Contracts and behavior of Rust functions.
- Invariants, constraints, and relationships represented by Rust types.
- Important implementation-level behavior, side effects, and error conditions.
- Internal domain concepts that are useful when working with the code.

### Utoipa and OpenAPI

Use Utoipa attributes on API handlers and schemas to describe the externally visible HTTP contract.

The OpenAPI specification is the source of truth for:

- HTTP paths and methods.
- Request and response schemas.
- Parameters and their constraints.
- HTTP status codes and response formats.
- Errors exposed by the API.

Keep Rustdoc and OpenAPI complementary. Rustdoc may explain why a handler performs an operation or what persistence behavior it relies on. Utoipa documents what an HTTP client sends and receives. Avoid maintaining two competing descriptions of the same API contract.

### General project documentation

Keep documentation in `docs/` when it describes information that is not naturally attached to a Rust item, such as:

- Development and contribution workflows.
- Setup, deployment, and operational instructions.
- Testing infrastructure and project-wide testing conventions.
- High-level design decisions spanning multiple modules.
- Project status, plans, or implementation progress.

Do not use external Markdown files as the backing content for Rustdoc.

## 2. General Principles

- **Document contracts, not obvious implementation steps.** Explain behavior a caller or maintainer needs to understand, not each line of code.
- **Describe actual behavior.** Documentation must match the current implementation, including limitations and edge cases.
- **Explain what and why.** Prefer responsibilities, domain meaning, constraints, and rationale over low-level narration.
- **Be concise but complete.** Cover relevant behavior without repeating the same explanation at multiple levels.
- **Avoid duplication.** Put broad concepts in module documentation and item-specific details on the relevant item.
- **Keep documentation close to the code.** Update the relevant comments whenever behavior or a contract changes.
- **Do not document trivial details merely to increase coverage.** Documentation should add information that is useful to a reader.

Write documentation in English, in the present tense, using clear and direct language.

## 3. Module Documentation

Use `//!` comments at the beginning of a module file to explain the module as a whole.

Module documentation should describe, where relevant:

- The module's responsibility and scope.
- The main concepts or resources it manages.
- How it relates to neighboring modules.
- Important invariants or architectural decisions that apply across the module.
- Useful entry points for understanding or using the module.

Keep module documentation at the conceptual level. Do not reproduce a list of every function or type; those items should document their own responsibilities.

For the crate root, provide a useful overview of the application and its major components. Link to important modules and concepts with Rustdoc intra-doc links where appropriate.

## 4. Type and Field Documentation

Use `///` comments to explain the purpose and semantics of structs, enums, traits, type aliases, and other meaningful types.

Type documentation should cover relevant points such as:

- What the type represents and what it is used for.
- Important invariants or valid states.
- How it relates to other domain types.
- Ownership or lifecycle expectations that are not apparent from the type signature.
- Non-obvious serialization or persistence semantics, where relevant.

Document individual fields when their meaning, units, optionality, or constraints are not self-evident. This is especially important for fields where `Option` has domain-specific meaning, or where multiple fields together represent one invariant.

For enums, document the overall meaning of the enum and add variant documentation when a variant's meaning is not obvious from its name.

Do not restate a field's name as its documentation. Explain what the field means to a caller or maintainer.

## 5. Function and Method Documentation

Start function documentation with a concise summary sentence describing the function's behavior. Add further paragraphs when callers need more context.

Document relevant details such as:

- Preconditions and accepted inputs.
- Observable behavior and important edge cases.
- Side effects, including database or filesystem changes.
- Relationship changes or other domain consequences.
- Important ordering, transaction, or consistency guarantees.
- Error conditions that callers need to understand.

Use standard Rustdoc sections when they add useful information:

- `# Examples` — include a practical example when it makes the function easier to understand or use.
- `# Errors` — describe the conditions under which the function returns an error and what those errors mean.
- `# Panics` — document conditions that can cause a panic, if any.
- `# Safety` — document the safety requirements of an `unsafe` function.

Do not add empty or irrelevant sections. Do not mechanically add an example to every public function. Include examples when they demonstrate meaningful usage, clarify a non-obvious contract, or prevent common mistakes.

For functions with simple, self-explanatory behavior, a concise summary may be sufficient.

### Private functions

Document private functions when they implement meaningful business logic, enforce important invariants, coordinate multiple operations, or have non-obvious behavior that a maintainer needs to understand.

Do not require documentation for trivial helpers, straightforward conversions, or code whose behavior is already clear from its name and implementation. Use ordinary `//` comments for local implementation rationale when that rationale does not belong in the function's public contract.

## 6. Documentation Style

### Summary sentence

The first sentence should stand on its own as a concise summary. Rustdoc uses it in generated item summaries, so put the most important information first.

Prefer:

```rust
/// Assigns a BSSID to an access point.
```

Avoid vague openings such as:

```rust
/// This function is used for assigning BSSIDs.
```

### Markdown and code formatting

Rustdoc supports Markdown. Use it to structure longer explanations.

- Use backticks for Rust identifiers, types, functions, fields, paths, commands, and literal values.
- Use fenced code blocks for multi-line examples.
- Use headings only when they improve navigation.
- Use lists for distinct conditions, guarantees, or steps.
- Keep paragraphs focused on one subject.

### Cross-references

Use Rustdoc intra-doc links when referring to related Rust items. This makes relationships navigable in generated documentation and helps keep names consistent.

For example:

```rust
/// Uses [`AppState`] to access shared application state.
/// See [`ApiError`] for the handler error representation.
```

Prefer links to plain code formatting when the referenced item exists in the crate and the link is useful to the reader.

### Comments versus documentation

Use documentation comments (`///` and `//!`) for information that belongs in generated Rust documentation.

Use ordinary comments (`//`) for local implementation notes, explanations of non-obvious code, or temporary context that is not part of an item's documentation.

Do not turn every implementation comment into Rustdoc.

## 7. Examples and Doctests

Examples are valuable when they clarify usage, demonstrate a non-obvious contract, or show how multiple types work together. They are optional when the API is self-explanatory or a useful example would add little value.

Rustdoc code examples are compiled as doctests by `cargo test`. Write examples so they compile in the documented context. Use `?` rather than unwrapping fallible operations when that better represents normal Rust usage. If an example is illustrative rather than directly executable, mark it appropriately and explain any omitted context.

Prefer small, focused examples over large blocks that reproduce application setup.

## 8. Keeping Documentation Accurate

Treat documentation changes as part of implementation changes. Documentation review is required for every feature, fix, and refactor that changes behavior, structure, conventions, or project decisions. Do not defer it to a later cleanup task.

When changing a module, type, function, endpoint, database behavior, or workflow:

1. Check whether the existing Rustdoc still describes the actual code and its behavior.
2. Update Rustdoc when responsibilities, contracts, invariants, constraints, side effects, or error conditions change.
3. Update Utoipa declarations and regenerate `docs/openapi.json` when the externally visible HTTP contract changes.
4. Update `api.md` when domain behavior or API design principles change.
5. Update `api_implementation.md` when implementation status or the recommended implementation order changes.
6. Update `api_types.md` when source locations, shared types, routing, or handler conventions change.
7. Update `tests.md` when test infrastructure, testing conventions, or the documented test coverage changes.
8. Update other project documents when the information they describe changes. Remove completed plans, obsolete instructions, and contradictory statements instead of leaving them behind.

Review every existing document in `docs/` when completing a feature. This is a completeness check, not a requirement to edit every file. Change only documents whose content is affected, and leave unrelated documentation untouched.

Do not copy the full OpenAPI contract into Rustdoc or general Markdown documentation. Link to the relevant source of truth instead. When two documents describe the same subject, make their roles clear and avoid maintaining duplicate inventories or conflicting rules.

## 9. Feature Completion and Merge Readiness

A feature is not ready for review or merge until its implementation, tests, and relevant documentation describe the same behavior.

Use this checklist before marking a feature branch complete:

- [ ] Review all files under `docs/` for information affected by the change.
- [ ] Update Rustdoc for changed Rust contracts and responsibilities.
- [ ] Update Utoipa declarations and regenerate `docs/openapi.json` if the HTTP contract changed.
- [ ] Update domain, architecture, source-reference, roadmap, and testing documents where their content changed.
- [ ] Remove or revise obsolete plans, completed tasks, outdated examples, and contradictory instructions.
- [ ] Check links and references to renamed, moved, or removed files and source items.
- [ ] Ensure documented behavior, error cases, and test coverage match the implementation.
- [ ] Run the relevant tests and documentation checks; report checks that could not be run.

Keep feature branches focused. Do not include unrelated edits or leave known documentation drift for the next feature. The [pull request template](../.github/pull_request_template.md) repeats this checklist at review time. The goal is for a merge into `master` to leave the main branch internally consistent and ready for the next change, without requiring a documentation-cleanup follow-up.

## 10. Validation

Check that Rust documentation builds and that examples remain valid.

Run:

```sh
cargo doc --no-deps
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo test
```

- `cargo doc --no-deps` builds the crate's documentation without generating documentation for dependencies.
- The `RUSTDOCFLAGS` command treats rustdoc warnings as errors.
- `cargo test` also runs Rustdoc examples as doctests.

Consider enabling the `missing_docs` lint for public items when the public API is ready for that level of enforcement. Do not use it as a reason to add meaningless comments, and do not require every private helper to have documentation.

## 11. Further Reading

These references provide the Rust documentation conventions used by this project:

- [The Rustdoc Book — How to write documentation](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)
- [Rust API Guidelines — Documentation](https://rust-lang.github.io/api-guidelines/documentation.html)
- [Rust Standard Library Developer Guide — How to write documentation](https://std-dev-guide.rust-lang.org/development/how-to-write-documentation.html)
- [Microsoft Pragmatic Rust Guidelines — Canonical docs](https://github.com/microsoft/rust-guidelines/blob/main/src/guidelines/docs/M-CANONICAL-DOCS.md)
