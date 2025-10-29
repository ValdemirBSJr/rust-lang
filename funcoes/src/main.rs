fn main() {
    println!("Hello, world!");

    outra_funcao();
    retorna_numero(5);
    pega_duas_infos(6, 'h');

    //expressão. Se voce colocar um ";" na ultima linha, voce a transforma em instrução e ela nao retornara um valor
    let y = {
        let x = 3;
        x + 1
    };

    println!("O valor de y é: {y}");

    let five = cinco();
    println!("O valor de five é {five}");

    let soma: i32 = soma_um(10);
    println!("O valor somado dá {soma}");
}

fn outra_funcao(){
    println!("Outra função");
}

fn retorna_numero(x: i64){
    println!("O valor do numero é: {x}");
}

fn pega_duas_infos(valor: i32, valor_c: char){
    println!("Os 2 valores são respectivamente: {valor} e {valor_c}");
}

fn cinco() -> i32{
    // o numero aqui é uma expressao
    5
}

fn soma_um(x: i32) -> i32{
    x + 1 //se por um ";" resulta em erro
}
