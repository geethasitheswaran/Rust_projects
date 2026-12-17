#[allow(dead_code)]
//classic struct
struct Car{
    brand:String,
    year:u32,
    price:u32,
}


//tuple struct
struct Person(String,u8);
fn main() {
    let swift_car=Car{
        brand : String::from("swift"),
        year:2026,
        price:500000,
    };

    println!("car brand is {}",swift_car.brand);
    println!("car year is {}",swift_car.year);

    let person1=Person(String::from("Geetha"),25);
    println!("The person name is {:?}", person1.0);

    let Person(name,age)=person1;
    println!("Person name : {:?} and age : {:?}",name,age);
}

