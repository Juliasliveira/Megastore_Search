use megastore_search::search::SearchEngine;
use megastore_search::product::Product;

#[test]
fn test_search_by_id() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Notebook Dell", "Dell", "Eletrônicos", 2999.99));
    assert!(engine.search_by_id(1).is_some());
    assert!(engine.search_by_id(99).is_none());
}

#[test]
fn test_search_by_name() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Notebook Dell", "Dell", "Eletrônicos", 2999.99));
    let results = engine.search_by_name("Dell");
    assert_eq!(results.len(), 1);
}

#[test]
fn test_search_by_category() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Notebook Dell", "Dell", "Eletrônicos", 2999.99));
    engine.add_product(Product::new(2, "Smartphone Samsung", "Samsung", "Eletrônicos", 4999.99));
    let results = engine.search_by_category("Eletrônicos");
    assert_eq!(results.len(), 2);
}

#[test]
fn test_search_by_brand() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Notebook Dell", "Dell", "Eletrônicos", 2999.99));
    engine.add_product(Product::new(2, "Monitor Dell", "Dell", "Eletrônicos", 1499.99));
    let results = engine.search_by_brand("Dell");
    assert_eq!(results.len(), 2);
}

#[test]
fn test_search_empty_result() {
    let engine = SearchEngine::new();
    let results = engine.search_by_name("Produto Inexistente");
    assert!(results.is_empty());
}