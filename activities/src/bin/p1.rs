//
// Summary:
//   Create a command line bills/expenses manager that runs
//   interactively. This mini project brings together many of
//   the concepts learn thus far into a single application.
//
//   The user stories/requirements are split into stages.
//   Fully implement each stage as a complete working program
//   before making changes for the next stage. Leverage the
//   compiler by using `cargo check --bin p1` when changing
//   between stages to help identify adjustments that need
//   to be made.
//
// User stories:
// * Stage 1:
//   - I want to add bills, including the name and amount owed.
//   - I want to view existing bills.
// * Stage 2:
//   - I want to remove bills.
// * Stage 3:
//   - I want to edit existing bills.
//   - I want to go back if I change my mind.
//
// Tips:
// * Use the loop keyword to create an interactive menu.
// * Each menu choice should be it's own function, so you can work on the
//   the functionality for that menu in isolation.
// * A vector is the easiest way to store the bills at stage 1, but a
//   hashmap will be easier to work with at stages 2 and 3.
//
use std::{collections::HashMap, io};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, EnumIter)]
enum Command {
    Add,
    View,
    Remove,
    Edit,
}

fn get_input(prompt: &str) -> Option<String> {
    println!("{prompt}");
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).ok()?;
    Some(buffer.trim().to_owned())
}

impl Command {
    fn from_input(input: &str) -> Option<Self> {
        match input {
            "add" => Some(Self::Add),
            "view" => Some(Self::View),
            "remove" => Some(Self::Remove),
            "edit" => Some(Self::Edit),
            _ => None,
        }
    }

    fn run(&self, bill_records: &mut BillRecords) {
        match self {
            Self::Add => bill_records.add_record(),
            Self::View => bill_records.view_records(),
            Self::Remove => bill_records.remove_record(),
            Self::Edit => bill_records.edit_record(),
        };
    }
}

#[derive(Clone)]
struct BillRecord {
    name: String,
    amount: f64,
}

impl BillRecord {
    fn new(name: String, amount: f64) -> Self {
        Self { name, amount }
    }
}

struct BillRecords {
    bills: HashMap<String, BillRecord>,
}

impl BillRecords {
    fn new() -> Self {
        Self {
            bills: HashMap::new(),
        }
    }

    fn add_record(&mut self) {
        let name = get_input("Enter bill name: ").unwrap_or(String::from("New Bill"));
        let amount = get_input("Enter bill amount: ").unwrap_or(String::from("0.0"));

        let record = BillRecord::new(name, amount.parse().unwrap());

        self.bills.insert(record.name.clone(), record);
    }

    fn view_records(&self) {
        for bill in self.bills.values() {
            println!("Name: {}, Amount: {}", bill.name, bill.amount);
        }
    }

    fn edit_record(&mut self) {
        let Some(prev_name) = get_input("Enter the name of the bill to edit: ") else {
            println!("invalid input");
            return;
        };

        let Some(BillRecord { amount, .. }) = self.bills.get(&prev_name).cloned() else {
            println!("no bill record found");
            return;
        };

        let name = get_input(&format!("Enter a name ({}): ", prev_name.to_string()))
            .unwrap_or_else(|| prev_name.clone());

        let amount = loop {
            let Some(input) = get_input(&format!("Enter amount ({}): ", amount)) else {
                continue;
            };
            match input.parse() {
                Ok(val) => break val,
                Err(_) => println!("value must be a number"),
            }
        };

        let confirm_update = get_input(&format!(
            "Confirm update to {} with amount {} (Y/n): ",
            name, amount
        ));

        match confirm_update.as_deref() {
            Some("N") | Some("n") => return,
            _ => {}
        };

        if name != prev_name {
            self.bills.remove(&name);
        }

        self.bills.insert(name.clone(), BillRecord { name, amount });
    }

    fn remove_record(&mut self) {
        let Some(name) = get_input("Enter the name of the bill to remove: ") else {
            println!("invalid input");
            return;
        };

        self.bills.remove(&name);
    }
}

fn main() {
    let mut bill_records = BillRecords::new();

    loop {
        println!("Menu\n");
        for (num, cmd) in Command::iter().enumerate() {
            println!("{num}. {:?}", cmd);
        }

        let Some(user_input) = get_input("Please make a selection\n") else {
            println!("invalid input");
            continue;
        };

        let Some(cmd) = Command::from_input(&user_input.to_lowercase()) else {
            println!("invalid command");
            continue;
        };

        cmd.run(&mut bill_records);
    }
}
