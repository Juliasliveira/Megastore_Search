mod product;
mod search;

use search::SearchEngine;

fn main() {
    let mut engine = SearchEngine::new();

    // Adicionando produtos de exemplo
    engine.add_product(product::Product::new(
        1,
        "Notebook Dell Inspiron",
        "Dell",
        "Eletrônicos",
        2999.99,
    ));
    engine.add_product(product::Product::new(
        2,
        "Notebook Samsung Galaxy Book",
        "Samsung",
        "Eletrônicos",
        3499.99,
    ));
    engine.add_product(product::Product::new(
        3,
        "Camiseta Polo Ralph Lauren",
        "Ralph Lauren",
        "Vestuário",
        299.99,
    ));
    engine.add_product(product::Product::new(
        4,
        "Sofá Retrátil 3 Lugares",
        "Tok&Stok",
        "Decoração",
        1899.99,
    ));
    engine.add_product(product::Product::new(
        5,
        "Smartphone Samsung Galaxy S24",
        "Samsung",
        "Eletrônicos",
        4999.99,
    ));

    println!("=== MegaStore - Sistema de Busca ===\n");

    // Busca por nome
    println!("🔍 Busca por 'Samsung':");
    let results = engine.search_by_name("Samsung");
    for p in &results {
        println!("  - {} | R$ {:.2}", p.name, p.price);
    }

    // Busca por categoria
    println!("\n🔍 Busca por categoria 'Eletrônicos':");
    let results = engine.search_by_category("Eletrônicos");
    for p in &results {
        println!("  - {} | R$ {:.2}", p.name, p.price);
    }

    // Busca por marca
    println!("\n🔍 Busca por marca 'Dell':");
    let results = engine.search_by_brand("Dell");
    for p in &results {
        println!("  - {} | R$ {:.2}", p.name, p.price);
    }

    // Busca por ID
    println!("\n🔍 Busca por ID 3:");
    if let Some(p) = engine.search_by_id(3) {
        println!("  - {} | {} | R$ {:.2}", p.name, p.category, p.price);
    }
}