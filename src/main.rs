#[derive(Debug)]

enum UsState{
    Alabma,
    Alaska,
}

enum Coin{
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin:Coin)->u8{
    match coin{
        Coin::Penny=>1,
        Coin::Nickel=>5,
        Coin::Dime=>10,
        Coin::Quarter(state)=>{
            println!("State quarter from {state:?}");
            25
        }
    }
}

fn main(){
    let myCoin = Coin::Quarter(UsState::Alabma);
    let value = value_in_cents(myCoin);
    println!("Value : {value} cents")
}