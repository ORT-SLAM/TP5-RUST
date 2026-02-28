use std::fmt;
use std::fs;

// Exercice 1 — parse_age avec Result<u8, String>
fn parse_age(input: &str) -> Result<u8, String> {
    let age: u8 = input
        .trim()
        .parse()
        .map_err(|_| format!("'{input}' n'est pas un nombre valide"))?;

    if age > 150 {
        Err(format!("Âge {age} hors range [0, 150]"))
    } else {
        Ok(age)
    }
}

// Exercice 2 — Lire un fichier, parser chaque ligne, retourner la somme
fn sum_from_file(path: &str) -> Result<i64, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Impossible de lire '{path}': {e}"))?;

    let mut sum = 0i64;
    for (i, line) in content.lines().enumerate() {
        let n: i64 = line
            .trim()
            .parse()
            .map_err(|_| format!("Ligne {} : '{line}' n'est pas un nombre", i + 1))?;
        sum += n;
    }

    Ok(sum)
}

// Exercice 3 — Enum CalcError avec Display
#[derive(Debug)]
enum CalcError {
    DivisionByZero,
    InvalidInput(String),
    Overflow,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero => write!(f, "Division par zéro"),
            CalcError::InvalidInput(msg) => write!(f, "Input invalide : {msg}"),
            CalcError::Overflow => write!(f, "Dépassement de capacité"),
        }
    }
}

fn divide(a: i32, b: i32) -> Result<i32, CalcError> {
    if b == 0 {
        Err(CalcError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

fn add(a: i32, b: i32) -> Result<i32, CalcError> {
    a.checked_add(b).ok_or(CalcError::Overflow)
}

fn main() {
    // Exercice 1
    println!("--- parse_age ---");
    match parse_age("25") {
        Ok(age) => println!("Âge valide : {age}"),
        Err(e) => println!("Erreur : {e}"),
    }
    match parse_age("200") {
        Ok(age) => println!("Âge valide : {age}"),
        Err(e) => println!("Erreur : {e}"),
    }
    match parse_age("abc") {
        Ok(age) => println!("Âge valide : {age}"),
        Err(e) => println!("Erreur : {e}"),
    }

    // Exercice 2
    println!("\n--- sum_from_file ---");
    match sum_from_file("data/data.txt") {
        Ok(sum) => println!("Somme du fichier : {sum}"),
        Err(e) => println!("Erreur : {e}"),
    }
    match sum_from_file("data/inexistant.txt") {
        Ok(sum) => println!("Somme : {sum}"),
        Err(e) => println!("Erreur : {e}"),
    }

    // Exercice 3
    println!("\n--- CalcError ---");
    match divide(10, 3) {
        Ok(r) => println!("10 / 3 = {r}"),
        Err(e) => println!("Erreur : {e}"),
    }
    match divide(10, 0) {
        Ok(r) => println!("10 / 0 = {r}"),
        Err(e) => println!("Erreur : {e}"),
    }
    match add(i32::MAX, 1) {
        Ok(r) => println!("MAX + 1 = {r}"),
        Err(e) => println!("Erreur : {e}"),
    }
}
