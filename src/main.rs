mod constantes;
mod board;
mod mouvements;

use crate::constantes::*;
use crate::board::*;
use crate::mouvements::*;
use std::io;

// Pour lire_coordonnees et convertir_case j'ai invoqué Claude

fn lire_coordonnees() -> (usize, usize) {
    loop {
        let mut entree = String::new();

        io::stdin()
            .read_line(&mut entree)
            .expect("Erreur de lecture");

        match convertir_case(&entree) {
            Some(position) => return position,
            None => println!("Case invalide ! Entrez une case entre a1 et h8 :"),
        }
    }
}

fn convertir_case(case: &str) -> Option<(usize, usize)> {
    let caracteres: Vec<char> = case.trim().chars().collect();

    if caracteres.len() != 2 {
        return None;
    }

    let colonne = caracteres[0].to_ascii_lowercase();
    let ligne = caracteres[1];

    if !('a'..='h').contains(&colonne) || !('1'..='8').contains(&ligne) {
        return None;
    }

    let c = (colonne as usize) - ('a' as usize);
    let l = 8 - ligne.to_digit(10)? as usize;

    Some((l, c))
}

fn compteur(tableau_bool: &[[bool;8];8]) -> i32 {
    let mut compteur: i32 = 0;
    for ligne in tableau_bool {
        for &case in ligne {
            if case {compteur = compteur + 1}
        }
    } compteur
}

fn main() { 
    let mut gagné = false;
    let mut tour=0;
    let mut plateau = plateau_init();
    while !gagné {
    afficher(&plateau);
   
    println!("Quelle pièce le joueur {} veut-il jouer ?", tour%2+1);
    let depart = lire_coordonnees();
    afficher_jouable(&jouable(&plateau, depart));
    
    
    println!("Quel coup le joueur {} veut-il jouer ?", tour%2+1);
    let arrivee = lire_coordonnees();
    
    deplacement(&mut plateau, depart, arrivee);
    tour=tour+1;

    println!("Le nombre de positions du plateau possibles au bout du demi-coup n°{} est de {}", tour, &positions_possibles(&plateau_init(), 1, tour))

}

    afficher(&plateau_init());
    let plateau = plateau_init;
    afficher_jouable(&jouable(&plateau(), (6,1)))
}

fn positions_possibles(plateau: &[[[i32; 2]; 8]; 8], joueur:i32, nb_tours:i32) -> i32 {
    let mut possible:[[bool;8];8]=[[false;8];8];
    let mut n:i32=0;
    if nb_tours == 0 { return 0; }
    for l in 0..8 {
        for c in 0..8 { if plateau[l][c][0]==VIDE || plateau[l][c][1]!=joueur {continue;}
            possible=jouable(&plateau, (l as usize, c as usize));
            for a in 0..8 {
                for b in 0..8 { 
                    if possible[a][b] { let mut copie = *plateau;
                        deplacement(&mut copie, (l as usize, c as usize), (a as usize, b as usize));
                        n=n+1+positions_possibles(&copie, 3-joueur, nb_tours-1);
                    }
                }
            }
    }    } n
}

// Conditions :
// 1. Déplacement autorisé par les capacités de la pièce sans passer à travers des pièces
// 2. Jouer sur une case non alliée
// 3. Ne pas se mettre en échec
// 4. Ne pas sortir du plateau

fn est_dans_plateau((l,c):(i32,i32)) -> bool {
    (0..8).contains(&l) && (0..8).contains(&c)
}

/// Marque les cases atteignables en ligne droite dans chaque direction,
/// en s'arrêtant au premier obstacle (capture si c'est un ennemi).
fn glisser(plateau:[[[i32; 2]; 8]; 8], position: (usize, usize), directions: &[(i32, i32)], cases: &mut [[bool; 8]; 8]) {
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
        } else if piece == FOU {
            const DIR_REINE: [(i32, i32); 8] = [(1, 1), (-1, -1), (-1, 1), (1, -1), (1,0), (0,1), (-1,0), (0,-1)];
            glisser(*plateau, position, &DIR_REINE, &mut jouable);
        } else if piece == ROI {
            const DEPL: [(i32,i32); 8] = [(0,1),(1,1),(1,0),(-1,1),(0,-1),(-1,-1),(0,-1),(1,-1)];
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