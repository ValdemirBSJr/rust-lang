fn main() {
    /*
    Uma matriz nao é tão flexivel como um vetor
    Os vetores estão sempre na memoria (pilha)
    Se tiver duvida sobre se deve ou nao usar vetor. Use vetor

    Exemplo: Se voce quiser representar os meses do ano, use matrix, pois o valor nao vai mudar
    */
    let a = [1, 2, 3, 4, 5];

    let b: [i32; 5] = [1, 2, 3, 4, 5];

    let c = [3; 5];

    println!("{:?}", c);
    println!("{:#?}", b);

    let primeiro = a[0];
    let segundo = a[1];

    println!("{primeiro}");


}
