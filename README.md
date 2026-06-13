# agent-knowledge-base

A simple, dependency-free, keyword-indexed knowledge base for LLM agents, written in Rust.

`agent-knowledge-base` provides a lightweight in-memory store for text "entries" that
can be retrieved with a basic keyword-scoring search. It is designed as a small building
block for agent/retrieval workflows where a full vector database would be overkill.

## Features

- In-memory store of text entries, each identified by a string `id`.
- Optional tagging of entries and lookup by tag.
- Case-insensitive, space-separated keyword search with a simple match-fraction score.
- Results returned sorted by score (descending), with ties broken by `id`.
- Zero runtime dependencies (standard library only).

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-knowledge-base = "0.1"
```

Or, while developing against this repository directly:

```toml
[dependencies]
agent-knowledge-base = { git = "https://github.com/MukundaKatta/agent-knowledge-base-rs" }
```

## Usage

```rust
use agent_knowledge_base::KnowledgeBase;

let mut kb = KnowledgeBase::new();

// Add entries by id and text.
kb.add("rust_overview", "Rust is a systems language focused on safety and performance.");
kb.add("python_overview", "Python is a high-level interpreted language.");

// Add an entry with tags.
kb.add_tagged("go_overview", "Go is a compiled language with goroutines.", &["lang", "concurrency"]);

// Search by keywords. Returns (id, text, score) tuples sorted by score descending.
let results = kb.search("rust safety");
assert!(!results.is_empty());
let (id, text, score) = results[0];
assert_eq!(id, "rust_overview");
assert!(text.contains("Rust"));
assert!(score > 0.0);

// Look entries up by tag.
let lang_entries = kb.by_tag("lang");
assert_eq!(lang_entries.len(), 1);

// Other operations.
assert!(kb.get("rust_overview").is_some());
assert_eq!(kb.len(), 3);
assert!(!kb.is_empty());
```

## API overview

| Method | Description |
| --- | --- |
| `KnowledgeBase::new()` | Create an empty knowledge base. |
| `add(id, text)` | Add or replace an entry (untagged). |
| `add_tagged(id, text, tags)` | Add or replace an entry with tags. |
| `get(id)` | Get a reference to an entry by id. |
| `remove(id)` | Remove an entry, returning it if present. |
| `search(query)` | Keyword search; returns `Vec<(&str, &str, f64)>` sorted by score. |
| `by_tag(tag)` | Return entries that carry the given tag, sorted by id. |
| `ids()` | Return all entry ids, sorted. |
| `len()` / `is_empty()` | Size helpers. |

### Scoring

`search` lowercases the query, splits it on whitespace into keywords, and for each entry
counts how many distinct keywords appear as substrings of the entry text. The score is
`matched_keywords / total_keywords`, so an entry that contains every query keyword scores
`1.0`. Entries with no matching keywords are excluded from the results.

## Building and testing

```bash
cargo build
cargo test
```

## Tech stack

- Language: Rust (edition 2021)
- Dependencies: none (Rust standard library only)

## License

Licensed under the MIT License. See the `license` field in `Cargo.toml`.
