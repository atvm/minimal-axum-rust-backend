struct Person {
    age: u32,
    name: String
}

fn main(){
    let adam = Person{
        age: 32,
        name: "Adam".to_string()
    };

    // println!("Hello {adam.name}"); // error can not access struct names directly in formated strin
    println!("Hello {}, you are {} years old", adam.name, adam.age);
}