# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- **Word-aware keyword search.** `search` previously matched query keywords as
  arbitrary substrings of an entry's text, so a query for `cat` incorrectly
  matched words like `category` and `cathedral`. Matching is now performed
  against whole, lowercased word tokens, and punctuation is ignored. This is the
  behavior implied by the crate's "keyword-indexed" description.
- Duplicate keywords in a query are now collapsed before scoring, so repeating a
  word (e.g. `"rust rust"`) no longer deflates an entry's score.
- `search` no longer relies on `partial_cmp(...).unwrap()` when sorting scores,
  avoiding a potential panic on non-comparable values.

### Added

- `KnowledgeBase::contains`, `KnowledgeBase::clear`, and
  `KnowledgeBase::entries` helper methods.
- A public `tokenize` function for splitting text into lowercased word tokens.
- Comprehensive doc comments on all public items, a runnable `examples/basic.rs`,
  and an expanded README with installation, usage, and API documentation.
- GitHub Actions CI running `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo build`, and `cargo test`.
- Additional unit tests, including regression tests for the search bug fix.
- `Entry` now derives `PartialEq` and `Eq`.
