fn main() {
    //let tup: (i32, f64, u8) = (500, 6.4, 1); //pode ser explicito assim
    let tup = (500, 6.4, 1);
    let (x, y, z) = tup;

    println!("O valor de y é {y}");

    let x: (i32, f64, u8) = (100, 3.14, 2);
    let dois = x.2;
    println!("x = {dois}");
}
