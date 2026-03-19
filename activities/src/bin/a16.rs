// Topic: Option
//
// Requirements:
// * Print out the details of a student's locker assignment
// * Lockers use numbers and are optional for students
//
// Notes:
// * Use a struct containing the student's name and locker assignment
// * The locker assignment should use an Option<i32>

struct Student {
    name: String,
    locker_assignment: Option<i32>,
}

impl Student {
    fn new(name: String, locker_assignment: Option<i32>) -> Self {
        Self {
            name,
            locker_assignment,
        }
    }
}

fn main() {
    let student = Student::new(String::from("Garrett"), Some(77));

    match student.locker_assignment {
        Some(assignment) => println!("{} has locker {assignment}", student.name),
        None => println!("This student does not have a locker yet"),
    }
}
