
const PI_VALUE : f32 = 3.14;

fn main() {
    let mut x = 5;
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");
    println!("The value of the pi is {PI_VALUE}");

    // Shadowing

    let x = x+2;
    {
        let x = x * 6;
        println!("The value of x inside the scope is {x}");
    }
    println!("The value of the x outside the scope is post shdowing is {x}");

    // You can't change the type of the mutable variable.
    // But with the help of shadowning you can use the same variable name with the different type.
    
    let spaces = "    ";
    let spaces = spaces.len();

    println!("The length of the spaces is {spaces}");
}
