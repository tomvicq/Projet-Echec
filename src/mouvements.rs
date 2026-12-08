use crate::constantes::*;
use crate::board::*;

pub fn deplacement(plateau: &mut [[[i32;2];8];8],depart:(usize,usize),arrivee:(usize,usize)) {
    let piece:[i32;2]=plateau[depart.0][depart.1];
    plateau[depart.0][depart.1]=[VIDE,1];
    plateau[arrivee.0][arrivee.1]=piece;
}