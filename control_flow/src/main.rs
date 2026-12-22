use std::io;
fn main() {
    println!("control flow :");
    let mut input=String::new();
    
    io::stdin().read_line(&mut input).expect("Failed to get input");

    let input=input.trim().parse().expect("Please enter true or false");
    if input==true {
        println!("Condition true");
    }
    else {
        println!("condition false");
    }

    let greeting:() = if input{
        println!("Good Evening");
    }
    else {
        println!("Hey Friend")
    };

    let binary=match input{
        true=>println!("entered input is true"),
        false=> println!("Entered input is false"),
    };
}
