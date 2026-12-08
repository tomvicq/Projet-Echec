const VIDE : i32 = 0 ;
const PION: i32 = 1 ;
const TOUR : i32 = 2 ;
const CAVALIER: i32 = 3 ;
const FOU: i32 = 4 ;
const REINE: i32 = 5 ;
const ROI: i32 = 6 ;
const SYMBOLES: [char; 7] = ['.', 'p', 't', 'c', 'f', 'q', 'k'] ;

fn main() {
    afficher(&plateau_init());
    let plateau = plateau_init;
    afficher_jouable(&jouable(&plateau(), (7,1)));
}

fn plateau_init()-> [[[i32;2]; 8]; 8]  {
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

fn deplacement(plateau: &mut [[[i32;2];8];8],depart:(usize,usize),arrivee:(usize,usize)) {
    let piece:[i32;2]=plateau[depart.0][depart.1];
    plateau[depart.0][depart.1]=[VIDE,1];
    plateau[arrivee.0][arrivee.1]=piece;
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
    let mut l = position.0;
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

fn afficher(plateau: &[[[i32; 2]; 8]; 8]) {
    for ligne in plateau {
        let mut texte = String::new();
        for case in ligne {
            texte.push(symbole(case[0], case[1]));
            texte.push(' ');
        }
        println!("{}", texte);
    }
}

fn symbole(piece: i32, joueur: i32) -> char {
    let c = SYMBOLES[piece as usize];
    if joueur == 1 { c.to_ascii_uppercase() } else { c }
}

fn afficher_jouable(jouable: &[[bool; 8]; 8]) {
    for ligne in jouable {
        for b in ligne {
            print!("{} ", if *b { 1 } else { 0 });
        }
        println!();
    }
}