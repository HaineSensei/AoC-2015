use std::{error::Error, fmt::Display, str::FromStr};

pub mod a;
pub mod b;

const INPUTS : [&str; 1] = [
    include_str!("input.txt"),
];

#[derive(Clone, Copy)]
struct Box {
    length: usize,
    width: usize,
    height: usize
}

#[derive(Debug)]
struct ParseBoxError(String);

impl Display for ParseBoxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"Could not parse \"{}\" as a Box", self.0)
    }
}

impl Error for ParseBoxError {}

impl FromStr for Box {
    type Err = ParseBoxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let components = s.split('x').map(|x| x.parse()).collect::<Result<Vec<_>,_>>();
        if let Ok(components) = components {
            if components.len() != 3 {
                Err(ParseBoxError(s.to_string()))
            } else {
                Ok(Box { length: components[0], width: components[1], height: components[2] })
            }
        } else {
            Err(ParseBoxError(s.to_string()))
        }
    }
}

impl Box {
    fn face_areas(self) -> [usize;3] {
        let Self {length:l, height:h, width:w} = self;
        [l*h, h*w, w*l]
    }

    fn surface_area(self) -> usize {
        let faces = self.face_areas();
        2*faces.iter().sum::<usize>()
    }

    fn min_face_area(self) -> usize {
        let faces = self.face_areas();
        faces.into_iter().min().unwrap()
    }

    fn wrapping_paper_needed(self) -> usize {
        let faces = self.face_areas();
        2*faces.iter().sum::<usize>() + faces.into_iter().min().unwrap()
    }

    fn face_perimeters(self) -> [usize;3] {
        let Self {length:l, height:h, width:w} = self;
        [l+h, h+w, w+l].map(|x|x*2)
    }

    fn min_face_perimeter(self) -> usize {
        self.face_perimeters().into_iter().min().unwrap()
    }

    fn volume(self) -> usize {
        let Self {length:l, height:h, width:w} = self;
        l*h*w
    }

    fn ribbon_needed(self) -> usize {
        self.min_face_perimeter() + self.volume()
    }
}