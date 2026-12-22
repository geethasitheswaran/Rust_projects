use std::fs::File;
fn main() {
    let fruits=vec!["orange","apple","banana"];
    let fruit=fruits.get(1);
    println!("{:?}",fruit);

    let fruit=fruits.get(5);
    println!("{:?}",fruit);

    println!("Using match : ");
    //let f=File::open("hello.txt");

    // let f=match f{
    //     Ok(file)=>file,
    //     Err(error)=>panic!("File not found error : {:?}",error),
    // };

    println!("using unwrap : ");
    //let f=File::open("hello.txt").unwrap();
    println!("using expect : ");
    let f=File::open("hello.txt").expect("File path not found");
}
