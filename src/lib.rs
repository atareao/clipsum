use rand::Rng;

/// Genera palabras aleatorias de Lorem Ipsum
pub fn generate_words<R: Rng>(rng: &mut R, count: usize) -> String {
    lipsum::lipsum_words_with_rng(rng, count)
}

/// Genera oraciones aleatorias de Lorem Ipsum
/// 
/// # Argumentos
/// * `rng` - Generador de números aleatorios
/// * `count` - Número de oraciones a generar
/// * `min_words` - Mínimo de palabras por oración
/// * `max_words` - Máximo de palabras por oración
pub fn generate_sentences<R: Rng>(rng: &mut R, count: usize, min_words: usize, max_words: usize) -> String {
    let mut result = Vec::new();
    for _ in 0..count {
        let word_count = rng.gen_range(min_words..=max_words);
        result.push(lipsum::lipsum_words_with_rng(&mut *rng, word_count));
    }
    result.join(" ")
}

/// Genera párrafos aleatorios de Lorem Ipsum
/// 
/// # Argumentos
/// * `rng` - Generador de números aleatorios
/// * `count` - Número de párrafos a generar
/// * `min_words` - Mínimo de palabras por párrafo
/// * `max_words` - Máximo de palabras por párrafo
pub fn generate_paragraphs<R: Rng>(rng: &mut R, count: usize, min_words: usize, max_words: usize) -> String {
    let mut result = Vec::new();
    for _ in 0..count {
        let word_count = rng.gen_range(min_words..=max_words);
        result.push(lipsum::lipsum_words_with_rng(&mut *rng, word_count));
    }
    result.join("\n\n")
}

/// Genera contenido basado en el tipo especificado
/// 
/// # Argumentos
/// * `rng` - Generador de números aleatorios
/// * `content_type` - Tipo de contenido: "words", "sentences", o "paragraphs"
/// * `count` - Número de elementos a generar
/// * `word_range` - Rango de palabras (min, max). Por defecto: (40, 80)
pub fn generate_content<R: Rng>(
    rng: &mut R,
    content_type: &str,
    count: usize,
    word_range: Option<(usize, usize)>,
) -> Result<String, String> {
    match content_type {
        "words" | "w" => Ok(generate_words(rng, count)),
        "sentences" | "s" => {
            let (min_words, max_words) = word_range.unwrap_or((40, 80));
            Ok(generate_sentences(rng, count, min_words, max_words))
        },
        "paragraphs" | "p" => {
            let (min_words, max_words) = word_range.unwrap_or((40, 80));
            Ok(generate_paragraphs(rng, count, min_words, max_words))
        },
        _ => Err(format!("Tipo de contenido inválido: '{}'. Use: words, sentences, o paragraphs", content_type)),
    }
}
