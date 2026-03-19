// Topic: Strings
//
// Requirements:
// * Print out the name and favorite colors of people aged 10 and under
//
// Notes:
// * Use a struct for a persons age, name, and favorite color
// * The color and name should be stored as a String
// * Create and store at least 3 people in a vector
// * Iterate through the vector using a for..in loop
// * Use an if expression to determine which person's info should be printed
// * The name and colors should be printed using a function
//

struct Person {
    name: String,
    age: i32,
    favorite_color: String,
}

impl Person {
    fn new(name: &str, age: i32, favorite_color: &str) -> Self {
        Self {
            name: name.to_owned(),
            age,
            favorite_color: favorite_color.to_owned(),
        }
    }
}

fn main() {
    let people = vec![
        Person::new("Garrett", 43, "Red"),
        Person::new("Jamie", 44, "Teal"),
        Person::new("Emilia", 9, "Blue"),
        Person::new("Jackson", 6, "Red"),
    ];

    for person in &people {
        if person.age <= 10 {
            println!(
                "name: {}, age: {}, favorite color: {}",
                person.name, person.age, person.favorite_color
            );
        }
    }
}
