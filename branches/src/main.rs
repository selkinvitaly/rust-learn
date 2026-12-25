fn main() {
    println!("{}", fib(6));
}

fn fib(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n - 1) + fib(n - 2),
    }
}

// fn fib(n: i32) -> i64 {
//     if n == 0 {
//         return 0;
//     }
//     let mut a = 0;
//     let mut b = 1;
//     for _ in 2..=n {
//         let temp = a + b;
//         a = b;
//         b = temp;
//     }
//     b
// }

// fn fib(n: i32) -> i64 {
//     if n == 0 {
//         return 0;
//     }
//     if n == 1 {
//         return 1;
//     }
//     return fib(n - 1) + fib(n - 2);
// }

// fn fib(n: i32) -> i64 {
//     if n == 0 {
//         return 0;
//     }

//     let mut a: i64 = 0;
//     let mut b: i64 = 1;
//     let mut count = 2;

//     while count <= n {
//         let temp = a + b;
//         a = b;
//         b = temp;
//         count += 1;
//     }

//     return b;
// }

// fn main() {
//     let far: f64 = 60.0;
//     let far: f64 = converter(far);
//     println!("{far}");
// }

// fn converter(f: f64) -> f64 {
//     return (f - 32.0) / 1.8;
// }

// ====================
// fn main() {
//     for number in (1..4).rev() {
//         println!("{number}!");
//     }
//     println!("LIFTOFF!!!");
// }
