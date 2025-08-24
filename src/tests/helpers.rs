#[cfg(test)]
mod tests {
    use crate::helpers::{ALPHABETS, random_number, random_string};

    #[test]
    fn test_random_string() {
        let min_length = 5;
        let max_length = 10;
        let random_string = random_string(min_length, max_length, &ALPHABETS.to_vec());
        assert!(!random_string.is_empty());
        assert!(random_string.len() >= min_length && random_string.len() <= max_length);
        assert!(!random_string.contains(" "));
    }

    #[test]
    fn test_random_number() {
        let min = 1;
        let max = 10;
        let number = random_number(min, max);
        assert!(number >= min && number <= max);
        let number2 = random_number(min, max);
        assert_ne!(number, number2, "Random numbers should not be equal");
    }
}
