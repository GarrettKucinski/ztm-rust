// Topic: Testing
//
// Requirements:
// * Write tests for the existing program to ensure proper functionality.
//
// Notes:
// * Create at least two test cases for each function.
// * Use `cargo test` to test the program.
// * There are intentional bugs in the program that need to be fixed.
//   * Check the documentation comments for the functions to
//     determine how the they should operate.

/// Ensures n is >= lower and <= upper.
fn clamp(n: i32, lower: i32, upper: i32) -> i32 {
    if n < lower {
        lower
    } else if n > upper {
        upper
    } else {
        n
    }
}

/// Divides a and b.
fn div(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        return None;
    }

    Some(a / b)
}

/// Takes two strings and places them immediately one after another.
fn concat(first: &str, second: &str) -> String {
    format!("{}{}", first, second)
}

fn main() {}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn clamp_lower() {
        let expected = 8;
        let result = clamp(2, 8, 10);

        assert_eq!(result, expected);
    }

    #[test]
    fn clamp_upper() {
        let expected = 6;
        let result = clamp(7, 4, 6);

        assert_eq!(result, expected);
    }

    #[test]
    fn clamp_equal_lower() {
        let expected = 6;
        let result = clamp(6, 6, 8);

        assert_eq!(result, expected);
    }

    #[test]
    fn clamp_equal_upper() {
        let expected = 6;
        let result = clamp(6, 1, 6);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_concat() {
        let a = "l33t";
        let b = "c0d3";
        let expected = format!("{}{}", a, b);
        let result = concat(a, b);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_divide_with_zero() {
        let expected = None;
        let result = div(9, 0);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_divide() {
        let expected = Some(3);
        let result = div(9, 3);

        assert_eq!(result, expected);
    }
}
