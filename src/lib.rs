//! `agent-knowledge-base` is a tiny, dependency-free, keyword-indexed knowledge
//! base intended for LLM-agent context retrieval.
//!
//! Entries are stored by a unique string id and can be searched with a simple
//! keyword scorer. Matching is performed on whole, lowercased word tokens (not
//! arbitrary substrings), so a query for `"cat"` does **not** match the word
//! `"category"`.
//!
//! # Example
//!
//! ```rust
//! use agent_knowledge_base::KnowledgeBase;
//!
//! let mut kb = KnowledgeBase::new();
//! kb.add("rust_overview", "Rust is a systems language focused on safety and performance.");
//! kb.add("python_overview", "Python is a high-level interpreted language.");
//!
//! let results = kb.search("rust safety");
//! assert!(!results.is_empty());
//! // results are (id, text, score) tuples sorted by score descending.
//! assert_eq!(results[0].0, "rust_overview");
//! assert!(results[0].1.contains("Rust"));
//! ```

use std::collections::HashMap;

/// A single knowledge-base entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Unique identifier for the entry.
    pub id: String,
    /// The free-form text content that is searched.
    pub text: String,
    /// Optional tags used for categorical lookup via [`KnowledgeBase::by_tag`].
    pub tags: Vec<String>,
}

/// Split text into lowercased, alphanumeric word tokens.
///
/// Any run of characters that is not alphanumeric is treated as a separator, so
/// punctuation does not become part of a token. This is what makes keyword
/// matching word-aware rather than substring-based.
///
/// ```
/// # use agent_knowledge_base::tokenize;
/// assert_eq!(tokenize("Rust, safe & fast!"), vec!["rust", "safe", "fast"]);
/// ```
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

/// A simple keyword-scored, in-memory knowledge base.
#[derive(Debug, Clone, Default)]
pub struct KnowledgeBase {
    entries: HashMap<String, Entry>,
}

impl KnowledgeBase {
    /// Create an empty knowledge base.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Add or replace an entry with no tags.
    ///
    /// If an entry with the same `id` already exists it is overwritten.
    pub fn add(&mut self, id: &str, text: &str) {
        self.add_tagged(id, text, &[]);
    }

    /// Add or replace an entry with the given tags.
    ///
    /// If an entry with the same `id` already exists it is overwritten.
    pub fn add_tagged(&mut self, id: &str, text: &str, tags: &[&str]) {
        self.entries.insert(
            id.to_string(),
            Entry {
                id: id.to_string(),
                text: text.to_string(),
                tags: tags.iter().map(|t| t.to_string()).collect(),
            },
        );
    }

