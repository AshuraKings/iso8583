#[cfg(test)]
mod tests {
    use crate::helpers::{ALPHABETS, random_number, random_string};

    #[test]
    fn test_random_string() {
        let min_length = 5;
        let max_length = 10;
        let random_strin = random_string(min_length, max_length, &ALPHABETS.to_vec());
        assert!(!random_strin.is_empty());
        assert!(!random_strin.contains(" "));
        assert!(random_strin.chars().all(|c| ALPHABETS.contains(&c)));
    }

    #[test]
    fn test_random_number() {
        let min = 1;
        let max = 10;
        let number = random_number(min, max);
        assert!(number >= min && number <= max);
        let mut number2 = random_number(min, max);
        while number == number2 {
            number2 = random_number(min, max);
        }
        assert_ne!(number, number2, "Random numbers should not be equal");
    }
}
