# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto
Sistema de busca otimizado para o catálogo de produtos da MegaStore, desenvolvido em Rust.
Utiliza tabelas hash (HashMap) como estrutura de dados principal para garantir buscas 
rápidas e eficientes em catálogos com milhões de produtos.

## Tecnologias Utilizadas
- **Rust** 1.84+ 
- **HashMap** (std::collections) — estrutura de dados principal
- **Cargo** — gerenciador de pacotes e build
- **cargo test** — ferramenta de testes

## Instruções para Executar

### Pré-requisitos
- Rust instalado (https://rustup.rs)
- Build Tools do Visual Studio (Windows)

### Compilar e executar
```bash
cargo run
```

### Executar os testes
```bash
cargo test --test integration_test
```

## Exemplos de Uso

### Busca por nome
```rust
let results = engine.search_by_name("Samsung");
```

### Busca por categoria
```rust
let results = engine.search_by_category("Eletrônicos");
```

### Busca por marca
```rust
let results = engine.search_by_brand("Dell");
```

### Busca por ID
```rust
let product = engine.search_by_id(1);
```

## Arquitetura do Sistema
src/
├── main.rs       — Ponto de entrada, exemplos de uso
├── lib.rs        — Exporta os módulos públicos
├── product.rs    — Struct Product com seus atributos
└── search.rs     — SearchEngine com índices HashMap
tests/
└── integration_test.rs — Testes de integração


## Algoritmos e Estruturas de Dados

O sistema utiliza **três HashMaps** para indexação:

| HashMap | Chave | Valor |
|---|---|---|
| `by_id` | ID do produto | Produto completo |
| `by_category` | Nome da categoria | Lista de IDs |
| `by_brand` | Nome da marca | Lista de IDs |

Isso garante complexidade **O(1)** para buscas por ID, marca e categoria,
e **O(n)** para buscas por nome (varredura necessária).

## Desempenho e Escalabilidade
- Buscas por ID, marca e categoria: **O(1)** — tempo constante
- Buscas por nome: **O(n)** — linear sobre o catálogo
- A estrutura de HashMap escala bem para milhões de produtos
- Cada produto é armazenado uma única vez (`by_id`), as demais estruturas guardam apenas referências por ID

## Licença
MIT
