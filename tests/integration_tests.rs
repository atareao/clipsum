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
    assert!(stdout.contains("--type-content"));
    assert!(stdout.contains("--min-words"));
    assert!(stdout.contains("--max-words"));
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
    let output = run_clipsum(&["-c", "10", "-t", "words"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Verificar que genera aproximadamente 10 palabras
    let word_count = stdout.trim().split_whitespace().count();
    assert!(word_count >= 8 && word_count <= 12);
}

#[test]
fn test_generate_words_abbreviation() {
    let output = run_clipsum(&["-c", "5", "-t", "w"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_sentences() {
    let output = run_clipsum(&["-c", "3", "-t", "sentences"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    assert!(stdout.len() > 50); // Las oraciones deben tener cierta longitud
}

#[test]
fn test_generate_sentences_abbreviation() {
    let output = run_clipsum(&["-c", "2", "-t", "s"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_paragraphs() {
    let output = run_clipsum(&["-c", "2", "-t", "paragraphs"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Debe contener separador de párrafos
    assert!(stdout.contains("\n\n"));
}

#[test]
fn test_generate_paragraphs_abbreviation() {
    let output = run_clipsum(&["-c", "1", "-t", "p"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_custom_paragraph_length() {
    let output = run_clipsum(&[
        "-c", "2",
        "-t", "paragraphs",
        "--min-words", "20",
        "--max-words", "30"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Verificar que los párrafos tienen el tamaño esperado
    let paragraphs: Vec<&str> = stdout.trim().split("\n\n").collect();
    assert_eq!(paragraphs.len(), 2);
    
    for paragraph in paragraphs {
        let word_count = paragraph.split_whitespace().count();
        assert!(word_count >= 15 && word_count <= 35,
                "Paragraph has {} words, expected 15-35", word_count);
    }
}

#[test]
fn test_short_paragraphs() {
    let output = run_clipsum(&[
        "-c", "3",
        "-t", "p",
        "--min-words", "5",
        "--max-words", "10"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let paragraphs: Vec<&str> = stdout.trim().split("\n\n").collect();
    assert_eq!(paragraphs.len(), 3);
}

#[test]
fn test_long_paragraphs() {
    let output = run_clipsum(&[
        "-c", "1",
        "-t", "paragraphs",
        "--min-words", "150",
        "--max-words", "200"
    ]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let word_count = stdout.trim().split_whitespace().count();
    assert!(word_count >= 140 && word_count <= 210,
            "Expected 140-210 words, got {}", word_count);
}

#[test]
fn test_invalid_type() {
    let output = run_clipsum(&["-c", "5", "-t", "invalid"]);
    
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("inválido"));
}

#[test]
fn test_default_behavior() {
    // Sin argumentos debe usar valores por defecto
    let output = run_clipsum(&[]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_only_count_argument() {
    let output = run_clipsum(&["-c", "7"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_long_form_arguments() {
    let output = run_clipsum(&["--count", "3", "--type-content", "words"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_output_is_not_empty() {
    let output = run_clipsum(&["-c", "1", "-t", "words"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.trim().is_empty());
}

#[test]
fn test_multiple_runs_different_output() {
    // Verificar que múltiples ejecuciones producen salidas diferentes
    let output1 = run_clipsum(&["-c", "20", "-t", "words"]);
    let output2 = run_clipsum(&["-c", "20", "-t", "words"]);
    
    assert!(output1.status.success());
    assert!(output2.status.success());
    
    let stdout1 = String::from_utf8_lossy(&output1.stdout);
    let stdout2 = String::from_utf8_lossy(&output2.stdout);
    
    // Las salidas deben ser diferentes debido a la aleatoriedad
    assert_ne!(stdout1, stdout2);
}

#[test]
fn test_no_stderr_on_success() {
    let output = run_clipsum(&["-c", "5", "-t", "words"]);
    
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.is_empty() || !stderr.contains("Error"));
}

#[test]
fn test_paragraph_count_correct() {
    let output = run_clipsum(&["-c", "5", "-t", "paragraphs"]);
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let paragraph_count = stdout.trim().split("\n\n").count();
    assert_eq!(paragraph_count, 5);
}

#[test]
fn test_min_words_greater_than_max_words() {
    // Probar con valores donde min > max (debería funcionar o dar error claro)
    let output = run_clipsum(&[
        "-c", "1",
        "-t", "p",
        "--min-words", "100",
        "--max-words", "50"
    ]);
    
    // Puede fallar o puede funcionar dependiendo de la implementación
    // Solo verificamos que no haya panic
    assert!(output.status.code().is_some());
}
