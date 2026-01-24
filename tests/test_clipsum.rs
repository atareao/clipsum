use clipsum::{generate_content, generate_paragraphs, generate_sentences, generate_words};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn test_generate_words() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_words(&mut rng, 10);
    
    // Verificar que no está vacío
    assert!(!result.is_empty());
    
    // Contar palabras aproximadamente (separadas por espacios)
    let word_count = result.split_whitespace().count();
    assert!(word_count >= 8 && word_count <= 12, "Se esperaban ~10 palabras, se obtuvieron {}", word_count);
}

#[test]
fn test_generate_sentences() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_sentences(&mut rng, 3, 8, 15);
    
    // Verificar que no está vacío
    assert!(!result.is_empty());
    
    // Verificar que hay texto generado
    assert!(result.len() > 20);
}

#[test]
fn test_generate_paragraphs() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_paragraphs(&mut rng, 2, 40, 80);
    
    // Verificar que no está vacío
    assert!(!result.is_empty());
    
    // Verificar que hay saltos de línea entre párrafos
    assert!(result.contains("\n\n"));
    
    // Contar párrafos
    let paragraph_count = result.split("\n\n").count();
    assert_eq!(paragraph_count, 2, "Se esperaban 2 párrafos, se obtuvieron {}", paragraph_count);
}

#[test]
fn test_generate_content_words() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "words", 5, None);
    
    assert!(result.is_ok());
    assert!(!result.unwrap().is_empty());
}

#[test]
fn test_generate_content_words_abbreviation() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "w", 5, None);
    
    assert!(result.is_ok());
    assert!(!result.unwrap().is_empty());
}

#[test]
fn test_generate_content_sentences() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "sentences", 3, None);
    
    assert!(result.is_ok());
    assert!(!result.unwrap().is_empty());
}

#[test]
fn test_generate_content_sentences_abbreviation() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "s", 3, None);
    
    assert!(result.is_ok());
    assert!(!result.unwrap().is_empty());
}

#[test]
fn test_generate_content_paragraphs() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "paragraphs", 2, None);
    
    assert!(result.is_ok());
    let content = result.unwrap();
    assert!(!content.is_empty());
    assert!(content.contains("\n\n"));
}

#[test]
fn test_generate_content_paragraphs_abbreviation() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "p", 2, None);
    
    assert!(result.is_ok());
    let content = result.unwrap();
    assert!(!content.is_empty());
    assert!(content.contains("\n\n"));
}

#[test]
fn test_generate_content_invalid_type() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "invalid", 5, None);
    
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("inválido"));
}

#[test]
fn test_randomness() {
    // Verificar que con diferentes seeds se obtiene contenido diferente
    let mut rng1 = ChaCha8Rng::seed_from_u64(42);
    let mut rng2 = ChaCha8Rng::seed_from_u64(123);
    
    let result1 = generate_words(&mut rng1, 20);
    let result2 = generate_words(&mut rng2, 20);
    
    // Los resultados deben ser diferentes
    assert_ne!(result1, result2);
}

#[test]
fn test_deterministic_with_same_seed() {
    // Verificar que con la misma seed se obtiene el mismo contenido
    let mut rng1 = ChaCha8Rng::seed_from_u64(42);
    let mut rng2 = ChaCha8Rng::seed_from_u64(42);
    
    let result1 = generate_words(&mut rng1, 15);
    let result2 = generate_words(&mut rng2, 15);
    
    // Los resultados deben ser idénticos
    assert_eq!(result1, result2);
}
