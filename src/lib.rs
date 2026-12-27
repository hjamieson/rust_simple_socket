fn add_up(nums: &[i32]) -> i32 {
    let mut tot = 0;
    for n in nums {
        tot += n;
    }
    tot
}

pub fn parse_nums(input: &str) -> Result<Vec<i32>, String> {
    let mut result = Vec::new();
    if input.is_empty() {
        return Err("empty input".to_string());
    }

    let trimmed = input.trim(); // remove trailing \n.

    for s in trimmed.split(&[' ', '_', ',']) {
        if s.trim().len() > 0 {
            let value = s.trim().parse::<i32>();
            if value.is_err() {
                return Err(format!("cannot parse {s:?}"));
            }
            result.push(value.unwrap());
        }
    }
    Ok(result)
}

pub fn parse_input_and_sum(input: &str) -> Result<i32, String> {
    let numbers = parse_nums(input)?;
    Ok(add_up(&numbers))
}

#[test]
fn add_up_test() {
    let nums = [4, 5, 6];
    assert_eq!(add_up(&nums), 15);
}

#[test]
fn lib_parse_test() {
    let input = "10,11 12";
    let parsed = parse_nums(input);
    println!("{parsed:?}");
    assert!(parsed.is_ok());
    assert_eq!(add_up(&parsed.unwrap()), 33);

    assert!(parse_nums("10 20 3o").is_err());
}

#[test]
fn lib_parse_from_input() {
    assert!(parse_input_and_sum("10 20 30").is_ok());
    assert!(parse_input_and_sum("10 20 30\n").is_ok());
    assert_eq!(parse_input_and_sum("10 20 30").unwrap(), 60);
    assert!(parse_input_and_sum("10 20 ,30").is_ok());
    assert!(parse_input_and_sum("10 2s 30").is_err());
}

#[test]
fn lib_test_mut_ref() {
    let mut v = vec![1, 2, 3];
    let vr = &mut v;
    assert_eq!(vr[0], 1);
    vr.push(4);
    assert_eq!(v[3], 4);
}
