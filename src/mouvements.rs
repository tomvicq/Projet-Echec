use crate::constantes::*;
use crate::board::*;

pub fn deplacement(plateau: &mut [[[i32;2];8];8],depart:(usize,usize),arrivee:(usize,usize)) {
    let piece:[i32;2]=plateau[depart.0][depart.1];
    plateau[depart.0][depart.1]=[VIDE,1];
    plateau[arrivee.0][arrivee.1]=piece;
}

// Conditions :
// 1. Déplacement autorisé par les capacités de la pièce sans passer à travers des pièces
// 2. Jouer sur une case non alliée
// 3. Ne pas se mettre en échec
// 4. Ne pas sortir du plateau

pub fn est_dans_plateau((l,c):(i32,i32)) -> bool {
    (0..8).contains(&l) && (0..8).contains(&c)
}

/// Marque les cases atteignables en ligne droite dans chaque direction,
/// en s'arrêtant au premier obstacle (capture si c'est un ennemi).
pub fn glisser(plateau:[[[i32; 2]; 8]; 8], position: (usize, usize), directions: &[(i32, i32)], cases: &mut [[bool; 8]; 8]) {
    let joueur = plateau[position.0][position.1][1];
    for &(dl, dc) in directions {
        let mut nl = position.0 as i32 + dl;
        let mut nc = position.1 as i32 + dc;

        while est_dans_plateau((nl, nc)) {
            let case = plateau[nl as usize][nc as usize];
            if case[0] == VIDE {
                cases[nl as usize][nc as usize] = true;
            } else {
                if case[1] != joueur {
                    cases[nl as usize][nc as usize] = true; // capture
                }
                break; // obstacle : on ne va pas plus loin
            }
            nl += dl;
            nc += dc;
        }
    }
}

pub fn jouable(plateau: &[[[i32;2];8];8], position:(usize,usize)) -> [[bool;8];8] {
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
            let maxi = if position.0==1 {3} else {2};
            while est_dans_plateau((l+i,c)) && i<maxi && plateau[(l+i) as usize][c as usize][0]==VIDE  {
                jouable[(l+i) as usize][c as usize]=true;
                i=i+1;
            } } 
            else {
                let mut i=1;
                let maxi = if position.0==6 {3} else {2};
                while est_dans_plateau((l-i,c)) && i<maxi && plateau[(l-i) as usize][c as usize][0]==VIDE  {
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
        } else if piece == TOUR {
            const DIR_TOUR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            glisser(*plateau, position, &DIR_TOUR, &mut jouable);
        } else if piece == FOU {
            const DIR_FOU: [(i32, i32); 4] = [(1, 1), (-1, -1), (-1, 1), (1, -1)];
            glisser(*plateau, position, &DIR_FOU, &mut jouable);
        } else if piece == REINE {
            const DIR_REINE: [(i32, i32); 8] = [(1, 1), (-1, -1), (-1, 1), (1, -1), (1,0), (0,1), (-1,0), (0,-1)];
            glisser(*plateau, position, &DIR_REINE, &mut jouable);
        } else if piece == ROI {
            const DEPL: [(i32,i32); 8] = [(0,1),(1,1),(1,0),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)];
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
        }
    jouable
}