// Topic: Organizing similar data using structs
//
// Requirements:
// * Print the flavor of a drink and it's fluid ounces
//
// Notes:
// * Use an enum to create different flavors of drinks
// * Use a struct to store drink flavor and fluid ounce information
// * Use a function to print out the drink flavor and ounces
// * Use a match expression to print the drink flavor

enum DrinkFlavor {
    Cherry,
    Grape,
    Orange,
    Apple,
}

struct DrinkInfo {
    flavor: DrinkFlavor,
    fluid_ounce: f32,
}

impl DrinkInfo {
    fn new(flavor: DrinkFlavor, fluid_ounce: f32) -> Self {
        DrinkInfo {
            flavor,
            fluid_ounce,
        }
    }

    fn display(&self) {
        let flavor = match self.flavor {
            DrinkFlavor::Apple => "Apple",
            DrinkFlavor::Cherry => "Cherry",
            DrinkFlavor::Grape => "Grape",
            DrinkFlavor::Orange => "Orange",
        };

        println!("{} ounces of {} juice!", self.fluid_ounce, flavor);
    }
}

fn main() {
    let drink_info = DrinkInfo::new(DrinkFlavor::Orange, 4.0);
    drink_info.display();
}
