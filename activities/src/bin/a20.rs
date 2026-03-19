// Topic: User input
//
// Requirements:
// * Verify user input against pre-defined keywords
// * The keywords represent possible power options for a computer:
//   * Off
//   * Sleep
//   * Reboot
//   * Shutdown
//   * Hibernate
// * If the user enters one of the keywords, a message should be printed to
//   the console indicating which action will be taken
//   * Example: If the user types in "shutdown" a message should display such
//     as "shutting down"
// * If the keyword entered does not exist, an appropriate error message
//   should be displayed
//
// Notes:
// * Use an enum to store the possible power states
// * Use a function with a match expression to print out the power messages
//   * The function should accept the enum as an input
// * Use a match expression to convert the user input into the power state enum
// * The program should be case-insensitive (the user should be able to type
//   Reboot, reboot, REBOOT, etc.)

use std::io;

enum PowerStatus {
    Off,
    Sleep,
    Reboot,
    Shutdown,
    Hibernate,
}

impl PowerStatus {
    fn new(state: &str) -> Option<PowerStatus> {
        let state = match state.trim().to_lowercase().as_str() {
            "off" => Some(PowerStatus::Off),
            "sleep" => Some(PowerStatus::Sleep),
            "reboot" => Some(PowerStatus::Reboot),
            "shutdown" => Some(PowerStatus::Shutdown),
            "hibernate" => Some(PowerStatus::Hibernate),
            _ => None,
        };

        state
    }
}

fn output_power_status(status: PowerStatus) {
    match status {
        PowerStatus::Off => println!("power is off"),
        PowerStatus::Sleep => println!("going to sleep"),
        PowerStatus::Reboot => println!("rebootting..."),
        PowerStatus::Shutdown => println!("shuttting down..."),
        PowerStatus::Hibernate => println!("activating hibernation mode..."),
    }
}

fn main() {
    let mut buffer = String::new();
    let user_input_status = io::stdin().read_line(&mut buffer);

    if user_input_status.is_ok() {
        match PowerStatus::new(buffer.trim()) {
            Some(status) => output_power_status(status),
            None => println!("invalid power state"),
        }
    } else {
        println!("failed to read input, try again");
    }
}
