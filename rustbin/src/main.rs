fn answer() -> u32 {
    42
}

fn main() {
    let mut buf = itoa::Buffer::new();
    println!("wrangle-test-fixture-rustbin {}", buf.format(answer()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn answer_is_42() {
        assert_eq!(super::answer(), 42);
    }
}
