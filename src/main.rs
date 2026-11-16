

fn main(){
    // let username:Option<String> = Some("adam".to_string());
    // let username:Option<String> = None;
    
    // match username {
    //     Some(u) => println!("Welcome, with username {}", u),
    //     None => println!("No username is found")
    // }

    let parse: Result<u32, _> = "42a".parse::<u32>();

    match parse {
        Ok(p) => println!("Parsed the string {}", p),
        Err(_) => println!("Not correct string")
    }

}