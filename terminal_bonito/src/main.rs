/*
O rust procura focar em crates (libs) que façam uma coisa bem
ao inves de uma lib grande que abarque tudo como o rich.

As crates que vamos usar para isso são:

console: Para texto estilizado e outras utilidades de terminal.
indicatif: A crate mais popular e completa para barras de progresso e spinners.
comfy-table: Uma excelente opção para criar tabelas customizáveis.
dialoguer: Perfeita para solicitar inputs do usuário de forma interativa.

cargo new terminal_bonito

Depois Cargo.tml:
[dependencies]
console = "0.15.8"
indicatif = "0.17.7"
comfy-table = "7.1.0"

O método .unwrap() é um atalho que diz: "Eu tenho certeza absoluta que esta operação deu 
certo (é um Ok ou um Some). Me dê o valor de dentro. Se, por acaso, eu estiver errado 
e a operação tiver falhado (for um Err ou None), pode quebrar o programa inteiro 
(entrar em 'pânico')".

Se quiser tratar esses erros, vai ter que usar o match ou if let.
unwrap() excessivo é má pratica

Tudo que termina com ! é uma macro. Macros são como "código que escreve código". 
Elas nos dão uma sintaxe mais conveniente para tarefas comuns.
O vec! é a macro para criar um Vetor (Vec<T>), que é a estrutura de dados mais 
comum em Rust para representar uma lista ou um array de tamanho dinâmico (como uma list em Python).

format! é uma macro que retorna o texto como uma String para que você possa usá-lo depois.
& -> é usado para criar uma referência (ou "empréstimo") a um valor, 
em vez de movê-lo ou copiá-lo. Isso é uma parte fundamental do sistema de 
posse (ownership) de Rust, garantindo eficiência e segurança. Muitas funções em 
Rust preferem receber uma referência (&str) em vez do valor completo (String) 
para evitar cópias desnecessárias de dados.
&format!(...) é um padrão comum em Rust que significa: 
"Crie um texto formatado e passe uma referência a ele para esta função".

*/

// Importando os módulos e tipos necessários das bibliotecas que adicionamos.
use console::{style, Term};
use indicatif::{ProgressBar, ProgressStyle};
use comfy_table::Table;
use std::time::Duration;
use std::thread;
use dialoguer::{theme::ColorfulTheme, Input, Select};

fn main() {
    // Cria uma instância do terminal para podermos interagir com ele.
    let term = Term::stdout();

    // Adicionamos esta linha para criar a variável `theme`.
    let theme = ColorfulTheme::default();

    // --- 1. Exibindo Texto Estilizado com `console` ---
    // Documentação: Usamos a macro `style()` para aplicar cores e estilos.
    // .bold() para negrito, .green() para a cor verde, etc.
    term.write_line(&format!("{}", style("--- Meu programa amigável em Rust ---").bold().yellow())).unwrap();
    println!(); // Adiciona uma linha em branco para espaçamento.
    term.write_line("bem-vindo! Este é um exemplo de como criar CLIs ricas e bonitas.").unwrap();
     println!();

    // Documentação (Input):
    // Criamos um prompt de texto simples.
    // .with_prompt() define a pergunta a ser feita.
    // .interact_text() exibe o prompt e aguarda a entrada do usuário.
    // Ele também retorna um `Result`, por isso usamos .unwrap().
    let nome: String = Input::with_theme(&theme)
         .with_prompt("Olá! Antes de começar, qual é o seu nome?")
         .interact_text()
         .unwrap();

    println!(); // Espaçamento
    term.write_line(&format!("Prazer em te conhecer, {}!", style(nome.as_str()).cyan())).unwrap();

    // Documentação (Select):
    // Criamos uma lista de opções para o usuário escolher.
    let libs = &["console (para textos)", "indicatif (para progresso)", "comfy-table (para tabelas)"];
    
    // .items() recebe a lista de opções.
    // .default(0) define qual opção vem pré-selecionada (a primeira, no caso).
    // .interact() exibe o menu de seleção e retorna o *índice* do item escolhido.
    let selecao = Select::with_theme(&theme)
        .with_prompt("Qual destas bibliotecas você achou mais interessante até agora?")
        .items(libs)
        .default(0)
        .interact()
        .unwrap();

    println!();

    // --- 2. Exibindo uma Barra de Progresso com `indicatif` ---
    // Documentação: Criamos uma nova ProgressBar com um tamanho (100 passos).
    let pb = ProgressBar::new(100);

    // Definimos o estilo da barra. Podemos usar templates para customizar o que é exibido.
    // {spinner}, {bar:40.cyan/blue}, {pos}/{len}, {msg} são placeholders.
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} (eta)")
        .unwrap()
        .progress_chars("#>-")
    );

    term.write_line(&format!("{}", style(format!("Ok, {}! Analisando as bibliotecas para você...", nome)).dim())).unwrap();

    // Simulamos o progresso incrementando a barra em um loop.
    for _ in 0..100 {
        pb.inc(1); // Incrementa o progresso em 1.
        thread::sleep(Duration::from_millis(30)); // Pausa para vermos a animação.
    }

    // Mensagem final da barra
    pb.finish_with_message("Tarefa concluída!");
    println!();
    
    // --- 3. Exibindo uma Tabela com `comfy-table` ---
    // Documentação: Criamos uma nova instância de `Table`.
    let mut tabela = Table::new();

    // Definimos o cabeçalho da tabela e adicionamos as linhas com os dados.
    // O método `add_row` aceita um iterador de strings.
    tabela
         .set_header(vec!["Nome da Lib", "Funcionalidade", "Avaliação"])
         .add_row(vec!["console", "Texto Estilizado", "Excelente"])
         .add_row(vec!["indicatif", "Barras de Progresso", "Fantástica"])
         .add_row(vec!["comfy-table", "Tabelas", "Muito Boa"]);

    term.write_line(&format!("{}", style("Resumo das bibliotecas usadas:").bold())).unwrap();
    // Imprimimos a tabela formatada no terminal.
    println!("{tabela}");

    //Exibimos a escolha
    term.write_line(&format!("{}", style(format!("\nVejo que você se interessou por {}! É uma ótima escolha.", libs[selecao])).green())).unwrap();

}
