fn main() {
    /*
    O tipo string str é primitivo(literal) e fica na fila
    o String abaixo fica na heap.
    É alocado um espaço de memoria para ela e podemos alterar seu tamanho e valor
    Isso é mais adequado quando vamos trabalhar com dados do usuario, embora seja em teoria mais lenta
    
    Literais sabemos seu conteudo em tempo de compilação
    Já esse valor String mutavel deixamos instrução para alocação em tempo de execução.

    Tempo de compilação = fila
    Tempo de execução = heap
    */
    
    //:: é um operador que nos permite indicar que o namespace desta função from, em particular, é o tipo String
    let mut s = String::from("Olá");

    // push_str() adiciona um literal à String
    s.push_str(", mundo!");
    
    println!("{}", s);

    // substituição simples, pois um numero tem valores simples que possui tamanho conhecido
    let x = 5;
    let y = x;
    
    println!("{y}");

    //Nesse caso aqui o texto vai para fila, onde tem um ponteiro que guarda o conteudo da string,
    //um tamanho e uma capacidade. No heap, é guardado o conteudo
    //Se chamar s1, da erro. s1 foi invalidado por s2 que tem agora a referencia a seu valor
    let s1 = String::from("texto");
    let s2 = s1;

    println!("{s2}");

    //Se nos quisermos uma copia profunda com os dados da heap temos que usar clone
    let v1 = String::from("texto");
    let v2 = v1.clone();
    println!("s1 = {}, s2 = {}", v1, v2);

    //Vamos ver mais detalhadamente abaixo:
    let t = String::from("exemplo sendo dropado");  // st entra em escopo.

    toma_posse(t);                  // move o valor de ts para dentro da função...
                                    // ... e ele não é mais válido aqui.

    let x = 5;                      // x entra em escopo.

    faz_uma_copia(x);               // x seria movido para dentro da função,
                                    // mas i32 é Copy, então está tudo bem em
                                   // usar x daqui para a frente.



    let ss1 = entrega_valor();           // entrega_valor move o valor retornado
                                        // para s1.

    println!("{ss1}");

    let ss2 = String::from("texto");     // s2 entra em escopo.

    let ss3 = pega_e_entrega_valor(ss2);  // s2 é movido para dentro da função
    println!("{ss3}"); 
                                        // pega_e_entrega_valor, que também
                                        // move o valor retornado para s3.



}

fn toma_posse(uma_string: String) { // uma_string entra em escopo.
    println!("{}", uma_string);
} // Aqui, uma_string sai de escopo, e o método `drop` é chamado. A memória que
  // guarda seus dados é liberada.

fn faz_uma_copia(um_inteiro: i32) { // um_inteiro entra em escopo.
    println!("{}", um_inteiro);
} // Aqui, um_inteiro sai de escopo. Nada de especial acontece.

fn entrega_valor() -> String {               // entrega_valor move o valor
                                             // retornado para dentro da função
                                             // que a chamou.

    let uma_string = String::from("olá");    // uma_string entra em escopo.

    uma_string                               // uma_string é retornada e movida
                                             // para a função que chamou
                                             // entrega_valor.
}

// pega_e_entrega_valor vai pegar uma String e retorná-la.
fn pega_e_entrega_valor(uma_string: String) -> String { // uma_string entra em
                                                        // escopo.

    uma_string  // uma_string é retornada e movida para a função que chamou
                // pega_e_entrega_valor.
}