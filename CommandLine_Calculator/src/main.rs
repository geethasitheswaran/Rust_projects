use std::io;
fn add(a:f64,b:f64) -> f64{
    a+b
}

fn sub(a:f64,b:f64) -> f64{
    a-b
}

fn multiplication(a:f64,b:f64)->f64{
    a*b
}

fn division(a:f64,b:f64)->Option<f64>
{
    if b==0.0
    {
        None
    }
    else {
        Some(a/b)
    }
}

fn read_valid_number(message:&str)->f64{
    loop{
        println!("{}",message);

        let mut input=String::new();

        io::stdin().read_line(&mut input).expect("Failed to read input");

        match input.trim().parse::<f64>(){
            Ok(number) => return number,
            Err(_) => println!("Invalid input! Please enter valid input"),
        }
    }
}

fn main() {
     loop {
        println!("\n===== RUST CALCULATOR =====");
        println!("1. Addition");
        println!("2. Subtraction");
        println!("3. Multiplication");
        println!("4. Division");
        println!("5. Exit");

        println!("\nEnter your choice:");

        let mut choice = String::new();

        io::stdin().read_line(&mut choice)
            .expect("Failed to read input");

        match choice.trim(){
            "1"|"2"|"3"|"4" =>{
                let num1=read_valid_number("Enter 1st number : ");
                let num2=read_valid_number("Enter 2nd number : ");

                match choice.trim(){
                    "1"=>println!("Result : {}", add(num1,num2)),
                    "2"=>println!("Result : {}",sub(num1,num2)),
                    "3"=>println!("Result : {}",multiplication(num1,num2)),
                    "4"=> match division(num1,num2){
                        Some(result)=> println!("Result : {}",result),
                        None=>println!("Error: Cannot divide by zero!"),
                    },
                    _ =>unreachable!(),
                }
            }
            "5" =>{
                println!("Thank you for using Rust Calculator!");
                break;
            }
             _ => println!("Invalid choice! Please select 1 to 5."),
        }
    }
}
