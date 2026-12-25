// #[derive(Debug, PartialEq, Copy, Clone)]
// enum ShirtColor {
//     Red,
//     Blue,
// }

// struct Inventory {
//     shirts: Vec<ShirtColor>,
// }

// impl Inventory {
//     fn giveaway(&self, user_pref: Option<ShirtColor>) -> ShirtColor {
//         user_pref.unwrap_or_else(|| self.most_stocked())
//     }

//     fn most_stocked(&self) -> ShirtColor {
//         let mut num_red = 0;
//         let mut num_blue = 0;

//         for color in &self.shirts {
//             match color {
//                 ShirtColor::Blue => num_blue += 1,
//                 ShirtColor::Red => num_red += 1,
//             }
//         }
//         if num_blue > num_red {
//             return ShirtColor::Blue;
//         } else {
//             return ShirtColor::Red;
//         }
//     }
// }

fn main() {
    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let mut borrows_mutably = || list.push(7);
    // let only_borrows = || println!("From closure: {list:?}");

    // println!("Before calling closure: {list:?}");
    // only_borrows();
    borrows_mutably();
    println!("After calling closure: {list:?}");
}

// fn main() {
//     let store = Inventory {
//         shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
//     };
//     let user_pref1 = Some(ShirtColor::Blue);
//     let giveaway1 = store.giveaway(user_pref1);
//     println!(
//         "the user with preferences {:?} gets {:?}",
//         user_pref1, giveaway1
//     );

//     let user_pref2 = None;
//     let giveaway2 = store.giveaway(user_pref2);
//     println!(
//         "the user with preferences {:?} gets {:?}",
//         user_pref2, giveaway2
//     );
// }
