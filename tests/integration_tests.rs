use std::process::Command;

/// Helper para ejecutar el binario con argumentos
fn run_clipsum(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_clipsum"))
        .args(args)
        .output()
        .expect("Failed to execute command")
}

#[test]
fn test_help_command() {
    let output = run_clipsum(&["--help"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Generador de texto Lorem Ipsum"));
    assert!(stdout.contains("--count"));
    assert!(stdout.contains("--min"));
    assert!(stdout.contains("--max"));
    assert!(stdout.contains("words"));
    assert!(stdout.contains("sentences"));
    assert!(stdout.contains("paragraphs"));
}

#[test]
fn test_version_command() {
    let output = run_clipsum(&["--version"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("clipsum"));
}

#[test]
fn test_generate_words() {
    let output = run_clipsum(&["words", "-c", "10"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Verificar que genera aproximadamente 10 palabras
    let word_count = stdout.trim().split_whitespace().count();
    assert!(word_count >= 8 && word_count <= 12);
}

#[test]
fn test_generate_words_abbreviation() {
    let output = run_clipsum(&["w", "-c", "5"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_sentences() {
    let output = run_clipsum(&["sentences", "-c", "3"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    assert!(stdout.len() > 50); // Las oraciones deben tener cierta longitud
}

#[test]
fn test_generate_sentences_abbreviation() {
    let output = run_clipsum(&["s", "-c", "2"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_paragraphs() {
    let output = run_clipsum(&["paragraphs", "-c", "2"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Debe contener separador de párrafos
    assert!(stdout.contains("\n\n"));
}

#[test]
fn test_generate_paragraphs_abbreviation() {
    let output = run_clipsum(&["p", "-c", "1"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_custom_paragraph_length() {
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "2",
        "--min", "20",
        "--max", "30"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Separar párrafos y verificar longitud aproximada
    let paragraphs: Vec<&str> = stdout.trim().split("\n\n").collect();
    assert_eq!(paragraphs.len(), 2);
    
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        // Permitir 10% de tolerancia
        assert!(word_count >= 18 && word_count <= 35, 
                "Expected 18-35 words, got {}", word_count);
    }
}

#[test]
fn test_short_paragraphs() {
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "3",
        "--min", "5",
        "--max", "10"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_long_paragraphs() {
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "1",
        "--min", "100",
        "--max", "150"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.len() > 500);
}

#[test]
fn test_default_behavior() {
    // Sin subcomando debe usar paragraphs por defecto
    let output = run_clipsum(&["-c", "2"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    // Debe contener separador de párrafos
    assert!(stdout.contains("\n\n"));
}

#[test]
fn test_only_count_argument() {
    let output = run_clipsum(&["sentences", "-c", "5"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_long_form_arguments() {
    let output = run_clipsum(&["paragraphs", "--count", "3"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_output_is_not_empty() {
    let output = run_clipsum(&["words", "-c", "15"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_multiple_runs_different_output() {
    let output1 = run_clipsum(&["sentences", "-c", "10"]);
    let output2 = run_clipsum(&["sentences", "-c", "10"]);
    
    assert!(output1.status.success());
    assert!(output2.status.success());
    
    let stdout1 = String::from_utf8_lossy(&output1.stdout);
    let stdout2 = String::from_utf8_lossy(&output2.stdout);
    
    // Debido a la aleatoriedad, las salidas deberían ser diferentes
    assert_ne!(stdout1, stdout2);
}

#[test]
fn test_no_stderr_on_success() {
    let output = run_clipsum(&["sentences", "-c", "3"]);
    
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
}

#[test]
fn test_paragraph_count_correct() {
    let output = run_clipsum(&["paragraphs", "-c", "3"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let paragraph_count = stdout.trim().split("\n\n").count();
    assert_eq!(paragraph_count, 3);
}

#[test]
fn test_custom_sentence_length() {
    let output = run_clipsum(&[
        "sentences",
        "-c", "5",
        "--min", "15",
        "--max", "25"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_short_sentences() {
    let output = run_clipsum(&[
        "sentences",
        "-c", "10",
        "--min", "3",
        "--max", "7"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_long_sentences() {
    let output = run_clipsum(&[
        "sentences",
        "-c", "2",
        "--min", "80",
        "--max", "120"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Verificar que hay texto sustancial
    assert!(stdout.len() > 100);
}

#[test]
fn test_min_only_calculates_max() {
    // Solo min=15, max debería ser 30 (15*2)
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "2",
        "--min", "15"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let paragraphs: Vec<&str> = stdout.trim().split("\n\n").collect();
    assert_eq!(paragraphs.len(), 2);
    
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        // Debería estar entre 12-35 (con margen de tolerancia)
        assert!(word_count >= 12 && word_count <= 35,
                "Expected 12-35 words (min=15, max=30), got {}", word_count);
    }
}

#[test]
fn test_max_only_calculates_min() {
    // Solo max=40, min debería ser 20 (40/2)
    let output = run_clipsum(&[
        "sentences",
        "-c", "2",
        "--max", "40"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_both_min_max_specified() {
    // Ambos especificados: min=12, max=18
    let output = run_clipsum(&[
        "sentences",
        "-c", "3",
        "--min", "12",
        "--max", "18"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_default_min_max() {
    // Sin especificar min ni max, debería usar defaults (40-80)
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "1"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let word_count = stdout.trim().split_whitespace().count();
    // Debería estar entre 35-85 (con margen de tolerancia)
    assert!(word_count >= 35 && word_count <= 85,
            "Expected 35-85 words (default min=40, max=80), got {}", word_count);
}

#[test]
fn test_min_calculation_with_sentences() {
    // min=6 para sentences, max debería ser 12
    let output = run_clipsum(&[
        "s",
        "-c", "5",
        "--min", "6"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_max_calculation_with_paragraphs() {
    // max=100 para paragraphs, min debería ser 50
    let output = run_clipsum(&[
        "p",
        "-c", "1",
        "--max", "100"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let word_count = stdout.trim().split_whitespace().count();
    // Debería estar entre 45-105 (con margen de tolerancia)
    assert!(word_count >= 45 && word_count <= 105,
            "Expected 45-105 words (min=50, max=100), got {}", word_count);
}

#[test]
fn test_large_min_value() {
    // min=200, max debería ser 400
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "1",
        "--min", "200"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let word_count = stdout.trim().split_whitespace().count();
    // Con min=200, max=400
    assert!(word_count >= 190,
            "Expected at least 190 words with min=200, got {}", word_count);
}

#[test]
fn test_small_max_value() {
    // max=10, min debería ser 5
    let output = run_clipsum(&[
        "sentences",
        "-c", "5",
        "--max", "10"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_negative_min_error() {
    // min negativo debe dar error
    let output = run_clipsum(&[
        "sentences",
        "-c", "3",
        "--min", "-5"
    ]);
    
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--min no puede ser negativo"));
}

#[test]
fn test_negative_max_error() {
    // max negativo debe dar error
    let output = run_clipsum(&[
        "paragraphs",
        "-c", "2",
        "--max", "-10"
    ]);
    
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--max no puede ser negativo"));
}
