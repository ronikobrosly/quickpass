use clap::Parser;
use rand::Rng;
use rand::seq::SliceRandom;

const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$&*";

#[derive(Parser)]
#[allow(clippy::struct_excessive_bools)]
#[command(
    name = "quickpass",
    version,
    about = "A command-line tool for quickly generating secure, random passwords.",
    long_about = "QuickPass generates secure random passwords right from \
                  your terminal. Specify which character sets you want to include (e.g. lowercase \
                  letters, uppercase letters, numbers, or symbols,  and the exact length you \
                  need. QuickPass guarantees that the generated password contains at least one \
                  character from every requested set, ensuring the result always meets your \
                  security requirements.",
    after_help = "EXAMPLES:\n  \
                  quickpass --length 16\n  \
                  quickpass -l 12 --upper --numbers --symbols\n  \
                  quickpass -l 20 --upper --lower --numbers\n  \
                  quickpass --length 24 --upper --lower --numbers --symbols\n\n\
                  If only --length is provided (with no character-set flags), the password \
                  will contain only lowercase letters by default."
)]
struct Cli {
    /// The number of characters in the generated password.
    /// This value must be at least as large as the number of character sets you request.
    /// For example, if you enable uppercase, numbers, and symbols (three sets), the
    /// minimum length is 3.
    #[arg(short = 'l', long = "length", value_name = "LENGTH")]
    length: usize,

    /// Include uppercase letters (A-Z) in the password.
    #[arg(short = 'U', long = "upper")]
    upper: bool,

    /// Include lowercase letters (a-z) in the password.
    #[arg(short = 'L', long = "lower")]
    lower: bool,

    /// Include numeric digits (0-9) in the password.
    #[arg(short = 'n', long = "numbers")]
    numbers: bool,

    /// Include symbol characters in the password.
    /// password. The allowed symbols are: ! @ # $ & *
    #[arg(short = 's', long = "symbols")]
    symbols: bool,
}

#[allow(clippy::fn_params_excessive_bools)]
const fn resolve_sets(
    has_upper: bool,
    has_lower: bool,
    has_numbers: bool,
    has_symbols: bool,
) -> (bool, bool, bool, bool) {
    if has_upper && has_lower && has_numbers && has_symbols {
        (true, true, true, true)
    } else if !has_upper && !has_lower && !has_numbers && !has_symbols {
        (false, true, false, false)
    } else {
        (has_upper, has_lower, has_numbers, has_symbols)
    }
}

