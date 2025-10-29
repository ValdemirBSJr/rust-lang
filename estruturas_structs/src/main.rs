/*
um struct é como os atributos de dados de um objeto.

*/

fn main() {
    // a trait derive(Debug) serve para eu sinalizar que quero printar o valor da struct completo pro print
    // nao onera processameto a menos que voce precise retornar com print ou log para algo mas é seguro e recomendado usar
    // caso precise proteger info sensivel, veja protege_info_struct
    #[derive(Debug)]
    struct Usuario {
        nome: String,
        email: String,
        sign_in_count: u64,
        ativo: bool,
    }

    let usuario1 = Usuario {
        email: String::from("alguem@exemplo.com"),
        nome: String::from("algumNome123"),
        sign_in_count: 1,
        ativo: true,
    };

    println!("{}", usuario1.email);

    let mut usuario2 = Usuario {
        email: String::from("alguem2@exemplo.com"),
        nome: String::from("algumoutronome123"),
        ativo: true,
        sign_in_count: 1,
    };

    usuario2.email = String::from("outroemail@exemplo.com");

    println!("{}", usuario2.email);

    let mut usuario3 = constroi_usuario("usuario3".to_string(), "email3@gmail.com".to_string());

    println!("{}", usuario3.nome);


    fn constroi_usuario(nome: String, email: String) -> Usuario {
    // Se o nome dos parametros for o mesmo, podemos simplificar a passagem
    Usuario {
        email,
        //Se fosse diferente teria que ser assim = email: email
        nome,
        ativo: true,
        sign_in_count: 1,
    }
}

//podemos criar um usuario novo com valores de um antigo
let usuario4 = Usuario{
   email: String::from("another@example.com"),
   nome: String::from("anotherusername567"),
   ..usuario1 // isso diz ao usuario4 que ele pegue o restante e deixe igual ao usuario1. ativo: usuario1.ativo,
};

println!("{:#?}", usuario4); //Se precicar proteger dados. veja protege_info_struct

} //fn main

