// Import necessary modules from the standard library
use serde::{Deserialize, Serialize}; // Used for serializing and deserializing data to/from JSON
use std::fs::{self, OpenOptions}; // Provides file system operations (read/write files)
use std::io::{self, Write}; // For input/output operations, like reading user input and printing to the console
use uuid::Uuid; // To generate unique identifiers (UUID) for each prompt

// Define the Prompt struct that will hold the prompt's data
#[derive(Serialize, Deserialize, Debug, Clone)] // These attributes allow the struct to be converted to/from JSON
struct Prompt {
    id: String,        // Unique identifier for the prompt (UUID)
    title: String,     // The title of the prompt (e.g., "Summarize this article")
    tags: Vec<String>, // A list of tags that help categorize the prompt (e.g., "academic", "creative")
    content: String,   // The content or description of the prompt (e.g., "Write a summary...")
}

// Function to load the prompts from a JSON file
fn load_prompts() -> Vec<Prompt> {
    fs::read_to_string("prompts.json") // Reads the "prompts.json" file as a string
        .ok() // If the file doesn't exist, return None, which is handled in the next step
        .and_then(|data| serde_json::from_str(&data).ok()) // Deserialize the string into a vector of `Prompt` structs
        .unwrap_or_default() // If something goes wrong, return an empty vector (i.e., no prompts)
}

// Function to save a list of prompts to a JSON file
fn save_prompts(prompts: &[Prompt]) {
    let json = serde_json::to_string_pretty(prompts).unwrap(); // Convert the prompts into a pretty-formatted JSON string
    fs::write("prompts.json", json).expect("❌ Failed to save prompts"); // Write the JSON string to the file
}

// Function to add a new prompt
fn add_prompt() {
    let mut title = String::new(); // String to hold the title input
    let mut content = String::new(); // String to hold the content input
    let mut tags = String::new(); // String to hold the tags input

    // Prompt the user for input, flush to ensure the prompt is displayed immediately
    print!("📝 Title: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut title).unwrap(); // Read the title input from the user

    print!("💬 Prompt content: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut content).unwrap(); // Read the content input from the user

    print!("🏷️ Tags (comma-separated): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut tags).unwrap(); // Read the tags input from the user

    // Create a new `Prompt` struct with the user input
    let prompt = Prompt {
        id: Uuid::new_v4().to_string(), // Generate a unique ID for the prompt using UUID
        title: title.trim().to_string(), // Trim any extra spaces and convert to String
        content: content.trim().to_string(), // Trim any extra spaces and convert to String
        tags: tags.split(',').map(|s| s.trim().to_string()).collect(), // Split the tags by commas, trim spaces, and collect them into a vector
    };

    // Load the existing prompts from the file, add the new prompt, and save them back to the file
    let mut prompts = load_prompts();
    prompts.push(prompt); // Add the new prompt to the list
    save_prompts(&prompts); // Save the updated list of prompts
    println!("✅ Prompt added!"); // Notify the user that the prompt was successfully added
}

// Function to list all the prompts
fn list_prompts() {
    let prompts = load_prompts(); // Load the prompts from the file
                                  // Iterate over the list of prompts and print each prompt's title and tags
    for (i, prompt) in prompts.iter().enumerate() {
        println!("{}. {} [{}]", i + 1, prompt.title, prompt.tags.join(", ")); // Print the prompt's number, title, and tags
    }
}

// Function to search for prompts by tag
fn search_by_tag(tag: &str) {
    let prompts: Vec<Prompt> = load_prompts();
    // Load the prompts from the file
    // Filter the prompts by tag (case-insensitive)
    //into_iter() on a vector (or other collection types), you get an iterator that consumes the original vector, meaning it takes ownership of it.
    //The function is used to create an iterator that can traverse over the prompts one by one.
    //filter() is an iterator method that allows you to select only certain elements from the collection based on a predicate (a condition).
    //The predicate is a closure that returns true or false based on whether an element should be included or not.
    //The filter() method goes through each element of the iterator and checks the predicate. If the predicate returns true, the element is kept; if it returns false, the element is discarded
    //any() checks whether any of the tags match the given tag. It returns true if at least one tag matches, and false if none match.
    //t.eq_ignore_ascii_case(tag) compares each tag (t) to the input tag, ignoring case differences (for example, "creative" and "CREATIVE" would be considered a match).
    //collect() is used to consume the iterator and transform it back into a collection (like a vector, list, or any other collection type).
    let results: Vec<_> = prompts
        .into_iter()
        .filter(|p| p.tags.iter().any(|t| t.eq_ignore_ascii_case(tag))) // Check if any tag matches the input tag
        .collect();

    if results.is_empty() {
        // If no prompts are found with the given tag
        println!("❌ No prompts found with tag '{}'", tag);
    } else {
        // If matching prompts are found, print them
        for prompt in results {
            println!(
                "🔹 {}: {}\n{}\n", // Print the title, tags, and content of the matching prompt
                prompt.title,
                prompt.tags.join(", "), // Join tags with commas for display
                prompt.content
            );
        }
    }
}

// Main function that displays a menu and handles user input
fn main() {
    // Display the menu options for the user
    println!("📂 Prompt Pack CLI");
    println!("1) Add Prompt");
    println!("2) List Prompts");
    println!("3) Search by Tag");
    print!("Choose option: ");
    io::stdout().flush().unwrap(); // Ensure the prompt is printed to the terminal

    let mut choice = String::new(); // Variable to hold the user's choice
    io::stdin().read_line(&mut choice).unwrap(); // Read the user's choice from the input

    // Use a match statement to handle different choices
    match choice.trim() {
        "1" => add_prompt(), // If the user selects option 1, call `add_prompt()` to add a new prompt
        "2" => list_prompts(), // If the user selects option 2, call `list_prompts()` to list all prompts
        "3" => {
            print!("Enter tag: "); // Ask the user for the tag to search by
            io::stdout().flush().unwrap();
            let mut tag = String::new();
            io::stdin().read_line(&mut tag).unwrap(); // Read the tag from the user input
            search_by_tag(tag.trim()); // Call `search_by_tag()` to search for prompts by the given tag
        }
        _ => println!("❌ Invalid option"), // If the user enters an invalid option, display an error message
    }
}
