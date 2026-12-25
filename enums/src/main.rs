enum IpAddrKind {
    V4,
    V6,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body would be defined here
    }
}

fn main() {
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    // let sum = x + y;
    let sum = match y {
        None => 0,
        Some(s) => s + x,
    };

    // let some_number = Some(5);
    // let some_char = Some('e');
    // let absent_number: Option<i32> = None;
    // println!("{some_number:#?}");

    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    let m = Message::Write(String::from("hello"));
    m.call();

    println!("Hello, world!");
}
