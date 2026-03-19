// Topic: Map combinator
//
// Requirements:
// * Given a user name, create and print out a User struct if the user exists
//
// Notes:
// * Use the existing find_user function to locate a user
// * Use the map function to create the User
// * Print out the User struct if found, or a "not found" message if not

#[derive(Debug)]
struct User {
    user_id: i32,
    name: String,
}

/// Locates a user id based on the name.
fn find_user(name: &str) -> Option<i32> {
    let name = name.to_lowercase();
    match name.as_str() {
        "sam" => Some(1),
        "matt" => Some(5),
        "katie" => Some(9),
        _ => None,
    }
}

fn print_user(user: Option<User>) {
    match user {
        Some(found_user) => println!("{:?}", found_user),
        None => println!("user not found"),
    }
}

fn main() {
    let user1 = "Garrett";
    let user2 = "Sam";

    let found_user = find_user(user1).map(|user_id| User {
        name: user1.to_owned(),
        user_id,
    });

    let found_user2 = find_user(user2).map(|user_id| User {
        name: user2.to_owned(),
        user_id,
    });

    print_user(found_user);
    print_user(found_user2);
}
