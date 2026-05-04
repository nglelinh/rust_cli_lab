
// mod text_input_demo;
// --- New demo modules (to be implemented) ---
// mod clipboard_history_demo;
// mod hotkey_launcher_demo;
mod color_picker_demo;
mod input_component;
// mod countdown_alarm_demo;
// mod notes_list_demo;
// mod image_viewer_demo;
// mod log_viewer_demo;
// mod settings_panel_demo;
// mod mini_music_player_demo;
// mod system_monitor_v3_demo; // Import the system monitor v3 demo module
// mod system_monitor_v2_demo; // Import the system monitor v2 demo module
// mod system_monitor_demo; // Import the system monitor demo module
// mod sticky_notes_demo; // Import the sticky notes demo module
// mod pomodoro_demo; // Import the pomodoro demo module
// mod kanban_board_demo; // Import the kanban board demo module
// mod multiplayer_cursor_demo; // Import the multiplayer cursor demo module
// mod activity_feed_demo; // Import the activity feed demo module
// mod markdown_previewer_demo; // Import the markdown previewer demo module
// mod todo_app_demo; // Import the todo app demo module
// mod command_palette_demo; // Import the command palette demo module
// mod file_explorer_demo; // Import the file explorer demo module
mod gpui_demo; // Import the GPUI demo module
use std::collections::HashMap; // Import the HashMap type from the standard library


// #[allow(dead_code)] // Allow the struct to be defined even if it's not used everywhere
struct User {
    name: String,         // The user's name
    login_count: u32,     // How many times the user has logged in
}


impl User {
    // Method to increment the login count for a user
    fn login(&mut self) {
        self.login_count += 1; // Increase login_count by 1
    }
}

struct Question {
    id: u32,
    text: String,
}


// The main application struct, holds all users
struct App {
    users: HashMap<String, User>, // Maps usernames to User structs
    questions: Vec<Question>, // A list of questions for the placeholder problem    
}


impl App {
    // Create a new App with an empty user list
    fn new() -> Self {
        App {
            users: HashMap::new(), // Start with an empty HashMap
            questions: vec![
                Question { id: 1, text: "User login counter?".to_string() },
                Question { id: 2, text: "Validate number".to_string() },
                Question { id: 3, text: "Another placeholder problem?".to_string() },
                Question { id: 4, text: "Build a small GPUI demo".to_string() },
            ], // Start with some questions
        }
    }

    // Log in a user by name, incrementing their count or adding them if new
    fn login(&mut self, username: String) {
        self.users.entry(username.clone()) // Look up the username in the HashMap
            .and_modify(|user| user.login()) // If found, increment login count
            .or_insert(User {                // If not found, insert a new User
                name: username,
                login_count: 1,
            });
    }

    // Print all users and their login counts
    fn print_users(&self) {
        for (_username, user) in &self.users { // Iterate over all users
            println!("{} logged in {} times", user.name, user.login_count); // Print info
        }
    }

    // Function to run the user login counter problem
    fn run_user_login_counter(&mut self) {
        println!("Enter usernames separated by spaces:"); // Prompt user for input
        let mut input = String::new(); // Create a mutable String to store input
        io::stdin().read_line(&mut input).expect("Failed to read line"); // Read a line from stdin
        let args: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect(); // Split input into words
        if args.is_empty() {
            println!("No usernames provided."); // Warn if no input
            return;
        }
        
        for username in args {
            self.login(username); // Log in each username
        }
        self.print_users(); // Print the results
    }

    // Function for a placeholder problem
    fn run_placeholder_problem(&self) {
        println!("This is a placeholder for another problem."); // Print placeholder message
    }

    fn is_valid_number(&self, number: i32) -> bool {
        // Placeholder validation logic: let's say valid numbers are between 1 and 100
        number >= 1 && number <= 100 // Return true if the number is valid
    }

