// Topic: Working with an enum
//
// Program requirements:
// * Prints the name of a color to the terminal
//
// Notes:
// * Use an enum with color names as variants
// * Use a function to print the color name
// * The function must use the enum as a parameter
// * Use a match expression to determine which color
//   name to print

enum ColorName {
    Red,
    Green,
    Blue,
    Violet,
    Turqoise,
}

fn print_color(color: ColorName) {
    match color {
        ColorName::Red => println!("Red"),
        ColorName::Green => println!("Green"),
        ColorName::Violet => println!("Violet"),
        ColorName::Blue => println!("Blue"),
        ColorName::Turqoise => println!("Turqoise"),
    }
}

fn main() {
    print_color(ColorName::Turqoise);
}
