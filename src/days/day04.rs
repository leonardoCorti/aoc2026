use log::{debug, trace};

pub fn minimum_cost(barcode: &str) -> usize {
    let code: Vec<_> = barcode.chars().collect();
    debug!("searching {barcode}");
    (1..=code.len())
        .find(|&k| {
            let valid = (0..k).all(|offset| {
                let chars: Vec<_> = code
                    .iter()
                    .skip(offset)
                    .step_by(k)
                    .filter(|&&c| c != '?')
                    .collect();
                trace!("k: {}, offset: {}, chars: {:?}", k, offset, chars);
                let valid = chars
                    .first()
                    .is_none_or(|first| chars.iter().all(|c| *c == *first));
                trace!("k: {}, offset: {}, valid: {}", k, offset, valid);
                valid
            });
            debug!("k: {k}, ALL offset valid: {valid}");
            valid
        })
        .expect("could not find a  repetition pattern even with max k")
}

pub fn part1(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(minimum_cost)
        .inspect(|&n| {
            debug!("summing {n}");
        })
        .sum::<usize>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let single_barcode: String = input.lines().map(|l| l.trim()).collect();
    debug!("the new barcode is {single_barcode}");
    minimum_cost(&single_barcode).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Once;
    static INIT: Once = Once::new();
    fn init_logger() {
        INIT.call_once(|| {
            env_logger::builder().is_test(true).try_init().ok();
        });
    }
    const EXAMPLE: &str = r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;
    const EXAMPLE_PART2: &str = r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;
    #[test]
    fn minimum_cost_test_1() {
        init_logger();
        assert_eq!(minimum_cost("rgbrgbrgbr"), 3);
    }
    #[test]
    fn minimum_cost_test_2() {
        init_logger();
        assert_eq!(minimum_cost("?rv"), 2);
    }
    #[test]
    fn minimum_cost_test_3() {
        init_logger();
        assert_eq!(minimum_cost("o??v???y"), 5);
    }
    #[test]
    fn minimum_cost_test_4() {
        init_logger();
        assert_eq!(minimum_cost("??bg?v??"), 4);
    }
    #[test]
    fn minimum_cost_test_5() {
        init_logger();
        assert_eq!(minimum_cost("??b?????"), 1);
    }
    #[test]
    fn minimum_cost_test_6() {
        init_logger();
        assert_eq!(minimum_cost("???"), 1);
    }
    #[test]
    fn part1_example() {
        init_logger();
        let result = part1(EXAMPLE.trim());
        assert_eq!(result, "16");
    }
    #[test]
    fn part2_example() {
        init_logger();
        let result = part2(EXAMPLE_PART2.trim());
        assert_eq!(result, "16");
    }
}
