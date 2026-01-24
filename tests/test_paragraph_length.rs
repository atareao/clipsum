use clipsum::generate_content;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn test_custom_paragraph_length() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "paragraphs", 2, Some((20, 30)));
    
    assert!(result.is_ok());
    let content = result.unwrap();
    assert!(!content.is_empty());
    
    // Verificar que los párrafos tienen aproximadamente el tamaño correcto
    let paragraphs: Vec<&str> = content.split("\n\n").collect();
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        assert!(word_count >= 15 && word_count <= 35, 
                "Párrafo tiene {} palabras, esperado entre 15 y 35", word_count);
    }
}

#[test]
fn test_short_paragraphs() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "paragraphs", 3, Some((10, 15)));
    
    assert!(result.is_ok());
    let content = result.unwrap();
    
    let paragraphs: Vec<&str> = content.split("\n\n").collect();
    assert_eq!(paragraphs.len(), 3);
    
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        assert!(word_count >= 8 && word_count <= 18, 
                "Párrafo corto tiene {} palabras, esperado entre 8 y 18", word_count);
    }
}

#[test]
fn test_long_paragraphs() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "paragraphs", 2, Some((100, 150)));
    
    assert!(result.is_ok());
    let content = result.unwrap();
    
    let paragraphs: Vec<&str> = content.split("\n\n").collect();
    assert_eq!(paragraphs.len(), 2);
    
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        assert!(word_count >= 90 && word_count <= 160, 
                "Párrafo largo tiene {} palabras, esperado entre 90 y 160", word_count);
    }
}

#[test]
fn test_default_paragraph_length() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let result = generate_content(&mut rng, "paragraphs", 2, None);
    
    assert!(result.is_ok());
    let content = result.unwrap();
    
    // Verificar que usa los valores por defecto (40-80)
    let paragraphs: Vec<&str> = content.split("\n\n").collect();
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        assert!(word_count >= 35 && word_count <= 85, 
                "Párrafo por defecto tiene {} palabras, esperado entre 35 y 85", word_count);
    }
}
