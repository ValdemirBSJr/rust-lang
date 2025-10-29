use std::fmt; // Importamos os itens necessários para a formatação

//Usando debug para proteger info sensivel de struct

struct Usuario {
    id: u64,
    email: String,
    token_secreto: String,
}

// Implementação manual de Debug
// usada para "ensinar" uma struct (ou enum) a ter novas habilidades, a executar novas tarefas.
// é como um treinamento no qual vc ensina a como ela deve se apresentar para depuração (Debug)
// "eu quero que você siga estas instruções exatas que estou a escrever para você". 
// Aqui usaremos a trait Debug existente no módulo fmt
// self é autoreferência a propria instancia, aos seus valores como em OO.

// Estamos a começar a implementação (impl) da trait Debug para a nossa struct UsuarioSensivel.
impl fmt::Debug for Usuario {
    // Definimos a função `fmt` que a trait Debug exige.
    // Ela recebe uma referência à instância (`&self`) e um assistente de formatação mutável (`&mut f`).
    // Formatter é uma ferramenta, um "construtor de texto" é mais poderoso do que String e lida com complexidade por baixo dos panos
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Usamos o assistente `f` para começar a descrever uma struct com o nome "Usuario"
        f.debug_struct("Usuario")
        // Adicionamos um campo "id", cujo valor vem de `self` (a instância atual).
         .field("id", &self.id)
         .field("email", &self.email)
         // Adicionamos um campo "token_secreto", mas fornecemos um texto fixo para não expor o dado.
         .field("token_secreto", &"[CONFIDENCIAL]")
         .finish()
    }
}

fn main() {
    let usuario = Usuario {
        id: 1,
        email: "user@example.com".to_string(),
        token_secreto: "abc123secret".to_string(),
    };

    println!("{:#?}", usuario);
}
