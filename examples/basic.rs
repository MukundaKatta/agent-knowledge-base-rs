//! Basic end-to-end usage of `agent-knowledge-base`.
//!
//! Run with:
//!
//! ```sh
//! cargo run --example basic
//! ```

use agent_knowledge_base::KnowledgeBase;

fn main() {
    let mut kb = KnowledgeBase::new();

    // Add a few entries by id.
    kb.add(
        "rust_overview",
        "Rust is a systems language focused on safety and performance.",
    );
    kb.add(
        "python_overview",
        "Python is a high-level interpreted language.",
    );

    // Add an entry with tags for categorical lookup.
    kb.add_tagged(
        "go_overview",
        "Go is a compiled language with built-in concurrency.",
        &["language", "compiled"],
    );

    println!("knowledge base holds {} entries\n", kb.len());

    // Keyword search returns (id, text, score) tuples sorted by score desc.
    println!("search results for 'rust safety':");
    for (id, text, score) in kb.search("rust safety") {
        println!("  {score:.2}  {id}: {text}");
    }

    // Look up entries by tag.
    println!("\nentries tagged 'compiled':");
    for entry in kb.by_tag("compiled") {
        println!("  {}: {}", entry.id, entry.text);
    }

    // Demonstrate word-aware matching: "cat" must not match "category".
    let mut animals = KnowledgeBase::new();
    animals.add("a", "A cat sat on the mat");
    animals.add("b", "The product catalog and category list");
    println!("\nsearch results for 'cat' (word-aware, not substring):");
    for (id, text, score) in animals.search("cat") {
        println!("  {score:.2}  {id}: {text}");
    }
}