    fn validate_number(&self) {
        loop {
            println!("Enter a number to validate (or 'exit' to quit):"); // Prompt for input
            let mut input = String::new(); // Create a mutable String for user input
            io::stdin().read_line(&mut input).expect("Failed to read line"); // Read user input
            let input = input.trim(); // Remove whitespace

            if input.eq_ignore_ascii_case("exit") { // Check if the user wants to exit
                break; // Exit the loop
            }

            match input.parse::<i32>() { // Try to parse the input as an integer
                Ok(number) => {
                    if self.is_valid_number(number) { // Validate the number
                        println!("{} is a valid number.", number); // Print success message
                    } else {
                        println!("{} is not a valid number.", number); // Print failure message
                    }
                }
                Err(_) => println!("Invalid input. Please enter a valid number or 'exit'."), // Handle parsing errors
            }
        }
        // Placeholder for number validation logic
    }
    
}

use std::io::{self, Write}; // Import input/output utilities

// The main function, entry point of the program
fn main() {
    let str = String::from("Hello, world!"); // Create a new String
    println!("{}", str);
    println!("Menu:"); // Print menu header
    let mut app = App::new(); // Create a new App instance
    for question in &app.questions {
        println!("{}. {}", question.id, question.text);
    }
    println!("4. GPUI demo: counter & list");
    println!("5. Simple Password Generator");
    println!("6. Color Picker Tool");
    println!("7. Notes List (not sticky)");
    println!("8. Todo App Demo");
    println!("9. Countdown / Alarm App");
    println!("10. Clipboard History Manager");
    println!("11. Log Viewer");
    println!("12. File Explorer UI Demo");
    println!("13. Command Palette Demo");
    println!("14. Hotkey Launcher (Spotlight-like)");
    println!("15. Markdown Previewer Demo");
    println!("16. Realtime Activity Feed Demo");
    println!("17. Image Viewer");
    println!("18. Multiplayer Cursor / Presence Demo");
    println!("19. Kanban Board Demo");
    println!("20. Pomodoro App Demo");
    println!("21. Sticky Notes App Demo");
    println!("22. Settings Panel UI");
    println!("23. Mini Music Player UI");
    println!("24. System Monitor Demo v1");
    println!("25. System Monitor Demo v2");
    println!("26. System Monitor Demo v3");
    print!("Enter the number of the problem to run: ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read line");
    let choice = choice.trim();

    match choice {
        "1" => app.run_user_login_counter(),
        "2" => app.validate_number(),
        "3" => app.run_placeholder_problem(),
        "4" => gpui_demo::run_gpui_demo(),
        // "5" => text_input_demo::run_text_input_example(),
        "6" => color_picker_demo::run_color_picker_demo(),
        "7" => input_component::run_input_component_demo(),
        // "8" => todo_app_demo::run_todo_app_demo(),
        // "9" => countdown_alarm_demo::run_countdown_alarm_demo(),
        // "10" => clipboard_history_demo::run_clipboard_history_demo(),
        // "11" => log_viewer_demo::run_log_viewer_demo(),
        // "12" => file_explorer_demo::run_file_explorer_demo(),
        // "13" => command_palette_demo::run_command_palette_demo(),
        // "14" => hotkey_launcher_demo::run_hotkey_launcher_demo(),
        // "15" => markdown_previewer_demo::run_markdown_previewer_demo(),
        // "16" => activity_feed_demo::run_activity_feed_demo(),
        // "17" => image_viewer_demo::run_image_viewer_demo(),
        // "18" => multiplayer_cursor_demo::run_multiplayer_cursor_demo(),
        // "19" => kanban_board_demo::run_kanban_board_demo(),
        // "20" => pomodoro_demo::run_pomodoro_demo(),
        // "21" => sticky_notes_demo::run_sticky_notes_demo(),
        // "22" => settings_panel_demo::run_settings_panel_demo(),
        // "23" => mini_music_player_demo::run_mini_music_player_demo(),
        // "24" => system_monitor_demo::run_system_monitor_demo(),
        // "25" => system_monitor_v2_demo::run_system_monitor_v2_demo(),
        // "26" => system_monitor_v3_demo::run_system_monitor_v3_demo(),
        _ => println!("Invalid choice."),
    }
}
