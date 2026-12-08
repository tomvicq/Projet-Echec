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
    for ligne in plateau {
        let mut texte = String::new();
        for case in ligne {
            texte.push(symbole(case[0], case[1]));
            texte.push(' ');
        }
        println!("{}", texte);
    }
}

pub fn symbole(piece: i32, joueur: i32) -> char {
    let c = SYMBOLES[piece as usize];
    if joueur == 1 { c.to_ascii_uppercase() } else { c }
}

pub fn afficher_jouable(jouable: &[[bool; 8]; 8]) {
    for ligne in jouable {
        for b in ligne {
            print!("{} ", if *b { 1 } else { 0 });
        }
        println!();
    }
}