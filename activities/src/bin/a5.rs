// use std::ops::AddAssign;
// Topic: Looping using the loop statement
//
// Program requirements:
// * Display "1" through "4" in the terminal
//
// Notes:
// * Use a mutable integer variable
// * Use a loop statement
// * Print the variable within the loop statement
// * Use break to exit the loop

fn main() {
    let mut count = 1;
    const MAX_COUNT: i32 = 4;

    loop {
        println!("{}", count);
        if count == MAX_COUNT {
            break;
        }
        // count.add_assign(1);
        count += 1;
    }
}
