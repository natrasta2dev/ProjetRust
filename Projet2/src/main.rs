use std::io::{self, Write};
use std::fs::File;

/// Structure representing a book
#[derive(Debug, Clone)]
struct Book {
    reference: String,
    title: String,
    author: String,
    year: u32,
    category: String,
}

/// Main structure to manage the library
struct Library {
    books: Vec<Book>,
}

impl Library {
    /// Creates a new empty library
    fn new() -> Self {
        Library {
            books: Vec::new(),
        }
    }

    /// Adds a book to the library
    fn add_book(&mut self, book: Book) {
        self.books.push(book);
        println!("✓ Book added successfully!");
    }

    /// Searches for the author of a book known by its title
    /// Returns a vector because the same title can have multiple authors
    fn search_author_by_title(&self, title: &str) -> Vec<String> {
        self.books
            .iter()
            .filter(|b| b.title.to_lowercase() == title.to_lowercase())
            .map(|b| b.author.clone())
            .collect()
    }

    /// Searches for all books by an author known by name
    fn search_books_by_author(&self, author: &str) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|b| b.author.to_lowercase() == author.to_lowercase())
            .collect()
    }

    /// Displays all books in a category
    fn display_books_by_category(&self, category: &str) {
        let category_books: Vec<&Book> = self.books
            .iter()
            .filter(|b| b.category.to_lowercase() == category.to_lowercase())
            .collect();

        if category_books.is_empty() {
            println!("No books found in category '{}'", category);
        } else {
            println!("\nBooks in category '{}':", category);
            println!("{:-<80}", "");
            for book in &category_books {
                println!("Reference: {}", book.reference);
                println!("Title: {}", book.title);
                println!("Author: {}", book.author);
                println!("Year: {}", book.year);
                println!("{:-<80}", "");
            }
        }
    }

    /// Creates a file named after the category and saves information
    /// about all books in that category
    fn create_category_file(&self, category: &str) -> Result<(), std::io::Error> {
        let category_books: Vec<&Book> = self.books
            .iter()
            .filter(|b| b.category.to_lowercase() == category.to_lowercase())
            .collect();

        if category_books.is_empty() {
            println!("No books found in category '{}'", category);
            return Ok(());
        }

        let filename = format!("{}.txt", category);
        let mut file = File::create(&filename)?;

        writeln!(file, "Books in category: {}\n", category)?;
        writeln!(file, "{:-<80}", "")?;

        for book in &category_books {
            writeln!(file, "Reference: {}", book.reference)?;
            writeln!(file, "Title: {}", book.title)?;
            writeln!(file, "Author: {}", book.author)?;
            writeln!(file, "Year: {}", book.year)?;
            writeln!(file, "{:-<80}", "")?;
        }

        println!("✓ File '{}' created successfully!", filename);
        Ok(())
    }

    /// Removes a book from the library by its reference
    fn remove_book(&mut self, reference: &str) -> bool {
        let initial_len = self.books.len();
        self.books.retain(|b| b.reference != reference);
        
        if self.books.len() < initial_len {
            println!("✓ Book with reference '{}' removed successfully!", reference);
            true
        } else {
            println!("✗ No book found with reference '{}'", reference);
            false
        }
    }

    /// Displays all books in the library
    fn display_all_books(&self) {
        if self.books.is_empty() {
            println!("The library is empty.");
        } else {
            println!("\n=== All books in the library ===");
            println!("{:-<80}", "");
            for book in &self.books {
                println!("Reference: {}", book.reference);
                println!("Title: {}", book.title);
                println!("Author: {}", book.author);
                println!("Year: {}", book.year);
                println!("Category: {}", book.category);
                println!("{:-<80}", "");
            }
        }
    }
}

/// Displays the main menu
fn display_menu() {
    println!("\n=== LIBRARY MENU ===");
    println!("1. Add a book");
    println!("2. Search for author of a book by title");
    println!("3. Search for all books by an author");
    println!("4. Display all books in a category");
    println!("5. Create a file for a category");
    println!("6. Remove a book");
    println!("7. Display all books");
    println!("8. Quit");
    print!("\nYour choice: ");
    io::stdout().flush().unwrap();
}

/// Reads a line from standard input
fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

/// Reads a number from standard input
fn read_number() -> u32 {
    loop {
        let input = read_line();
        match input.parse() {
            Ok(n) => return n,
            Err(_) => {
                print!("Please enter a valid number: ");
                io::stdout().flush().unwrap();
            }
        }
    }
}

