// Topic: Advanced match
//
// Requirements:
// * Print out a list of tickets and their information for an event
// * Tickets can be Backstage, Vip, and Standard
// * Backstage and Vip tickets include the ticket holder's name
// * All tickets include the price
//
// Notes:
// * Use an enum for the tickets with data associated with each variant
// * Create one of each ticket and place into a vector
// * Use a match expression while iterating the vector to print the ticket info
//

enum Tickets {
    Backstage { name: String, price: f32 },
    Vip { name: String, price: f32 },
    Standard { price: f32 },
}

fn main() {
    let tickets = vec![
        Tickets::Backstage {
            name: String::from("Garrett"),
            price: 50.0,
        },
        Tickets::Vip {
            name: String::from("Emilia"),
            price: 100.0,
        },
        Tickets::Standard { price: 30.0 },
    ];

    for ticket in tickets {
        match ticket {
            Tickets::Backstage { name, price } => {
                println!("this Backstage ticket belongs to {name} and costs {price}")
            }
            Tickets::Vip { name, price } => {
                println!("this Vip ticket belongs to {name} and costs {price}")
            }
            Tickets::Standard { price } => println!("this standard ticket costs {price}"),
        }
    }
}
