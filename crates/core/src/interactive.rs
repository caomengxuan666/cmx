use std::io::{self, BufRead, Write, stdout};

/// Simple Yes/No selector
pub fn confirm(prompt: &str) -> bool {
    print!("{} [y/n]: ", prompt);
    stdout().flush().unwrap();

    let stdin = io::stdin();
    let line = match stdin.lock().lines().next() {
        Some(Ok(l)) => l,
        _ => {
            // Non-interactive environment: return false by default
            eprintln!("\nNon-interactive environment, skipping confirmation");
            return false;
        }
    };
    
    matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

/// Select one from multiple options
pub fn select_option<T>(prompt: &str, items: &[T], display_fn: fn(&T) -> String) -> Option<usize> {
    println!("\n{}", prompt);
    
    for (i, item) in items.iter().enumerate() {
        println!("  [{}] {}", i + 1, display_fn(item));
    }
    println!("  [0] Cancel\n");
    
    print!("Enter your choice (0-{}): ", items.len());
    stdout().flush().unwrap();

    let stdin = io::stdin();
    let line = match stdin.lock().lines().next() {
        Some(Ok(l)) => l,
        _ => {
            // Non-interactive environment: return None (cancel)
            eprintln!("\nNon-interactive environment, selection cancelled");
            return None;
        }
    };
    
    match line.trim().parse::<usize>() {
        Ok(0) => None,
        Ok(n) if n > 0 && n <= items.len() => Some(n - 1),
        _ => {
            println!("Invalid selection");
            None
        }
    }
}