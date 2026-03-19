// Topic: HashMap
//
// Requirements:
// * Print the name and number of items in stock for a furniture store
// * If the number of items is 0, print "out of stock" instead of 0
// * The store has:
//   * 5 Chairs
//   * 3 Beds
//   * 2 Tables
//   * 0 Couches
// * Print the total number of items in stock
//
// Notes:
// * Use a HashMap for the furniture store stock

use std::collections::HashMap;
use std::fmt;

#[derive(Eq, PartialEq, Hash)]
enum Furniture {
    Chair,
    Bed,
    Table,
    Couch,
}

impl fmt::Display for Furniture {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            Furniture::Chair => "Chair",
            Furniture::Bed => "Bed",
            Furniture::Couch => "Couch",
            Furniture::Table => "Table",
        };
        write!(f, "{}", name)
    }
}

fn print_furniture_inventory(item: &Furniture, count: &i32) {
    let count = if *count == 0 {
        "out of stock".to_owned()
    } else {
        count.to_string()
    };

    println!("item: {item}, count: {count}");
}

fn main() {
    let mut furniture_map = HashMap::new();

    furniture_map.insert(Furniture::Chair, 5);
    furniture_map.insert(Furniture::Bed, 3);
    furniture_map.insert(Furniture::Table, 2);
    furniture_map.insert(Furniture::Couch, 0);

    let mut total_inventory = 0;
    for (item, count) in furniture_map.iter() {
        total_inventory += count;
        print_furniture_inventory(item, count);
    }

    println!("{total_inventory}")
}
