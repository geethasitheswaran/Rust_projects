fn main() {
    println!("Compound Data type : Array");
    let arr=[1,5,10];
    println!("1st element is {}",arr[0]);
    println!("last element is {}",arr[2]);

    println!("Compound Data type : Tuple");
    let tup=(5u8,"geetha",true);
    println!("1st element is {}",tup.0);
    println!("last element is {}",tup.2);

    print!("value : {}",["geetha"][0]);
    //["geetha"] -> array contain one data 
    //[0]-> 0 th index
    //print!("value : {}",["geetha"][1]); panic


}
