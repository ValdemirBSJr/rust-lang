/*
Voce pode fazer assim como a primeira forma onde voce pega o valor de s1 e passa completo
ou voce pode fazer da segunda forma mais eficiente, passando apenas a referencia ao valor

Podemos fazer isso com borrowing (empréstimo), como usamos o & (referencia), ele aponta para o
valor mas nao possui o valor, quando termina a funcao, ele não a destroi, devolve para o dono 
(nesse caso o main)

E podemos mudar um valor referenciado? Sim, mas da forma abaixo (terceiro), se rodarmos só como 
abaixo, dá erro:
fn main() {
    let s = String::from("texto");

    modifica(&s);
}

fn modifica(uma_string: &String) {
    uma_string.push_str(" longo");
}

Mas referências mutáveis possuem uma grande restrição: você só pode ter 
uma referência mutável para um determinado dado em um determinado escopo. 
Este código vai falhar:    

let mut s = String::from("texto");

let r1 = &mut s;
let r2 = &mut s;

Para poder fazer isso, você terá que mudar o escopo, isso permite 
múltiplas referências mutáveis, mas não simultâneas:

let mut s = String::from("texto");

{
    let r1 = &mut s;

} // aqui r1 sai de escopo, então já podemos criar uma nova referência sem
  // problema nenhum.

let r2 = &mut s;



*/
fn main() {
    let v1 = String::from("texto");

    let (v2, tamanho) = calcula_tamanho_primeira(v1);

    println!("O tamanho de '{}' é {}", v2, tamanho);

    // segunda mandeira melhor
    let r1 = String::from("referência ao texto");

    let tamanho_ref = calcula_tamanho_segunda(&r1);

    println!("O tamanho de '{}' é {}", r1, tamanho_ref);

    let mut s3 = String::from("Valor inicial.");

    println!("{}", s3);

    modifica_terceiro(&mut s3);

    println!("{}", s3);


}

fn calcula_tamanho_primeira(v: String) -> (String, usize) {
    let tamanho = v.len();

    (v, tamanho)
}

fn calcula_tamanho_segunda(r: &String) -> usize {
    // Aqui, r sai de escopo. Mas como ela não possui o valor a que se refere, nada acontece
    r.len()
}

fn modifica_terceiro(uma_string: &mut String) {
    uma_string.push_str(" Agora acrescido");
}