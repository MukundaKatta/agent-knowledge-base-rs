# agent-knowledge-base

[![CI](https://github.com/MukundaKatta/agent-knowledge-base-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/agent-knowledge-base-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/agent-knowledge-base.svg)](https://crates.io/crates/agent-knowledge-base)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](#license)

A tiny, dependency-free, keyword-indexed knowledge base for LLM agents.

`agent-knowledge-base` lets an agent stash small text snippets under string ids,
optionally tag them, and retrieve them later with a simple, deterministic
keyword scorer. It has **no dependencies**, compiles in a fraction of a second,
and is a good fit for lightweight retrieval-augmented context where pulling in a
full vector database would be overkill.

## Features

- In-memory store keyed by a unique string id.
- **Word-aware** keyword search: a query for `cat` matches the word `cat`, not
  `category` (it tokenizes on word boundaries rather than doing substring
  matching).
- Case-insensitive matching that ignores punctuation.
- Deterministic ranking: results are sorted by match score, with ties broken by
  id so output is stable across runs.
- Optional tags with categorical lookup via `by_tag`.
- Zero external dependencies.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-knowledge-base = "0.1"
```

or with cargo:

```sh
cargo add agent-knowledge-base
```

## Usage

```rust
use agent_knowledge_base::KnowledgeBase;

fn main() {
    let mut kb = KnowledgeBase::new();

    // Add entries by id.
    kb.add("rust_overview", "Rust is a systems language focused on safety and performance.");
    kb.add("python_overview", "Python is a high-level interpreted language.");

    // Add an entry with tags for categorical lookup.
    kb.add_tagged(
        "go_overview",
        "Go is a compiled language with built-in concurrency.",
        &["language", "compiled"],
    );

    // Keyword search returns (id, text, score) tuples sorted by score desc.
    for (id, text, score) in kb.search("rust safety") {
        println!("{score:.2}  {id}: {text}");
    }

    // Look up entries by tag.
    for entry in kb.by_tag("compiled") {
        println!("tagged 'compiled': {}", entry.id);
    }

    // Direct access and bookkeeping.
    assert!(kb.contains("rust_overview"));
    assert_eq!(kb.len(), 3);
}
```

A complete, runnable version of this example lives in
[`examples/basic.rs`](examples/basic.rs):

```sh
cargo run --example basic
```

## API

| Item | Description |
| --- | --- |
| `KnowledgeBase::new()` | Create an empty knowledge base. |
| `add(id, text)` | Add or replace an untagged entry. |
| `add_tagged(id, text, tags)` | Add or replace an entry with tags. |
| `get(id) -> Option<&Entry>` | Borrow an entry by id. |
| `contains(id) -> bool` | Whether an entry with `id` exists. |
| `remove(id) -> Option<Entry>` | Remove and return an entry. |
| `clear()` | Remove all entries. |
| `len()` / `is_empty()` | Entry count helpers. |
| `search(query) -> Vec<(&str, &str, f64)>` | Keyword search; `(id, text, score)` sorted by score desc, ties by id. |
| `by_tag(tag) -> Vec<&Entry>` | Entries carrying `tag`, sorted by id. |
| `ids() -> Vec<&str>` | All ids, sorted. |
| `entries() -> impl Iterator<Item = &Entry>` | Iterate over all entries. |
| `tokenize(text) -> Vec<String>` | Free function: split text into lowercased word tokens. |

### Scoring

`search` tokenizes both the query and each entry's text into lowercased,
alphanumeric words. The score of an entry is:

```text
score = (number of distinct query keywords found in the entry) / (number of distinct query keywords)
```

so it always lies in the half-open range `(0.0, 1.0]`. Duplicate keywords in the
query are collapsed before scoring, and an empty or whitespace-only query
returns no results.

## Development

```sh
cargo build
cargo test          # unit + doc tests
cargo fmt --check   # formatting
cargo clippy        # lints
cargo run --example basic
```

## License

Licensed under the [MIT License](https://opensource.org/licenses/MIT).
