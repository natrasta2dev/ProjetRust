# Rust Projects - ESGI4

This repository contains two independent Rust projects:

## Projet1 - 421 Game Simulation

A simplified 421 dice game simulation where two players compete. The first player to reach 21 points wins.

### Features
- `play()` function that rolls 3 dice and returns the score according to game rules
- Two-player simulation with alternating turns
- Win condition: first to reach 21 points, or highest score if both exceed 21 in the same round

### Running
```bash
cd Projet1
cargo run
```

## Projet2 - Simplified Library Management

A simplified library management system with a menu-driven interface.

### Features
- Add books to the library
- Search for author by book title
- Search for all books by an author
- Display all books in a category
- Create a file for a category
- Remove a book
- Display all books
- Unit tests for all functions

### Running
```bash
cd Projet2
cargo run
```

### Running Tests
```bash
cd Projet2
cargo test
```

## Requirements

- Rust 1.70+ (Edition 2021)
- Cargo

## Dependencies

- **Projet1**: `rand = "0.8"`
- **Projet2**: No external dependencies

