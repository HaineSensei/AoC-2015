use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let total = {
        INPUTS[S::SLOT]
        .trim()
        .lines()
        .map(str::parse::<Box>)
        .map(Result::unwrap)
        .map(Box::wrapping_paper_needed)
        .sum::<usize>()
    };
    println!("total wrapping paper: {total}");
}

#[cfg(test)]
mod test_examples {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn eg_inline_0() {
        let b: Box = include_str!("input.eg.inline.0.txt").parse().unwrap();
        assert_eq!(HashSet::from(b.face_areas()),HashSet::from([6,12,8]));
        assert_eq!(b.surface_area(),52);
        assert_eq!(b.min_face_area(),6);
        assert_eq!(b.wrapping_paper_needed(), 58);
    }

    #[test]
    fn eg_inline_1() {
        let b: Box = include_str!("input.eg.inline.1.txt").parse().unwrap();
        assert_eq!(HashSet::from(b.face_areas()),HashSet::from([1,10]));
        assert_eq!(b.face_areas().iter().filter(|x|**x == 10).count(), 2);
        assert_eq!(b.surface_area(),42);
        assert_eq!(b.min_face_area(),1);
        assert_eq!(b.wrapping_paper_needed(), 43);
    }
}