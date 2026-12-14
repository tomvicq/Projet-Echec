use crate::constantes::*;
use crate::mouvements::*;

pub fn plateau_init()-> [[[i32;2]; 8]; 8]  {
    let mut plateau = [[[VIDE,1];8];8];
    for i in 0..8 {
        plateau[1][i]=[PION,1];
        plateau[6][i]=[PION,2];
    }
    plateau[0][0]=[TOUR,1];
    plateau[0][7]=[TOUR,1];
    plateau[7][0]=[TOUR,2];
    plateau[7][7]=[TOUR,2];
    plateau[0][1]=[CAVALIER,1];
    plateau[0][6]=[CAVALIER,1];
    plateau[7][1]=[CAVALIER,2];
    plateau[7][6]=[CAVALIER,2];
    plateau[0][2]=[FOU,1];
    plateau[0][5]=[FOU,1];
    plateau[7][2]=[FOU,2];
    plateau[7][5]=[FOU,2];
    plateau[0][3]=[REINE,1];
    plateau[0][4]=[ROI,1];
    plateau[7][3]=[REINE,2];
    plateau[7][4]=[ROI,2];
    plateau
    }

pub fn afficher(plateau: &[[[i32; 2]; 8]; 8]) {

    println!("    a b c d e f g h");

    for l in 0..8 {
        print!("{} | ", 8-l);

        for c in 0..8 {
            let piece = plateau[l][c][0];

            // À adapter selon tes constantes et ton affichage actuel
            if piece == VIDE {
                print!(". ");
            } else {
                print!("{} ", symbole(piece,plateau[l][c][1]));
            }
        }

        println!("| {}", 8-l);
    }

    println!("    a b c d e f g h");
}

pub fn symbole(piece: i32, joueur: i32) -> char {
    let c = SYMBOLES[piece as usize];
    if joueur == 1 { c.to_ascii_uppercase() } else { c }
}

pub fn afficher_jouable(jouable: &[[bool; 8]; 8]) {
    println!("    a b c d e f g h");

    for l in 0..8 {
        print!("{} | ", 8-l);

        for c in 0..8 {
            if jouable[l][c] {
                print!("X ");
            } else {
                print!(". ");
            }
        }

        println!("| {}", 8-l);
    }

    println!("    a b c d e f g h");
}