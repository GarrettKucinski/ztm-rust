// Topic: Implementing functionality with the impl keyword
//
// Requirements:
// * Print the characteristics of a shipping box
// * Must include dimensions, weight, and color
//
// Notes:
// * Use a struct to encapsulate the box characteristics
// * Use an enum for the box color
// * Implement functionality on the box struct to create a new box
// * Implement functionality on the box struct to print the characteristics

#[derive(Debug)]
enum BoxColor {
    Red,
    Blue,
    Orange,
}

struct Dimensions {
    height: i32,
    width: i32,
    depth: i32,
}

struct ShippingBox {
    dimensions: Dimensions,
    color: BoxColor,
    weight: f32,
}

impl ShippingBox {
    fn new(dimensions: Dimensions, color: BoxColor, weight: f32) -> Self {
        Self {
            dimensions,
            color,
            weight,
        }
    }

    fn print_box_info(&self) {
        let ShippingBox {
            dimensions,
            weight,
            color,
        } = self;

        let Dimensions {
            width,
            height,
            depth,
        } = dimensions;

        println!(
            "Box Dimensions: {width} x {height} x {depth}, Weight: {weight}, Color: {color:#?}"
        );
    }
}

fn main() {
    let dimensions = Dimensions {
        height: 4,
        width: 5,
        depth: 10,
    };
    let shipping_box = ShippingBox::new(dimensions, BoxColor::Red, 50.0);

    shipping_box.print_box_info();
}
