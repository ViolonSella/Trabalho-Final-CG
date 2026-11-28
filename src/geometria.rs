// Arquivo armazenador das estruturas geometricas dos objetos do jogo
use crate::matematica::{Matriz4, Vetor3} 
#[derive(Clone)] 
pub struct Malha {
    pub vertices: Vec<Vetor3>, 
    pub faces: Vec<Vec<usize>>,
} 

pub fn criar_malha_cubo(aresta: f64) -> Malha {
    let h = aresta * 0.5;
    let vertices = vec![
        Vetor3::novo(-h, -h, h),
        Vetor3::novo(h, -h, h),
        Vetor3::novo(h, h, h),
        Vetor3::novo(-h, h, h),
        Vetor3::novo(-h, -h, -h),
        Vetor3::novo(h, -h, -h),
        Vetor3::novo(h, h, -h),
        Vetor3::novo(-h, h, -h),
    ];
    let faces = vec![
        vec![0, 1, 2, 3],
        vec![1, 5, 6, 2],
        vec![5, 4, 7, 6],
        vec![4, 0, 3, 7],
        vec![3, 2, 6, 7],
        vec![4, 5, 1, 0],
    ];
    Malha { vertices, faces }
}

pub fn criar_malha_esfera(raio: f64, pilhas: usize, fatias: usize) -> Malha {
    let mut vertices = vec![Vetor3::novo(0.0, raio, 0.0)];
    for i in 1..pilhas {
        let phi = std::f64::consts::PI * (i as f64) / (pilhas as f64);
        let (sin_phi, cos_phi) = phi.sin_cos();
        for j in 0..fatias {
            let theta = 2.0 * std::f64::consts::PI * (j as f64) / (fatias as f64);
            let (sin_th, cos_th) = theta.sin_cos();
            vertices.push(Vetor3::novo(
                raio * sin_phi * cos_th,
                raio * cos_phi,
                raio * sin_phi * sin_th,
            ));
        }
    }
    vertices.push(Vetor3::novo(0.0, -raio, 0.0));

    let mut faces = Vec::new();
    let idx_topo = 0;
    let idx_base = vertices.len() - 1;

    for j in 0..fatias {
        let j_prox = (j + 1) % fatias;
        faces.push(vec![idx_topo, 1 + j, 1 + j_prox]);
    }

    for i in 0..(pilhas - 2) {
        let inicio_linha = 1 + i * fatias;
        let inicio_prox = 1 + (i + 1) * fatias;
        for j in 0..fatias {
            let j_prox = (j + 1) % fatias;
            let p0 = inicio_linha + j;
            let p1 = inicio_linha + j_prox;
            let p2 = inicio_prox + j_prox;
            let p3 = inicio_prox + j;
            faces.push(vec![p0, p3, p2, p1]);
        }
    }

    let inicio_ultima = 1 + (pilhas - 2) * fatias;
    for j in 0..fatias {
        let j_prox = (j + 1) % fatias;
        faces.push(vec![idx_base, inicio_ultima + j_prox, inicio_ultima + j]);
    }

    Malha { vertices, faces }
} 

