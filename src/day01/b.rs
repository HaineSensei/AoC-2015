use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    // uses Result, but Either or a custom enum would probably be better practice.
    let position = INPUTS[S::SLOT].chars().enumerate().fold(
        Ok(0),
        |floor, (idx,c)| { 
            if let Ok(mut floor) = floor {
                match c {
                    '(' => floor+=1,
                    ')' => floor-=1,
                    _ => panic!("unexpected character"),
                }
                if floor < 0 {
                    Err(idx+1)
                } else {
                    Ok(floor)
                }
            } else {
                floor
            }
        }
    );
    let position = position.unwrap_err();
    if S::EXAMPLE {
        match S::SLOT-1 {
            9  => assert_eq!(position,1),
            10 => assert_eq!(position,5),
            _  => panic!("unexpected example slot")
        }
    } else {
        println!("position: {position}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg9() {
        solve::<Example<9>>()
    }

    #[test]
    fn eg10() {
        solve::<Example<10>>()
    }

}