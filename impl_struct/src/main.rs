/*
impl  é a forma de adicionar funcionalidades a uma struct semelhante a herença, 
mas há uma distinção muito importante a ser feita em Rust.

Usamos 2 conceitos: impl Trait for Struct vs. impl Struct

=> impl Trait for Struct (Implementar um Contrato)
é usado para ensinar a sua struct a cumprir as regras de uma trait específica. 
Uma trait é como um contrato ou uma interface. A trait fmt::Debug diz: "Qualquer tipo 
que queira ser 'Debugável' deve fornecer uma função chamada fmt com esta assinatura exata".
É sobre conformidade. Faz sua struct se comportar como de maneira padronizada para que outras
partes do Rust (como println) possam entender. É como se a struct precisasse passar por um teste 
para que as outras partes do Rust possam lidar com a struct.

+++ Estamos a cumprir o CONTRATO da trait `Debug`.
impl std::fmt::Debug for UsuarioSensivel {
    +++ ... aqui dentro só podemos colocar o que a trait Debug exige.
}
+++

=> impl Struct (Adicionar Habilidades Próprias)
Este é um bloco impl que não menciona uma trait. É aqui que você adiciona os seus próprios 
métodos e funcionalidades, que são exclusivos da sua struct.
É sobre extensão de funcionalidade própria. São os verbos, 
as ações que a sua struct pode realizar. É como se a struct precisasse tirar uma licença,
uma habilidade sua, não um requisito padrão.

+++ Estamos a adicionar MÉTODOS PRÓPRIOS à struct `UsuarioSensivel`.
impl UsuarioSensivel {
    +++ ... aqui podemos criar qualquer função que quisermos para a nossa struct.
}
    +++

Em Rust, não temos "construtores" como uma característica da linguagem.
Em vez disso, a convenção é criar uma função associada (geralmente chamada new) 
que assume o papel de um construtor que receba os dados públicos e gere o 
token_secreto automaticamente.
Usuario::new();
*/
use std::fmt;
use rand::distr:: {Alphanumeric, SampleString};

struct Usuario {
    id: u64,
    email: String,
    token_secreto: String,
    salario: f32,
}

// Bloco para CUMPRIR O CONTRATO da trait `Debug`
impl fmt::Debug for Usuario {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result{
        f.debug_struct("Usuario")
         .field("id", &self.id)
         .field("email", &self.email)
         .field("token_secreto", &"[CONFIDENCIAL]")
         .field("salario", &self.salario) // Mostra o salário base
         .finish()
    }
}

// Bloco para ADICIONAR MÉTODOS PRÓPRIOS à struct
impl Usuario{
   // Este é um "método associado". Ele opera numa instância da struct.
    // Usamos `&self` porque só precisamos de ler o valor do salário, não de o modificar.

     // 1. A nossa função associada "construtor"
    // Ela recebe os dados necessários e retorna uma nova instância de si mesma (`Self`).
    // `Self` (com S maiúsculo) é um atalho para `Usuario` dentro deste bloco `impl`.
    pub fn new(id: u64, email: String, salario: f32) -> Self {
        println!("Criando um novo usuário e gerando um token secreto...");

        // Instanciamos a struct, chamando a nossa função auxiliar para o token
        Self {
            id,
            email,
            token_secreto: Self::gerar_token_secreto(), // Gera o token dinamicamente
            salario,
        }
    }


    // método de instancia pois ele atua em uma instancia já existente (usa o &self)
    pub fn calcular_salario_com_bonus(&self) -> f32 {
        // A lógica do cálculo: salário + 30%
        self.salario * 1.30
    } 

    // 3. Uma função auxiliar privada para gerar o token
    // Não tem `pub` à frente, então só pode ser usada dentro deste módulo.
    fn gerar_token_secreto() -> String{
        Alphanumeric.sample_string(&mut rand::rng(), 32) // Gera 32 caracteres alfanumericos
    }


}

fn main() {
    //Forma antiga (sem nenhum construtor)
    //let usuario = Usuario {
     //   id: 1,
    //  email: "user@example.com".to_string(),
    //    token_secreto: "abc123secret".to_string(),
    //    salario: 5000.00,
    //};

    // Forma nova (usando o construtor):
    let usuario = Usuario::new(
        1,
        "user@example.com".to_string(),
        5000.00
    );

    // 1. Usando a implementação da trait `Debug`
    // Isto é útil para os programadores verem o estado bruto do objeto.
    println!("--- Dados de Depuração do Usuário ---");
    println!("{:#?}", usuario);

    // 2. Usando o nosso método próprio, definido no `impl UsuarioSensivel`
    // Isto é para a lógica da nossa aplicação.
    let total_com_bonus = usuario.calcular_salario_com_bonus();

    println!("\n--- Cálculo de Bônus ---");
    println!("O total do salário com bónus é: R$ {:.2}", total_com_bonus);

    // A prova de que o token existe e pode ser usado (fora da depuração):
    println!("\n--- Acesso Interno ao Token ---");
    println!("O token gerado tem {} caracteres.", usuario.token_secreto.len());

}