#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
fn generate_password(
    length: usize,
    use_upper: bool,
    use_lower: bool,
    use_numbers: bool,
    use_symbols: bool,
) -> Result<String, String> {
    let mut charset = Vec::new();
    let mut required_sets: Vec<&str> = Vec::new();

    if use_lower {
        charset.extend(LOWERCASE.chars());
        required_sets.push(LOWERCASE);
    }
    if use_upper {
        charset.extend(UPPERCASE.chars());
        required_sets.push(UPPERCASE);
    }
    if use_numbers {
        charset.extend(NUMBERS.chars());
        required_sets.push(NUMBERS);
    }
    if use_symbols {
        charset.extend(SYMBOLS.chars());
        required_sets.push(SYMBOLS);
    }

    let required_count = required_sets.len();
    if length < required_count {
        return Err(format!(
            "Password length ({length}) is too short to include at least one character from each of \
             the {required_count} requested character set(s). Minimum length required: {required_count}.",
        ));
    }

    let mut rng = rand::thread_rng();
    let mut password: Vec<char> = Vec::with_capacity(length);

    for set in &required_sets {
        let idx = rng.gen_range(0..set.len());
        password.push(set.chars().nth(idx).unwrap());
    }

    while password.len() < length {
        let idx = rng.gen_range(0..charset.len());
        password.push(charset[idx]);
    }

    password.shuffle(&mut rng);

    Ok(password.into_iter().collect())
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();

    let (use_upper, use_lower, use_numbers, use_symbols) =
        resolve_sets(cli.upper, cli.lower, cli.numbers, cli.symbols);

    let password = generate_password(cli.length, use_upper, use_lower, use_numbers, use_symbols)?;

    println!("{password}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_lowercase(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_lowercase())
    }

    fn all_uppercase(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_uppercase())
    }

    fn all_digits(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_digit())
    }

    fn all_symbols(s: &str) -> bool {
        s.chars().all(|c| SYMBOLS.contains(c))
    }

    fn contains_upper(s: &str) -> bool {
        s.chars().any(|c| c.is_ascii_uppercase())
    }

    fn contains_lower(s: &str) -> bool {
        s.chars().any(|c| c.is_ascii_lowercase())
    }

    fn contains_digit(s: &str) -> bool {
        s.chars().any(|c| c.is_ascii_digit())
    }

    fn contains_symbol(s: &str) -> bool {
        s.chars().any(|c| SYMBOLS.contains(c))
    }

    fn only_allowed_symbols(s: &str) -> bool {
        s.chars()
            .filter(|c| !c.is_ascii_alphanumeric())
            .all(|c| SYMBOLS.contains(c))
    }

    // --- resolve_sets tests ---

    #[test]
    fn resolve_sets_no_flags_defaults_to_lowercase() {
        assert_eq!(
            resolve_sets(false, false, false, false),
            (false, true, false, false)
        );
    }

    #[test]
    fn resolve_sets_all_false_equals_all_false() {
        assert_eq!(
            resolve_sets(true, true, true, true),
            (true, true, true, true)
        );
    }

    #[test]
    fn resolve_sets_upper_only() {
        assert_eq!(
            resolve_sets(true, false, false, false),
            (true, false, false, false)
        );
    }

    #[test]
    fn resolve_sets_lower_only() {
        assert_eq!(
            resolve_sets(false, true, false, false),
            (false, true, false, false)
        );
    }

    #[test]
    fn resolve_sets_numbers_only() {
        assert_eq!(
            resolve_sets(false, false, true, false),
            (false, false, true, false)
        );
    }

    #[test]
    fn resolve_sets_symbols_only() {
        assert_eq!(
            resolve_sets(false, false, false, true),
            (false, false, false, true)
        );
    }

    #[test]
    fn resolve_sets_upper_and_numbers() {
        assert_eq!(
            resolve_sets(true, false, true, false),
            (true, false, true, false)
        );
    }

    #[test]
    fn resolve_sets_upper_numbers_symbols() {
        assert_eq!(
            resolve_sets(true, false, true, true),
            (true, false, true, true)
        );
    }

    // --- generate_password: length tests ---

    #[test]
    fn password_has_requested_length() {
        for len in [4, 8, 12, 24, 64, 128] {
            let pw = generate_password(len, true, true, true, true).unwrap();
            assert_eq!(pw.len(), len, "expected length {len}, got {}", pw.len());
        }
    }

    #[test]
    fn password_length_single_set() {
        let pw = generate_password(20, false, true, false, false).unwrap();
        assert_eq!(pw.len(), 20);
    }

    // --- generate_password: error cases ---

    #[test]
    fn error_when_length_too_short_for_all_sets() {
        let result = generate_password(3, true, true, true, true);
        assert!(result.is_err());
    }

    #[test]
    fn error_when_length_too_short_for_two_sets() {
        let result = generate_password(1, true, false, true, false);
        assert!(result.is_err());
    }

    #[test]
    fn ok_when_length_equals_required_count() {
        let result = generate_password(4, true, true, true, true);
        assert!(result.is_ok());
    }

    #[test]
    fn ok_when_length_exceeds_required_count() {
        let result = generate_password(10, true, false, true, false);
        assert!(result.is_ok());
    }

    // --- generate_password: character set membership ---

    #[test]
    fn lowercase_only_contains_only_lowercase() {
        for _ in 0..20 {
            let pw = generate_password(16, false, true, false, false).unwrap();
            assert!(all_lowercase(&pw), "expected only lowercase, got: {pw}");
        }
    }

    #[test]
    fn uppercase_only_contains_only_uppercase() {
        for _ in 0..20 {
            let pw = generate_password(16, true, false, false, false).unwrap();
            assert!(all_uppercase(&pw), "expected only uppercase, got: {pw}");
        }
    }

    #[test]
    fn numbers_only_contains_only_digits() {
        for _ in 0..20 {
            let pw = generate_password(16, false, false, true, false).unwrap();
            assert!(all_digits(&pw), "expected only digits, got: {pw}");
        }
    }

    #[test]
    fn symbols_only_contains_only_symbols() {
        for _ in 0..20 {
            let pw = generate_password(16, false, false, false, true).unwrap();
            assert!(all_symbols(&pw), "expected only symbols, got: {pw}");
        }
    }

    #[test]
    fn upper_lower_contains_no_digits_or_symbols() {
        for _ in 0..20 {
            let pw = generate_password(16, true, true, false, false).unwrap();
            assert!(!contains_digit(&pw), "unexpected digit in: {pw}");
            assert!(!contains_symbol(&pw), "unexpected symbol in: {pw}");
        }
    }

    #[test]
    fn upper_numbers_contains_no_lowercase_or_symbols() {
        for _ in 0..20 {
            let pw = generate_password(16, true, false, true, false).unwrap();
            assert!(!contains_lower(&pw), "unexpected lowercase in: {pw}");
            assert!(!contains_symbol(&pw), "unexpected symbol in: {pw}");
        }
    }

    // --- generate_password: guarantee tests ---

    #[test]
    fn guaranteed_upper_lower_numbers_symbols() {
        for _ in 0..50 {
            let pw = generate_password(12, true, true, true, true).unwrap();
            assert!(contains_upper(&pw), "missing uppercase in: {pw}");
            assert!(contains_lower(&pw), "missing lowercase in: {pw}");
            assert!(contains_digit(&pw), "missing digit in: {pw}");
            assert!(contains_symbol(&pw), "missing symbol in: {pw}");
        }
    }

    #[test]
    fn guaranteed_upper_numbers_symbols_no_lower() {
        for _ in 0..50 {
            let pw = generate_password(12, true, false, true, true).unwrap();
            assert!(contains_upper(&pw), "missing uppercase in: {pw}");
            assert!(!contains_lower(&pw), "unexpected lowercase in: {pw}");
            assert!(contains_digit(&pw), "missing digit in: {pw}");
            assert!(contains_symbol(&pw), "missing symbol in: {pw}");
        }
    }

    #[test]
    fn guaranteed_lower_numbers() {
        for _ in 0..50 {
            let pw = generate_password(8, false, true, true, false).unwrap();
            assert!(contains_lower(&pw), "missing lowercase in: {pw}");
            assert!(contains_digit(&pw), "missing digit in: {pw}");
            assert!(!contains_upper(&pw), "unexpected uppercase in: {pw}");
            assert!(!contains_symbol(&pw), "unexpected symbol in: {pw}");
        }
    }

    #[test]
    fn guaranteed_at_minimum_length() {
        for _ in 0..50 {
            let pw = generate_password(4, true, true, true, true).unwrap();
            assert_eq!(pw.len(), 4);
            assert!(contains_upper(&pw), "missing uppercase in: {pw}");
            assert!(contains_lower(&pw), "missing lowercase in: {pw}");
            assert!(contains_digit(&pw), "missing digit in: {pw}");
            assert!(contains_symbol(&pw), "missing symbol in: {pw}");
        }
    }
}
