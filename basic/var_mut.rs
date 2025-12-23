fn main() {
    let mut x = 5;
    println!("X is Immutable version : {}",x);
    x = 6;
    println!("X is Mutable version : {}",x);
    
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("{}", THREE_HOURS_IN_SECONDS);

    let y = 10;
    let y = y + 10;
    {
        let y = y * 2;
        println!("The value inner scope is {}", y);
    };
    println!("The value y is {}", y);

    let spaces: &str = "   ";
    println!("{}", spaces.len());
}