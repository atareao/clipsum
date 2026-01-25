use clap::{Parser, Subcommand};
use rand::thread_rng;

/// Generador de texto Lorem Ipsum para la terminal
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Número de elementos a generar
    #[arg(short, long, default_value_t = 5, global = true)]
    count: usize,

    /// Mínimo de palabras por sentence/paragraph
    #[arg(long, default_value_t = 0, global = true, allow_negative_numbers = true)]
    min: i32,

    /// Máximo de palabras por sentence/paragraph
    #[arg(long, default_value_t = 0, global = true, allow_negative_numbers = true)]
    max: i32,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Genera palabras
    #[command(alias = "w")]
    Words,
    
    /// Genera frases
    #[command(alias = "s")]
    Sentences,
    
    /// Genera párrafos (por defecto)
    #[command(alias = "p")]
    Paragraphs,
}

fn main() {
    let args = Args::parse();
    let mut rng = thread_rng();

    // Determinar el tipo de contenido
    let type_content = match args.command {
        Some(Commands::Words) => "words",
        Some(Commands::Sentences) => "sentences",
        Some(Commands::Paragraphs) => "paragraphs",
        None => "paragraphs", // Por defecto
    };

    // Calcular min y max según las reglas:
    // - Validar valores negativos
    // - Si max es 0 o negativo → error
    // - Por defecto (min=0, max=0): min=40, max=80
    // - Si min=0 y max no especificado: max=80
    // - Si solo min especificado: max = 2*min
    // - Si solo max especificado: min = max/2
    // - Si ambos: usar los valores dados
    
    // Validación de errores
    if args.min < 0 {
        eprintln!("Error: --min no puede ser negativo");
        std::process::exit(1);
    }
    
    if args.max < 0 {
        eprintln!("Error: --max no puede ser negativo");
        std::process::exit(1);
    }
    
    // Si se especifica max, debe ser mayor que 0
    if args.min > 0 && args.max == 0 {
        // Solo min especificado, max se calcula: está bien
    } else if args.max == 0 && args.min == 0 {
        // Valores por defecto: está bien
    } else if args.max == 0 {
        // Caso especial: si min=0 explícitamente y max no especificado
        // No es un error, se usará max=80
    }
    
    let (min, max) = if args.min == 0 && args.max == 0 {
        // Ninguno especificado: valores por defecto
        (40, 80)
    } else if args.min == 0 && args.max > 0 {
        // min=0 con max especificado: min = max/2
        (args.max as usize / 2, args.max as usize)
    } else if args.min > 0 && args.max == 0 {
        // Solo min especificado: max = 2*min
        (args.min as usize, (args.min * 2) as usize)
    } else {
        // Ambos especificados
        (args.min as usize, args.max as usize)
    };

    let word_range = if type_content == "sentences" || type_content == "paragraphs" {
        Some((min, max))
    } else {
        None
    };

    match clipsum::generate_content(&mut rng, type_content, args.count, word_range) {
        Ok(output) => println!("{}", output),
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    }
}
