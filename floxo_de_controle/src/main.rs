fn main() {
    let numero: i32 = 7;
    if numero < 5 {
        println!("A condição é verdadeira");
    } else {
        println!("A condição é falsa");
    }

    let novo_numero = 6;
    if novo_numero % 4 == 0 {
        println!("número é divisivel por 4");
    } else if novo_numero % 3 == 0 {
        println!("número é divisivel por 3");
    } else if novo_numero % 2 == 0 {
        println!("número é divisivel por 2");
    } else {
        println!("número não é divisivel por  4, 3, or 2");
    }

    let condicao = true;
    let numero_cond = if condicao {5} else {6};
    println!("O valor do numero é {numero_cond}");

    let mut contador = 0;

    let resultado = loop {

        contador += 1;

        if contador == 10{
            break contador * 2;
        }

    };

    println!("O resultado é: {resultado}");

    //Em loops aninhados vc pode por um rotulo para avisar quando encerrar o principal
    // rotulo: 'counting_up
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    //while
    let mut numero = 3;

    while numero != 0{
        println!("{numero}");
        numero -= 1;
    }

    println!("LIFTOFF!");

    let a =[10, 20, 30, 40, 50];
    let mut indice = 0;

    while indice < 5 {
        println!("O valor é {}", a[indice]);

        indice += 1;
    }

    // FOR
    for elemento in a {
        println!("O valor do elemento é {elemento}");
    }

    for numero in (1..4).rev(){
        println!("{numero}!");
    }


}//main
