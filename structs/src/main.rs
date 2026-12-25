struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
    // println!("output: {}", subject);
}

// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: i64,
// }

// struct Color(i32, i32, i32);
// struct Point(i32, i32, i32);

// fn main() {
//     let black = Color(0, 0, 0);
//     let origin = Point(0, 0, 0);
//     let Point(x, _, z) = origin;
//     let Color(_, y, _) = black;
//     println!("{} {} {}", x, y, z);
// }

// fn main() {
//     let user1 = User {
//         active: true,
//         username: String::from("someuser@example.com"),
//         email: String::from("mailbox@example.com"),
//         sign_in_count: 1,
//     };

//     let user2 = User {
//         email: String::from("another@example.com"),
//         ..user1
//     };

//     println!("Hello, world! {}, {}", user1.email, user1.sign_in_count);
// }
