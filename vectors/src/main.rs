// fn vc() {
//     let v = vec![1, 2, 3, 4, 5];

//     let third: &i32 = &v[2];
//     println!("The third element is {third}");

//     let third: Option<&i32> = v.get(2);
//     match third {
//         Some(third) => println!("The third element is {third}"),
//         None => println!("There is no third element."),
//     }
// }

fn str() {
    // let mut s1 = String::from("foo");
    // let s2 = "bar";
    // s1.push_str(s2);
    // println!("s2 is {s2}");
    let s1 = String::from("Hello, ");
    let s2 = String::from("world");
    let s3 = String::from("!");
    let s4 = s1 + &s2 + &s3; // note s1 has been moved here and can no longer be used
    println!("s4 is {s4}");
}

fn main() {
    str()
    // vc()
}
