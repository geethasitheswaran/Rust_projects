fn main() {
    println!("{}",last_char(String::from("")));
}

fn last_char(str: String)->char{
    println!("Received value : {}",str);
    let result = str.chars().next_back();
    println!("{:?}", result);
    
    str.chars().next_back().unwrap_or('x')
}
