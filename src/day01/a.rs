use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let floor = INPUTS[S::SLOT].chars().fold(
        0,
        |mut floor, c| { 
            match c {
                '(' => floor+=1,
                ')' => floor-=1,
                _ => panic!("unexpected character"),
            }
            floor
        }
    );
    if S::EXAMPLE {
        match S::SLOT-1 {
            0 | 1      => assert_eq!(floor,0),
            2 | 3 | 4  => assert_eq!(floor,3),
            5 | 6      => assert_eq!(floor,-1),
            7 | 8      => assert_eq!(floor,-3),
            _          => panic!("unexpected example slot")
        }
    } else {
        println!("floor: {floor}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;
    
    #[test]
    fn eg0() {
        solve::<Example<0>>()
    }

    #[test]
    fn eg1() {
        solve::<Example<1>>()
    }

    #[test]
    fn eg2() {
        solve::<Example<2>>()
    }

    #[test]
    fn eg3() {
        solve::<Example<3>>()
    }

    #[test]
    fn eg4() {
        solve::<Example<4>>()
    }

    #[test]
    fn eg5() {
        solve::<Example<5>>()
    }

    #[test]
    fn eg6() {
        solve::<Example<6>>()
    }

    #[test]
    fn eg7() {
        solve::<Example<7>>()
    }

    #[test]
    fn eg8() {
        solve::<Example<8>>()
    }

    
}