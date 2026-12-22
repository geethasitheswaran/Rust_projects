fn main() {
    let mut count=0;

    println!("Loops : ");
    let _runloop=loop{
        println!("Loops running");
        if count>5{
            println!("Loops ended");
            break;
        }
        count+=1;
    };

    println!("While loop : count {}",count);
    while count <10
    {
        println!("while loop running {}",count);
        count+=1;
    }

    count=count+10;
    for i in 0..count{
        println!("For loop running {}",i);
    }


}
