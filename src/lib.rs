pub fn combinations_for(total: u64, used: u64) -> u64 {
    if used > total {
        return 0;
    }

    factorial(total) / (factorial(used) * factorial(total - used))
}

pub fn arrangements_for(total: u64, used: u64) -> u64 {
    if used > total {
        return 0;
    }

    factorial(total) / factorial(total - used)
}

pub fn permutations_for(total: u64) -> u64
{
    factorial(total)
}

pub fn rule_of_product(possibilities: &[u64]) -> u64
{
    let mut output = possibilities[0];

    for possibility_count in &possibilities[1..] {
        output *= possibility_count;
    }
    output
}

pub fn rule_of_sum(exclusive_possibilities: &[u64]) -> u64
{
    let mut output = 0;

    for exclusive_possibility_count in exclusive_possibilities.iter()
    {
        output += exclusive_possibility_count;
    }

    output
}

pub fn factorial(of: u64) -> u64
{
    if of == 0 {
        return 1; // Return 1 because the only way to organize an empty set is keeping it as it is
    }

    let mut out: u64 = of;
    for i in (1..of).rev() {
        out *= i;
    }

    out
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_for_0_factorial()
    {
        let factorial_output = factorial(0);

        assert_eq!(factorial_output, 1);
    }

    #[test]
    fn test_for_1_factorial()
    {
        let factorial_output = factorial(1);

        assert_eq!(factorial_output, 1);
    }

    #[test]
    fn test_for_2_factorial()
    {
        let factorial_output = factorial(2);

        assert_eq!(factorial_output, 2);
    }

    #[test]
    fn test_for_3_factorial()
    {
        let factorial_output = factorial(3);

        assert_eq!(factorial_output, 6);
    }

    #[test]
    fn test_for_combination_0_5()
    {
        let combinations = combinations_for(0, 5);
        assert_eq!(combinations, 0); // It's impossible to organize this set, so, there are 0 ways
    }

    #[test]
    fn test_for_combination_0_0()
    {
        let combinations = combinations_for(0, 0);

        assert_eq!(combinations, 1);
    }

    #[test]
    fn test_for_combination_10_0()
    {
        let combinations = combinations_for(10, 0);

        assert_eq!(combinations, 1);
    }

    #[test]
    fn test_for_combination_10_10()
    {
        let combinations = combinations_for(10, 10);

        assert_eq!(combinations, 1);
    }

    #[test]
    fn test_for_combination_10_5()
    {
        let combinations = combinations_for(10, 5);

        assert_eq!(combinations, 252);
    }

    #[test]
    fn test_for_combination_10_1()
    {
        let combinations = combinations_for(10, 1);

        assert_eq!(combinations, 10);
    }

    #[test]
    fn test_for_arrangement_0_10()
    {
        let arrangements = arrangements_for(0, 10);

        assert_eq!(arrangements, 0); // It's impossible to organize this set, so, there are 0 ways
    }

    #[test]
    fn test_for_arrangement_0_0()
    {
        let arrangements = arrangements_for(0, 0);

        assert_eq!(arrangements, 1);
    }

    #[test]
    fn test_for_arrangement_10_0()
    {
        let arrangements = arrangements_for(10, 0);

        assert_eq!(arrangements, 1);
    }

    #[test]
    fn test_for_arrangement_10_10()
    {
        let arrangements = arrangements_for(10, 10);

        assert_eq!(arrangements, factorial(10));
    }

    #[test]
    fn test_for_arrangement_10_5()
    {
        let arrangements = arrangements_for(10, 5);

        assert_eq!(arrangements, 30240);
    }

    #[test]
    fn test_for_permutations_0()
    {
        let permutations = permutations_for(0);

        assert_eq!(permutations, 1);
    }

    #[test]
    fn test_for_permutations_1()
    {
        let permutations = permutations_for(1);

        assert_eq!(permutations, 1);
    }

    #[test]
    fn test_for_permutations_2()
    {
        let permutations = permutations_for(2);

        assert_eq!(permutations, 2);
    }

    #[test]
    fn test_for_permutations_3()
    {
        let permutations = permutations_for(3);

        assert_eq!(permutations, 6);
    }

    #[test]
    fn test_for_rule_of_product_0_0()
    {
        let result = rule_of_product(&vec![0, 0]);

        assert_eq!(result, 0);
    }

    #[test]
    pub fn test_for_rule_of_product_1_0()
    {
        let result = rule_of_product(&vec![1, 0]);

        assert_eq!(result, 0);
    }

    #[test]
    pub fn test_for_rule_of_product_1_1()
    {
        let result = rule_of_product(&vec![1, 1]);

        assert_eq!(result, 1);
    }

    #[test]
    pub fn test_for_rule_of_product_1_2()
    {
        let result = rule_of_product(&vec![1, 2]);

        assert_eq!(result, 2);
    }

    #[test]
    pub fn test_for_rule_of_product_3_2()
    {
        let result = rule_of_product(&vec![3, 2]);

        assert_eq!(result, 6);
    }

    #[test]
    pub fn test_for_rule_of_product_3_2_4()
    {
        let result = rule_of_product(&vec![3, 2, 4]);

        assert_eq!(result, 24);
    }

    #[test]
    pub fn test_for_rule_of_sum_0_0()
    {
        let result = rule_of_sum(&vec![0, 0]);

        assert_eq!(result, 0);
    }

    #[test]
    pub fn test_for_rule_of_sum_1_0()
    {
        let result = rule_of_sum(&vec![1, 0]);

        assert_eq!(result, 1);
    }

    #[test]
    pub fn test_for_rule_of_sum_3_2()
    {
        let result = rule_of_sum(&vec![3, 2]);

        assert_eq!(result, 5);
    }

    #[test]
    pub fn test_for_rule_of_sum_7_2()
    {
        let result = rule_of_sum(&vec![7, 2]);

        assert_eq!(result, 9);
    }
}
