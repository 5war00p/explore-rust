const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

/**
 * Common Programming Concepts
 * */
fn main() {
    // mutable
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // const
    println!("The value of THREE_HOURS_IN_SECONDS: {THREE_HOURS_IN_SECONDS}");

    // shadowing
    let y = 5;

    let y = y + 1;

    {
        let y = y * 2;
        println!("The value of y in the inner scope is: {y}");
    }

    println!("The value of y is: {y}");

    // shadowing allows to reassign with different data type
    let spaces = "   ";
    println!("The value of spaces is: {spaces}");

    let spaces = spaces.len();

    println!("The value of spaces is: {spaces}");

    // tuple
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    let (_x, y, _z) = tup;

    println!("The value of y and x is: {y} {0}", tup.0);

    // array
    let _a: [i32; 5] = [1, 2, 3, 4, 5];

    // same value (3) for all 5 elements
    let a = [3; 5];

    let _first = a[0];
    let _second = a[1];

    let t = ([1; 2], [3; 4]);
    let (a, _b) = t;
    println!("{}", a[0] + t.1[0]);

    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {number}");



    another_function(5);
    println!(
        "{}",
        another_function({
            let y = 1;
            y + 1
        })
    );
}

fn another_function(x: i32) -> i32 {
    println!("The value of x is: {x}");
    let number = 3;

    if number != 0 && number > 0 {
        println!("number was three");
    }

    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }

    for number in a {
        println!("the value is: {number}");
    }

    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");

    return x;
}