fn main() {
    println!("=== Simplified Library Management ===\n");

    let mut library = Library::new();

    // Add initial books
    println!("Adding initial books...\n");
    library.add_book(Book {
        reference: "Rcf1".to_string(),
        title: "Le rouge et le noir".to_string(),
        author: "Stendhal".to_string(),
        year: 1830,
        category: "c1".to_string(),
    });
    library.add_book(Book {
        reference: "Rcf2".to_string(),
        title: "Madame Bovary".to_string(),
        author: "Gustave Flaubert".to_string(),
        year: 1856,
        category: "c1".to_string(),
    });
    library.add_book(Book {
        reference: "Rcf3".to_string(),
        title: "Le comte de Monte-Cristo".to_string(),
        author: "Alexandre Dumas".to_string(),
        year: 1844,
        category: "c1".to_string(),
    });
    library.add_book(Book {
        reference: "Rcf4".to_string(),
        title: "L'étranger".to_string(),
        author: "Albert Camus".to_string(),
        year: 1942,
        category: "c1".to_string(),
    });
    library.add_book(Book {
        reference: "Rcf5".to_string(),
        title: "La chartreuse de Parme".to_string(),
        author: "Stendhal".to_string(),
        year: 1839,
        category: "c1".to_string(),
    });

    // Main menu loop
    loop {
        display_menu();
        let choice = read_line();

        match choice.as_str() {
            "1" => {
                println!("\n--- Add a book ---");
                print!("Reference: ");
                io::stdout().flush().unwrap();
                let reference = read_line();
                print!("Title: ");
                io::stdout().flush().unwrap();
                let title = read_line();
                print!("Author: ");
                io::stdout().flush().unwrap();
                let author = read_line();
                print!("Year: ");
                io::stdout().flush().unwrap();
                let year = read_number();
                print!("Category: ");
                io::stdout().flush().unwrap();
                let category = read_line();

                library.add_book(Book {
                    reference,
                    title,
                    author,
                    year,
                    category,
                });
            }
            "2" => {
                println!("\n--- Search for author of a book by title ---");
                print!("Title: ");
                io::stdout().flush().unwrap();
                let title = read_line();
                let authors = library.search_author_by_title(&title);
                if authors.is_empty() {
                    println!("No book found with title '{}'", title);
                } else {
                    println!("\nAuthor(s) of book '{}':", title);
                    for author in &authors {
                        println!("  - {}", author);
                    }
                }
            }
            "3" => {
                println!("\n--- Search for all books by an author ---");
                print!("Author: ");
                io::stdout().flush().unwrap();
                let author = read_line();
                let books = library.search_books_by_author(&author);
                if books.is_empty() {
                    println!("No books found for author '{}'", author);
                } else {
                    println!("\nBooks by author '{}':", author);
                    println!("{:-<80}", "");
                    for book in &books {
                        println!("Reference: {}", book.reference);
                        println!("Title: {}", book.title);
                        println!("Year: {}", book.year);
                        println!("Category: {}", book.category);
                        println!("{:-<80}", "");
                    }
                }
            }
            "4" => {
                println!("\n--- Display all books in a category ---");
                print!("Category: ");
                io::stdout().flush().unwrap();
                let category = read_line();
                library.display_books_by_category(&category);
            }
            "5" => {
                println!("\n--- Create a file for a category ---");
                print!("Category: ");
                io::stdout().flush().unwrap();
                let category = read_line();
                if let Err(e) = library.create_category_file(&category) {
                    println!("✗ Error creating file: {}", e);
                }
            }
            "6" => {
                println!("\n--- Remove a book ---");
                print!("Reference: ");
                io::stdout().flush().unwrap();
                let reference = read_line();
                library.remove_book(&reference);
            }
            "7" => {
                library.display_all_books();
            }
            "8" => {
                println!("\nGoodbye!");
                break;
            }
            _ => {
                println!("Invalid choice. Please choose a number between 1 and 8.");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_book() {
        let mut lib = Library::new();
        let book = Book {
            reference: "TEST1".to_string(),
            title: "Test".to_string(),
            author: "Test Author".to_string(),
            year: 2024,
            category: "test".to_string(),
        };
        lib.add_book(book);
        assert_eq!(lib.books.len(), 1);
    }

    #[test]
    fn test_search_author_by_title() {
        let mut lib = Library::new();
        lib.add_book(Book {
            reference: "TEST1".to_string(),
            title: "Le rouge et le noir".to_string(),
            author: "Stendhal".to_string(),
            year: 1830,
            category: "c1".to_string(),
        });
        let authors = lib.search_author_by_title("Le rouge et le noir");
        assert_eq!(authors.len(), 1);
        assert_eq!(authors[0], "Stendhal");
    }

    #[test]
    fn test_search_books_by_author() {
        let mut lib = Library::new();
        lib.add_book(Book {
            reference: "TEST1".to_string(),
            title: "Book 1".to_string(),
            author: "Stendhal".to_string(),
            year: 1830,
            category: "c1".to_string(),
        });
        lib.add_book(Book {
            reference: "TEST2".to_string(),
            title: "Book 2".to_string(),
            author: "Stendhal".to_string(),
            year: 1839,
            category: "c1".to_string(),
        });
        let books = lib.search_books_by_author("Stendhal");
        assert_eq!(books.len(), 2);
    }

    #[test]
    fn test_remove_book() {
        let mut lib = Library::new();
        lib.add_book(Book {
            reference: "TEST1".to_string(),
            title: "Test".to_string(),
            author: "Author".to_string(),
            year: 2024,
            category: "test".to_string(),
        });
        assert_eq!(lib.books.len(), 1);
        lib.remove_book("TEST1");
        assert_eq!(lib.books.len(), 0);
    }

    #[test]
    fn test_create_category_file() {
        let mut lib = Library::new();
        lib.add_book(Book {
            reference: "TEST1".to_string(),
            title: "Test".to_string(),
            author: "Author".to_string(),
            year: 2024,
            category: "test".to_string(),
        });
        let result = lib.create_category_file("test");
        assert!(result.is_ok());
        // Clean up test file
        let _ = std::fs::remove_file("test.txt");
    }
}
