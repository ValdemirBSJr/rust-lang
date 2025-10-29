fn main() {
    let s = String::from("texto longo");

    let texto = &s[0..5];
    let longo = &s[6..11];

    println!("{} {}",texto, longo);

    let palavra_encontrada = pega_primeira_palavra(&s);

    println!("{}", palavra_encontrada);
}

fn pega_primeira_palavra(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    // se nao achar espaço, retorna a slice inteira 
    &s[..]
}
