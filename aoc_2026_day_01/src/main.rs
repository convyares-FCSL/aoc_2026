fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the input file and parse its contents
    let arguments: Vec<String> = std::env::args().collect();
    let debug = arguments.contains(&String::from("--debug"));

    let filepath = "input/input.txt";
    let data = readfile(filepath)?;
    let parsed_data = parsefile(&data)?;
    if debug {
        println!("Parsed data: {:?}", parsed_data);
    }
   
    // Count the number of occurrences of each element and sort them
    let counts = count_elements(parsed_data);
    
    // Calculate the product of the top 3 elements
    let product = product_of_top_n(&counts, 3);
    println!("Product of top 3 elements: {}", product);

    // Calculate the product of the least 3 elements
    let least_product = product_of_least_n(&counts, 3);
    println!("Product of least 3 elements: {}", least_product);
    
    Ok(())
}

// Read the contents of a file and return it as a String
fn readfile(filename: &str) -> Result<String, std::io::Error> {
    let contents = std::fs::read_to_string(filename)?;
    println!("File read successfully: {}", filename);
    Ok(contents)
}

// Convert file contents into a vector of integers
fn parsefile(contents: &str) -> Result<Vec<i32>, std::num::ParseIntError> {
    let parsed_data: Result<Vec<i32>, std::num::ParseIntError> = contents
        .lines()
        .map(|line| line.parse::<i32>())
        .collect();
    println!("File parsed successfully");
    parsed_data
}

// Count the number of occurrences of each element in the vector and return a HashMap
fn count_elements(data: Vec<i32>) -> std::collections::HashMap<i32, i32> {
    let mut counts = std::collections::HashMap::new();
    for &value in &data {
        *counts.entry(value).or_insert(0) += 1;
    }
    counts
}

// Calculate the product of the top n elements in the HashMap
fn product_of_top_n(counts: &std::collections::HashMap<i32, i32>, n: usize) -> i32 {
    let mut pairs: Vec<(i32, i32)> = counts.iter().map(|(&key, &count)| (key, count)).collect();
    pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    pairs.iter().take(n).map(|&(key, _)| key).product()
}

// Calculate the product of the least n elements in the HashMap
fn product_of_least_n(counts: &std::collections::HashMap<i32, i32>, n: usize) -> i32 {
    let mut pairs: Vec<(i32, i32)> = counts.iter().map(|(&key, &count)| (key, count)).collect();
    pairs.sort_by_key(|&(_, count)| count);
    pairs.iter().take(n).map(|&(key, _)| key).product()
}

// Tests use input/test.txt. Expected answer: 57 * 43 * 76 = 186276
// Counts in test.txt: 57 x6, 43 x5, 76 x4, 78 x3, 45 x2, 55 x1
#[cfg(test)]
mod tests {
    use super::*;

    const TEST_FILE: &str = "input/test.txt";

    fn test_data() -> Vec<i32> {
        let contents = readfile(TEST_FILE).unwrap();
        parsefile(&contents).unwrap()
    }

    #[test]
    fn test_readfile() {
        let contents = readfile(TEST_FILE).unwrap();
        assert_eq!(contents.lines().count(), 21);
        assert_eq!(contents.lines().next(), Some("57"));
    }

    #[test]
    fn test_parsefile() {
        assert_eq!(
            test_data(),
            vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76]
        );
    }

    #[test]
    fn test_parsefile_rejects_bad_line() {
        assert!(parsefile("1\nabc\n3").is_err());
    }

    #[test]
    fn test_count_elements() {
        let counts = count_elements(test_data());
        assert_eq!(counts.get(&57), Some(&6));
        assert_eq!(counts.get(&43), Some(&5));
        assert_eq!(counts.get(&76), Some(&4));
        assert_eq!(counts.get(&55), Some(&1));
        assert_eq!(counts.len(), 6);
    }

    #[test]
    fn test_product_of_top_n() {
        let counts = count_elements(test_data());
        assert_eq!(product_of_top_n(&counts, 3), 186276);
    }

    #[test]
    fn test_product_of_top_n_small_n() {
        let counts = count_elements(test_data());
        assert_eq!(product_of_top_n(&counts, 1), 57);
        assert_eq!(product_of_top_n(&counts, 2), 57 * 43);
    }

    #[test]
    fn test_product_of_top_n_more_than_available() {
        // Only 2 distinct values: take(n) must not panic when n > len
        let counts = count_elements(vec![2, 2, 3]);
        assert_eq!(product_of_top_n(&counts, 5), 6);
    }
}
