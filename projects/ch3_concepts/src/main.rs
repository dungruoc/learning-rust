
fn tuple_exampe() {
    let tup = (500, 6.4, true);
    let (x, y, z) = tup;

    println!("x: {x}, y: {y}, z: {z}");

    println!("the second element is {0}", tup.1);
}

fn array_example() {
    let a = [3; 5];
    println!("a0: {0}, a1: {1}", a[0], a[1]);
}

fn five() -> i32 {
    5
}

fn count_mul(count: i32, step: i32) -> i32 {
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == count {
            break counter * step;
        }
    }
}

fn loop_array() {
    let a = [1, 2, 3, 4, 5];

    for element in a {
        println!("the value is {element}");
    }
}

fn loop_range() {
    for number in (1..4).rev() {
        println!("{number}!");
    }
}

fn main() {
    let x = 5;
    println!("the value of x is {x}"); // OK
    // x = 6; // KO
    // println!("the new value of x is {x}");

    let mut y = 5; // mutable variable
    println!("the value of y is {y}");
    y = 6; // OK
    println!("the new value of y is {y}");

    // shadowing
    let x = x + 1;
    {
        let x = x * 2;
        println!("the value of x in inner scope is {x}");
    }
    println!("the value of x in outer scope is {x}");

    tuple_exampe();
    array_example();

    let y = five();
    println!("y = {y}");

    let result = count_mul(12, 3);
    println!("result = {result}");

    loop_array();
    loop_range();
}
