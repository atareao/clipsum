use clap::Parser;
use rand::thread_rng;

/// Generador de texto Lorem Ipsum para la terminal
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Número de elementos a generar
    #[arg(short, long, default_value_t = 5)]
    count: usize,

    /// Tipo de contenido: words, sentences, paragraphs
    #[arg(short, long, default_value = "sentences")]
    type_content: String,

    /// Mínimo de palabras por párrafo (solo para tipo 'paragraphs')
    #[arg(long, default_value_t = 40)]
    min_words: usize,

    /// Máximo de palabras por párrafo (solo para tipo 'paragraphs')
    #[arg(long, default_value_t = 80)]
    max_words: usize,
}

fn main() {
    let args = Args::parse();
    let mut rng = thread_rng();

    let paragraph_length = if args.type_content == "paragraphs" || args.type_content == "p" {
        Some((args.min_words, args.max_words))
    } else {
        None
    };

    match clipsum::generate_content(&mut rng, &args.type_content, args.count, paragraph_length) {
        Ok(output) => println!("{}", output),
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    }
}
