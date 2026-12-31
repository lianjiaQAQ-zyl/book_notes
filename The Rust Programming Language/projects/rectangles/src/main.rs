struct Rectangle{
    height: u32,
    width: u32,
}

fn area(rec: &Rectangle) -> u32 {
    rec.height * rec.width
}
fn main() {
    let rec = Rectangle {
        height: 2,
        width: 4,
    };
    println!("The area is {}", area(&rec));
}
