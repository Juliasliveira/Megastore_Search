use std::collections::HashMap;
use crate::product::Product;

pub struct SearchEngine {
    by_id: HashMap<u32, Product>,
    by_category: HashMap<String, Vec<u32>>,
    by_brand: HashMap<String, Vec<u32>>,
}

impl SearchEngine {
    pub fn new() -> Self {
        SearchEngine {
            by_id: HashMap::new(),
            by_category: HashMap::new(),
            by_brand: HashMap::new(),
        }
    }

    pub fn add_product(&mut self, product: Product) {
        let id = product.id;

        self.by_category
            .entry(product.category.to_lowercase())
            .or_insert_with(Vec::new)
            .push(id);

        self.by_brand
            .entry(product.brand.to_lowercase())
            .or_insert_with(Vec::new)
            .push(id);

        self.by_id.insert(id, product);
    }

    pub fn search_by_id(&self, id: u32) -> Option<&Product> {
        self.by_id.get(&id)
    }

    pub fn search_by_name(&self, query: &str) -> Vec<&Product> {
        let query = query.to_lowercase();
        self.by_id
            .values()
            .filter(|p| p.name.to_lowercase().contains(&query))
            .collect()
    }

    pub fn search_by_category(&self, category: &str) -> Vec<&Product> {
        let key = category.to_lowercase();
        self.by_category
            .get(&key)
            .map(|ids| ids.iter().filter_map(|id| self.by_id.get(id)).collect())
            .unwrap_or_default()
    }

    pub fn search_by_brand(&self, brand: &str) -> Vec<&Product> {
        let key = brand.to_lowercase();
        self.by_brand
            .get(&key)
            .map(|ids| ids.iter().filter_map(|id| self.by_id.get(id)).collect())
            .unwrap_or_default()
    }
}