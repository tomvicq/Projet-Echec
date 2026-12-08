mod constantes;
mod board;
mod mouvements;

use crate::constantes::*;
use crate::board::*;
use crate::mouvements::*;

fn main() {
    afficher(&plateau_init());
    let plateau = plateau_init;
    afficher_jouable(&jouable(&plateau(), (7,1)));
}

// Conditions :
// 1. Déplacement autorisé par les capacités de la pièce sans passer à travers des pièces
// 2. Jouer sur une case non alliée
// 3. Ne pas se mettre en échec
// 4. Ne pas sortir du plateau

fn est_dans_plateau((l,c):(i32,i32)) -> bool {
    (0..8).contains(&l) && (0..8).contains(&c)
}

fn jouable(plateau: &[[[i32;2];8];8], position:(usize,usize)) -> [[bool;8];8] {
    let mut l: usize = position.0;
    let mut c = position.1;
    let joueur=plateau[l][c][1];
    let piece=plateau[l][c][0];
    let mut jouable=[[false;8];8];
    let mut l = l as i32;
    let mut c = c as i32;
    if piece==PION {
        if joueur==1 {
            let mut i=1;
            while est_dans_plateau((l+i,c)) && i<3 && plateau[(l+i) as usize][c as usize][0]==VIDE  {
                jouable[(l+i) as usize][c as usize]=true;
                i=i+1;
            } } 
            else {
                let mut i=1;
            while est_dans_plateau((l-i,c)) && i<3 && plateau[(l-i) as usize][c as usize][0]==VIDE  {
                jouable[(l-i) as usize][c as usize]=true;
                i=i+1;
                } 
           }
    } else if piece == CAVALIER {
        const DEPL: [(i32,i32); 8] = [(2,1),(2,-1),(-2,1),(-2,-1),(1,2),(1,-2),(-1,2),(-1,-2)];
        for (dl, dc) in DEPL {
            let nl = l + dl;
            let nc = c + dc;
            if est_dans_plateau((nl,nc)) {
                let case = plateau[nl as usize][nc as usize];
                if case[0] == VIDE || case[1] != joueur {
                    jouable[nl as usize][nc as usize] = true;
                }
            }
    } 
  } jouable
}