    /// Return a reference to the entry with the given id, if present.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.get(id)
    }

    /// Return `true` if an entry with the given id exists.
    pub fn contains(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }

    /// Remove and return the entry with the given id, if present.
    pub fn remove(&mut self, id: &str) -> Option<Entry> {
        self.entries.remove(id)
    }

    /// Remove all entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Number of entries in the knowledge base.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Return `true` if there are no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Search entries by whitespace-separated keywords.
    ///
    /// Returns `(id, text, score)` tuples sorted by score descending, with ties
    /// broken by id ascending for deterministic ordering.
    ///
    /// Matching is case-insensitive and word-aware: each query keyword is
    /// compared against the set of word tokens in an entry's text, so `"cat"`
    /// will not match `"category"`. The `score` is the fraction of *distinct*
    /// query keywords that appear in the entry, so it always lies in the
    /// half-open range `(0.0, 1.0]`. An empty or whitespace-only query returns
    /// an empty vector.
    pub fn search(&self, query: &str) -> Vec<(&str, &str, f64)> {
        // Deduplicate keywords so repeating a word in the query does not change
        // the maximum achievable score.
        let mut keywords = tokenize(query);
        keywords.sort();
        keywords.dedup();
        if keywords.is_empty() {
            return Vec::new();
        }

        let mut scored: Vec<(&str, &str, f64)> = self
            .entries
            .values()
            .filter_map(|e| {
                let tokens: std::collections::HashSet<String> =
                    tokenize(&e.text).into_iter().collect();
                let matched = keywords.iter().filter(|k| tokens.contains(*k)).count();
                if matched > 0 {
                    Some((
                        e.id.as_str(),
                        e.text.as_str(),
                        matched as f64 / keywords.len() as f64,
                    ))
                } else {
                    None
                }
            })
            .collect();

        scored.sort_by(|a, b| {
            b.2.partial_cmp(&a.2)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(b.0))
        });
        scored
    }

    /// Find all entries carrying the given tag, sorted by id ascending.
    pub fn by_tag(&self, tag: &str) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self
            .entries
            .values()
            .filter(|e| e.tags.iter().any(|t| t == tag))
            .collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    /// All entry ids, sorted ascending.
    pub fn ids(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.entries.keys().map(|s| s.as_str()).collect();
        v.sort_unstable();
        v
    }

    /// Iterate over all entries in unspecified order.
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_get() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "Rust is safe");
        assert_eq!(kb.get("doc1").unwrap().text, "Rust is safe");
    }

    #[test]
    fn search_finds_match() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "Rust is a systems programming language");
        let r = kb.search("rust");
        assert!(!r.is_empty());
        assert_eq!(r[0].0, "doc1");
    }

    #[test]
    fn search_returns_empty_for_no_match() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "Rust programming");
        let r = kb.search("python");
        assert!(r.is_empty());
    }

    #[test]
    fn search_scores_multi_keyword() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "rust safety performance");
        kb.add("doc2", "rust language");
        let r = kb.search("rust safety");
        // doc1 matches both keywords, doc2 matches one.
        assert_eq!(r[0].0, "doc1");
        assert!((r[0].2 - 1.0).abs() < 1e-9);
        assert!((r[1].2 - 0.5).abs() < 1e-9);
    }

    #[test]
    fn case_insensitive_search() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "Rust Is Great");
        let r = kb.search("RUST great");
        assert_eq!(r.len(), 1);
        assert!((r[0].2 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn search_is_word_aware_not_substring() {
        // Regression test: a keyword must match a whole word, not an arbitrary
        // substring. "cat" should NOT match "category" or "cathedral".
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "The cathedral has a category");
        kb.add("doc2", "A cat sat on the mat");
        let r = kb.search("cat");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, "doc2");
    }

    #[test]
    fn search_ignores_punctuation() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "Rust: safe, fast & fearless!");
        let r = kb.search("safe fearless");
        assert_eq!(r.len(), 1);
        assert!((r[0].2 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn search_deduplicates_query_keywords() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc1", "rust language");
        // Repeating "rust" must not penalize the score by inflating the
        // denominator.
        let r = kb.search("rust rust rust");
        assert_eq!(r.len(), 1);
        assert!((r[0].2 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn add_tagged_and_by_tag() {
        let mut kb = KnowledgeBase::new();
        kb.add_tagged("doc1", "content", &["lang", "systems"]);
        kb.add_tagged("doc2", "content", &["scripting"]);
        assert_eq!(kb.by_tag("lang").len(), 1);
        assert_eq!(kb.by_tag("scripting").len(), 1);
        assert!(kb.by_tag("missing").is_empty());
    }

    #[test]
    fn by_tag_is_sorted_by_id() {
        let mut kb = KnowledgeBase::new();
        kb.add_tagged("c", "x", &["t"]);
        kb.add_tagged("a", "x", &["t"]);
        kb.add_tagged("b", "x", &["t"]);
        let ids: Vec<&str> = kb.by_tag("t").iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["a", "b", "c"]);
    }

    #[test]
    fn remove() {
        let mut kb = KnowledgeBase::new();
        kb.add("x", "text");
        assert!(kb.remove("x").is_some());
        assert!(kb.get("x").is_none());
        assert!(kb.remove("x").is_none());
    }

    #[test]
    fn contains_works() {
        let mut kb = KnowledgeBase::new();
        kb.add("x", "text");
        assert!(kb.contains("x"));
        assert!(!kb.contains("y"));
    }

    #[test]
    fn clear_empties_kb() {
        let mut kb = KnowledgeBase::new();
        kb.add("a", "x");
        kb.add("b", "y");
        kb.clear();
        assert!(kb.is_empty());
        assert_eq!(kb.len(), 0);
    }

    #[test]
    fn len_and_empty() {
        let mut kb = KnowledgeBase::new();
        assert!(kb.is_empty());
        kb.add("x", "y");
        assert_eq!(kb.len(), 1);
    }

    #[test]
    fn ids_sorted() {
        let mut kb = KnowledgeBase::new();
        kb.add("c", "c");
        kb.add("a", "a");
        kb.add("b", "b");
        assert_eq!(kb.ids(), vec!["a", "b", "c"]);
    }

    #[test]
    fn entries_iterator_yields_all() {
        let mut kb = KnowledgeBase::new();
        kb.add("a", "x");
        kb.add("b", "y");
        assert_eq!(kb.entries().count(), 2);
    }

    #[test]
    fn search_empty_query() {
        let mut kb = KnowledgeBase::new();
        kb.add("x", "text");
        assert!(kb.search("").is_empty());
        assert!(kb.search("   ").is_empty());
    }

    #[test]
    fn add_replaces_existing() {
        let mut kb = KnowledgeBase::new();
        kb.add("x", "old");
        kb.add("x", "new");
        assert_eq!(kb.get("x").unwrap().text, "new");
        assert_eq!(kb.len(), 1);
    }

    #[test]
    fn search_score_is_fraction() {
        let mut kb = KnowledgeBase::new();
        kb.add("doc", "rust safety memory");
        let r = kb.search("rust memory");
        assert!((r[0].2 - 1.0).abs() < 1e-9); // both keywords match
    }

    #[test]
    fn search_ties_broken_by_id() {
        let mut kb = KnowledgeBase::new();
        kb.add("zeta", "rust");
        kb.add("alpha", "rust");
        let r = kb.search("rust");
        assert_eq!(r[0].0, "alpha");
        assert_eq!(r[1].0, "zeta");
    }

    #[test]
    fn tokenize_basic() {
        assert_eq!(tokenize("Rust, safe & fast!"), vec!["rust", "safe", "fast"]);
        assert!(tokenize("   ").is_empty());
    }
}
