use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let total = {
        INPUTS[S::SLOT]
        .trim()
        .lines()
        .map(str::parse::<Box>)
        .map(Result::unwrap)
        .map(Box::ribbon_needed)
        .sum::<usize>()
    };
    println!("total ribbon: {total}")
}

#[cfg(test)]
mod test_examples {
    use super::*;
    
    #[test]
    fn eg_inline_0() {
        let b: Box = include_str!("input.eg.inline.0.txt").parse().unwrap();
        assert_eq!(b.min_face_perimeter(),10);
        assert_eq!(b.volume(),24);
        assert_eq!(b.ribbon_needed(), 34)
    }

    #[test]
    fn eg_inline_1() {
        let b: Box = include_str!("input.eg.inline.1.txt").parse().unwrap();
        assert_eq!(b.min_face_perimeter(),4);
        assert_eq!(b.volume(),10);
        assert_eq!(b.ribbon_needed(), 14)
    }
}