pub fn criar_malha_cacto(fator_escala: f64) -> Malha {
    let partes = [
        (0.0, 0.75, 0.0, 0.32, 1.50, 0.32),
        (-0.34, 0.90, 0.0, 0.20, 0.55, 0.20),
        (0.34, 0.70, 0.0, 0.20, 0.50, 0.20),
    ];
// ----------------------------------FUNCAO A SER DISCUTIDA-------------------------------
impl Polyhedron{
    pub fn generate(opcao:u16, initpoint: Vertex)->Self{
        match opcao{
            1=> // Cubo
                Self{
                    vertexes: vec! [
                    Vertex{x:initpoint.x as f32, y:initpoint.y as f32, z:initpoint.z as f32}, //Base 
                    Vertex{x:initpoint.x+5 as f32, y:initpoint.y as f32, z:initpoint.z as f32},
                    Vertex{x:initpoint.x as f32, y:initpoint.y as f32, z:initpoint.z+5 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:initpoint.y as f32, z:initpoint.z+5 as f32},
                                                                
                    Vertex{x:initpoint.x as f32, y:initpoint.y+5 as f32, z:initpoint.z as f32}, //Topo 
                    Vertex{x:initpoint.x+5 as f32, y:initpoint.y+5 as f32, z:initpoint.z as f32},
                    Vertex{x:initpoint.x as f32, y:initpoint.y+5 as f32, z:initpoint.z+5 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:initpoint.y+5 as f32, z:initpoint.z+5 as f32},

                    Vertex{x:initpoint.x as f32, y:0 as f32, z:-2 as f32}, //Esquerda 
                    Vertex{x:initpoint.x as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:initpoint.x as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:initpoint.x as f32, y:5 as f32, z:0 as f32},
                    
                    Vertex{x:initpoint.x+5 as f32, y:0 as f32, z:-2 as f32}, //Direita
                    Vertex{x:initpoint.x+5 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:5 as f32, z:2 as f32},

                    Vertex{x:initpoint.x as f32, y:0 as f32, z:2 as f32}, //Frente
                    Vertex{x:initpoint.x as f32, y:5 as f32, z:2 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:initpoint.x+5 as f32, y:5 as f32, z:2 as f32},
                    
                    Vertex{x:2 as f32, y:0 as f32, z:-2 as f32}, //Fundo
                    Vertex{x:2 as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:-2 as f32, y:0 as f32, z:-2 as f32},
                    Vertex{x:-2 as f32, y:5 as f32, z:-2 as f32}                    
                ],
                edges: vec! [   
                    Edge{origin: 0, destiny: 1}, //Base
                    Edge{origin: 1, destiny: 2},
                    Edge{origin: 2, destiny: 3},
                    Edge{origin: 3, destiny: 0},
                    
                    Edge{origin: 4, destiny: 5}, //Topo
                    Edge{origin: 5, destiny: 6},
                    Edge{origin: 6, destiny: 7},
                    Edge{origin: 7 , destiny: 4},

                    Edge{origin:  8 , destiny: 9}, //Esquerda
                    Edge{origin:  9 , destiny: 10},
                    Edge{origin:  10 , destiny: 11},
                    Edge{origin:  11 , destiny: 8},
                    
                    Edge{origin:  12 , destiny: 13}, //Direita
                    Edge{origin:  13 , destiny: 14},
                    Edge{origin:  14 , destiny: 15},
                    Edge{origin:  15 , destiny: 12},
                    
                    Edge{origin:  16 , destiny: 17}, //Frente
                    Edge{origin:  17 , destiny: 18},
                    Edge{origin:  18 , destiny: 19},
                    Edge{origin:  19, destiny: 16},
                    
                    Edge{origin:  20 , destiny: 21}, //Fundo
                    Edge{origin:  21 , destiny: 22},
                    Edge{origin:  22 , destiny: 23},
                    Edge{origin:  23 , destiny: 20},

                ],
                faces: vec! [
                    Face{base_edge: 0}, //Base
                    Face{base_edge: 4}, //Topo
                    Face{base_edge: 8}, //Esquerda
                    Face{base_edge: 12}, //Direita
                    Face{base_edge: 16}, //Frente
                    Face{base_edge: 20}, //Fundo
                ],
            }
            ,   
            2=> // Esfera geodesica
                Self{

                }
            ,   
            3=> // Cilindro decagonal
                Self{

                }
            ,   
            _=>return Err("Polyhedron::generate -> opcao invalida")
        }
    }
}


pub fn polyhedrons(){
    
    let mut polyhedrons = Vec::with_capacity(5);

    // Cilindro de 8 lados
    let mut cylinder = Polyhedron {
        vertexes: vec! [
    
            Vertex { x: 2 as f32, y: 0 as f32, z: 0 as f32 }, 
            Vertex { x: 1.4142135 as f32, y: 0 as f32, z: 1.4142135 as f32 },
            Vertex { x: 0 as f32, y: 0 as f32, z: 2 as f32 }, 
            Vertex { x: -1.4142135 as f32, y: 0 as f32, z: 1.4142135 as f32 }, 
            Vertex { x: -2 as f32, y: 0 as f32, z: 0 as f32 }, 
            Vertex { x: -1.4142135 as f32, y: 0 as f32, z: -1.4142135 as f32 }, 
            Vertex { x: 0 as f32, y: 0 as f32, z: -2 as f32 }, 
            Vertex { x: 1.4142135 as f32, y: 0 as f32, z: -1.4142135 as f32 }, 

            // Topo (y = 5) - 8 vértices octogonais
            Vertex { x: 2 as f32, y: 5 as f32, z: 0 as f32 }, 
            Vertex { x: 1.4142135 as f32, y: 5 as f32, z: 1.4142135 as f32 }, 
            Vertex { x: 0 as f32, y: 5 as f32, z: 2 as f32 }, 
            Vertex { x: -1.4142135 as f32, y: 5 as f32, z: 1.4142135 as f32 }, 
            Vertex { x: -2 as f32, y: 5 as f32, z: 0 as f32 }, 
            Vertex { x: -1.4142135 as f32, y: 5 as f32, z: -1.4142135 as f32 },
            Vertex { x: 0 as f32, y: 5 as f32, z: -2 as f32 },
            Vertex { x: 1.4142135 as f32, y: 5 as f32, z: -1.4142135 as f32 },
        ],
        edges: vec! [
            // Base (8 arestas: índices 0..7)
            Edge { origin: 0, destiny: 1 }, // Base
            Edge { origin: 1, destiny: 2 },
            Edge { origin: 2, destiny: 3 },
            Edge { origin: 3, destiny: 4 },
            Edge { origin: 4, destiny: 5 },
            Edge { origin: 5, destiny: 6 },
            Edge { origin: 6, destiny: 7 },
            Edge { origin: 7, destiny: 0 },

            // Topo (8 arestas: índices 8..15)
            Edge { origin: 8, destiny: 9 }, // Topo
            Edge { origin: 9, destiny: 10 },
            Edge { origin: 10, destiny: 11 },
            Edge { origin: 11, destiny: 12 },
            Edge { origin: 12, destiny: 13 },
            Edge { origin: 13, destiny: 14 },
            Edge { origin: 14, destiny: 15 },
            Edge { origin: 15, destiny: 8 },

            // Laterais (8 arestas verticais conectando base ao topo: índices 16..23)
            Edge { origin: 0, destiny: 8 }, // Lado 0
            Edge { origin: 1, destiny: 9 }, // Lado 1
            Edge { origin: 2, destiny: 10 }, // Lado 2
            Edge { origin: 3, destiny: 11 }, // Lado 3
            Edge { origin: 4, destiny: 12 }, // Lado 4
            Edge { origin: 5, destiny: 13 }, // Lado 5
            Edge { origin: 6, destiny: 14 }, // Lado 6
            Edge { origin: 7, destiny: 15 }, // Lado 7
        ],
        faces: vec! [
            Face { base_edge: 0 },  // Base (primeira aresta da base: índice 0)
            Face { base_edge: 8 },  // Topo (primeira aresta do topo: índice 8)
            Face { base_edge: 16 }, // Lateral 0 (primeira aresta lateral: índice 16)
            Face { base_edge: 17 }, // Lateral 1
            Face { base_edge: 18 }, // Lateral 2
            Face { base_edge: 19 }, // Lateral 3
            Face { base_edge: 20 }, // Lateral 4
            Face { base_edge: 21 }, // Lateral 5
            Face { base_edge: 22 }, // Lateral 6
            Face { base_edge: 23 }, // Lateral 7
        ],
    };

    polyhedrons.push(cubo);
    polyhedrons.push(cylinder);
    
}

pub fn normais_faces_cubo(Polyhedron: cubo){

<<<<<<< HEAD
}
=======
}
>>>>>>> 8944398399ad256b36c4474d4e0847d711dd5eaa
