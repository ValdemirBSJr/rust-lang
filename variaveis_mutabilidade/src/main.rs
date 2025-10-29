fn main() {
    //assim dará erro pois nao é mutavel:
    //let x = 5;
    let mut x = 5;
    println!("O valor de x é: {x}");
    x = 6;
    println!("O valor de x é: {x}");

    //Constante sao diferentes. variaveis podem ou nao ser mutaveis, constantes sempre sao inaveriaveis
    const TRES_HORAS_EM_SEGUNDOS: u32 = 60 * 60 * 3;
    println!("Quanto é 3 horas em segundos: -> {}", TRES_HORAS_EM_SEGUNDOS);



    //Sombreamento para poder usar a mesma variavel
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("O valor de X no interior do scopo é: {x}");
    }

    println!("O valor de X é: {x}");
}
