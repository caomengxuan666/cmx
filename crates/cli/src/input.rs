use rustyline::{DefaultEditor, Result};
use std::io::{self, Write};

/// Read a line of input, supporting Chinese and Unicode
pub fn read_line(prompt: &str) -> Result<String> {
    let mut rl = DefaultEditor::new()?;
    
    // Read input
    let line = rl.readline(prompt)?;
    
    // Add to history
    rl.add_history_entry(line.as_str())?;
    
    Ok(line)
}

/// Simple input (no history needed)
pub fn read_simple(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    Ok(input.trim().to_string())
}

/// Yes/No confirmation
pub fn confirm(prompt: &str) -> bool {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    
    let input = input.trim().to_lowercase();
    matches!(input.as_str(), "y" | "yes" | "y" | "1")
}
