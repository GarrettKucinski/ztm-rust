// Topic: Ownership
//
// Requirements:
// * Print out the quantity and id number of a grocery item
//
// Notes:
// * Use a struct for the grocery item
// * Use two i32 fields for the quantity and id number
// * Create a function to display the quantity, with the struct as a parameter
// * Create a function to display the id number, with the struct as a parameter

struct GroceryItem {
    quantity: i32,
    id: i32,
}

impl GroceryItem {
    fn new(quantity: i32, id: i32) -> Self {
        GroceryItem { quantity, id }
    }
}

fn print_item_quantity(item: &GroceryItem) {
    println!("{}", item.quantity);
}

fn print_item_id(item: &GroceryItem) {
    println!("{}", item.id);
}

fn main() {
    let item = GroceryItem::new(4, 8);

    print_item_id(&item);
    print_item_quantity(&item);
}
