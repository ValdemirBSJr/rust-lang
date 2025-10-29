use std::io; //biblioteca padrao para ler o input do usuario
use rand::Rng; //numeros aleatorios
use std::cmp::Ordering; //lib para Ordenar fluxo em braços

fn main(){
    println!("Adivinhe um número!");

    let numero_secreto = rand::rng().random_range(1..= 100);

    //println!("O número secreto é {numero_secreto}");

   loop {

        println!("Por favor, digite um número");

        /* mut é de mutavel, pode declarar sem ele mas vira um imputavel
           let bananas = 5; */
        let mut palpite = String::new();

        io::stdin()
            .read_line(&mut palpite)
            .expect("Falha ao ler a linha.");

        //converte string para int com sombreamento, na verdade mudamos um tipo para outro e mantemos o valor
        //let palpite: u32 = palpite.trim().parse().expect("Deve vir um número!");

        //Assim ele ignora o erro e nao trava o programa continua
        // o match aqui é uma expressão para lidar com o erro
        let palpite: u32 = match palpite.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Não é um numero válido. Continuando...");
                continue;
            }
        };

        println!("Seu número: {palpite}");    

        match palpite.cmp(&numero_secreto){
            Ordering::Less => println!("Muito baixo!"),
            Ordering::Greater => println!("Muito alto!"),
            Ordering::Equal => {
                println!("Acertô, miseravii!");
                break;
            }
        }

        println!("Continuar? [s/n]");
        let mut opcao = String::new();

        io::stdin()
            .read_line(&mut opcao)
            .expect("Erro na coleta de opção.");

        //if opcao.trim().to_lowercase() == "n" {
        //    println!("Saindo!");
        //    break;
        //}

        match opcao.trim().to_lowercase().as_str(){

            "s" | "sim"  => {
                println!("OK, Continuando o jogo...");
            },

            "n" => {
                println!("Saindo!");
                break; // sai do jogo
            },

            _ => {
                // O _ é um "catch-all" para qualquer outra coisa
                println!("Opção inválida! Por favor, digite 's' ou 'n'.");
            },

        }// match opcao

} //loop

println!("Número sorteado: {}", numero_secreto);

}