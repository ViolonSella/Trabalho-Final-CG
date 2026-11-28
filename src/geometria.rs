// Arquivo armazenador das estruturas geometricas dos objetos do jogo

pub struct Vertex {
    pub x: f32, pub y: f32, pub z: f32,
}

pub struct Edge {
    pub origin: usize,  
    pub destiny: usize,  
}

pub struct Face {
    pub base_edge: usize, 
}

pub struct Polyhedron {
    pub vertexes: Vec<Vertex>, 
    pub edges: Vec<Edge>,   
    pub faces: Vec<Face>,
}   

pub fn polyhedrons(){
    
    let mut polyhedrons = Vec::with_capacity(5);

    //Cubo
let mut cubo = Polyhedron {
        vertexes: vec! [
                    Vertex{x:2 as f32, y:0 as f32, z:-2 as f32}, //Base 
                    Vertex{x:-2 as f32, y:0 as f32, z:-2 as f32},
                    Vertex{x:2 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:-2 as f32, y:0 as f32, z:2 as f32},
                                                                
                    Vertex{x:2 as f32, y:5 as f32, z:-2 as f32}, //Topo 
                    Vertex{x:-2 as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:2 as f32, y:5 as f32, z:2 as f32},
                    Vertex{x:-2 as f32, y:5 as f32, z:2 as f32},

                    Vertex{x:2 as f32, y:0 as f32, z:-2 as f32}, //Esquerda 
                    Vertex{x:2 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:2 as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:2 as f32, y:5 as f32, z:0 as f32},
                    
                    Vertex{x:-2 as f32, y:0 as f32, z:-2 as f32}, //Direita
                    Vertex{x:-2 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:-2 as f32, y:5 as f32, z:-2 as f32},
                    Vertex{x:-2 as f32, y:5 as f32, z:2 as f32},

                    Vertex{x:2 as f32, y:0 as f32, z:2 as f32}, //Frente
                    Vertex{x:2 as f32, y:5 as f32, z:2 as f32},
                    Vertex{x:-2 as f32, y:0 as f32, z:2 as f32},
                    Vertex{x:-2 as f32, y:5 as f32, z:2 as f32},
                    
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
    };

    // Triacontaedro rômbico (32 vértices, 60 arestas, 30 faces rômbicas)
    let mut triacontahedron = Polyhedron {
        vertexes: vec! [
            // 12 vértices de um icosaedro (camada externa maior, raio ~ 1.902)
            Vertex { x: 0 as f32, y: 1 as f32, z: 1.618034 as f32 }, // Frente-topo
            Vertex { x: 0 as f32, y: -1 as f32, z: 1.618034 as f32 }, // Frente-base
            Vertex { x: 0 as f32, y: 1 as f32, z: -1.618034 as f32 }, // Fundo-topo
            Vertex { x: 0 as f32, y: -1 as f32, z: -1.618034 as f32 }, // Fundo-base

            Vertex { x: 1 as f32, y: 1.618034 as f32, z: 0 as f32 }, // Topo-frente-direita
            Vertex { x: -1 as f32, y: 1.618034 as f32, z: 0 as f32 }, // Topo-frente-esquerda
            Vertex { x: 1 as f32, y: -1.618034 as f32, z: 0 as f32 }, // Base-frente-direita
            Vertex { x: -1 as f32, y: -1.618034 as f32, z: 0 as f32 }, // Base-frente-esquerda

            Vertex { x: 1.618034 as f32, y: 0 as f32, z: 1 as f32 }, // Direita-frente
            Vertex { x: 1.618034 as f32, y: 0 as f32, z: -1 as f32 }, // Direita-fundo
            Vertex { x: -1.618034 as f32, y: 0 as f32, z: 1 as f32 }, // Esquerda-frente
            Vertex { x: -1.618034 as f32, y: 0 as f32, z: -1 as f32 }, // Esquerda-fundo

            // 20 vértices de um dodecaedro (camada interna/média, escala phi)
            Vertex { x: 1.618034 as f32, y: 1.618034 as f32, z: 1.618034 as f32 }, // Topo-direita-frente
            Vertex { x: -1.618034 as f32, y: 1.618034 as f32, z: 1.618034 as f32 }, // Topo-esquerda-frente
            Vertex { x: 1.618034 as f32, y: -1.618034 as f32, z: 1.618034 as f32 }, // Base-direita-frente
            Vertex { x: -1.618034 as f32, y: -1.618034 as f32, z: 1.618034 as f32 }, // Base-esquerda-frente

            Vertex { x: 1.618034 as f32, y: 1.618034 as f32, z: -1.618034 as f32 }, // Topo-direita-fundo
            Vertex { x: -1.618034 as f32, y: 1.618034 as f32, z: -1.618034 as f32 }, // Topo-esquerda-fundo
            Vertex { x: 1.618034 as f32, y: -1.618034 as f32, z: -1.618034 as f32 }, // Base-direita-fundo
            Vertex { x: -1.618034 as f32, y: -1.618034 as f32, z: -1.618034 as f32 }, // Base-esquerda-fundo

            Vertex { x: 0 as f32, y: 0.618034 as f32, z: 2.618034 as f32 }, // Frente-superior
            Vertex { x: 0 as f32, y: -0.618034 as f32, z: 2.618034 as f32 }, // Frente-inferior
            Vertex { x: 0 as f32, y: 0.618034 as f32, z: -2.618034 as f32 }, // Fundo-superior
            Vertex { x: 0 as f32, y: -0.618034 as f32, z: -2.618034 as f32 }, // Fundo-inferior

            Vertex { x: 2.618034 as f32, y: 0 as f32, z: 0.618034 as f32 }, // Direita-frente-ext
            Vertex { x: 2.618034 as f32, y: 0 as f32, z: -0.618034 as f32 }, // Direita-fundo-ext
            Vertex { x: -2.618034 as f32, y: 0 as f32, z: 0.618034 as f32 }, // Esquerda-frente-ext
            Vertex { x: -2.618034 as f32, y: 0 as f32, z: -0.618034 as f32 }, // Esquerda-fundo-ext

            Vertex { x: 0.618034 as f32, y: 2.618034 as f32, z: 0 as f32 }, // Topo-direita-ext
            Vertex { x: -0.618034 as f32, y: 2.618034 as f32, z: 0 as f32 }, // Topo-esquerda-ext
            Vertex { x: 0.618034 as f32, y: -2.618034 as f32, z: 0 as f32 }, // Base-direita-ext
            Vertex { x: -0.618034 as f32, y: -2.618034 as f32, z: 0 as f32 }, // Base-esquerda-ext
        ],
        edges: vec! [
            // Frente
            Edge { origin: 20, destiny: 12 }, // Frente (índice 0)
            Edge { origin: 12, destiny: 24 },
            Edge { origin: 24, destiny: 21 },
            Edge { origin: 21, destiny: 13 },
            Edge { origin: 13, destiny: 20 },

            Edge { origin: 20, destiny: 0 },
            Edge { origin: 21, destiny: 1 },
            Edge { origin: 24, destiny: 8 },
            Edge { origin: 12, destiny: 4 },
            Edge { origin: 13, destiny: 5 },

            // Fundo
            Edge { origin: 22, destiny: 16 }, // Fundo (índice 10)
            Edge { origin: 16, destiny: 25 },
            Edge { origin: 25, destiny: 23 },
            Edge { origin: 23, destiny: 17 },
            Edge { origin: 17, destiny: 22 },

            Edge { origin: 22, destiny: 2 },
            Edge { origin: 23, destiny: 3 },
            Edge { origin: 25, destiny: 9 },
            Edge { origin: 16, destiny: 4 },
            Edge { origin: 17, destiny: 5 },

            // Esquerda
            Edge { origin: 26, destiny: 13 }, // Esquerda (índice 20)
            Edge { origin: 13, destiny: 10 },
            Edge { origin: 10, destiny: 15 },
            Edge { origin: 15, destiny: 27 },
            Edge { origin: 27, destiny: 11 },

            Edge { origin: 26, destiny: 1 },
            Edge { origin: 27, destiny: 3 },
            Edge { origin: 15, destiny: 7 },
            Edge { origin: 17, destiny: 11 },
            Edge { origin: 11, destiny: 26 },

            // Direita
            Edge { origin: 24, destiny: 8 }, // Direita (índice 30)
            Edge { origin: 8, destiny: 14 },
            Edge { origin: 14, destiny: 25 },
            Edge { origin: 25, destiny: 9 },
            Edge { origin: 9, destiny: 18 },

            Edge { origin: 24, destiny: 12 },
            Edge { origin: 14, destiny: 6 },
            Edge { origin: 18, destiny: 3 },
            Edge { origin: 16, destiny: 9 },
            Edge { origin: 8, destiny: 0 },

            // Topo
            Edge { origin: 28, destiny: 4 }, // Topo (índice 40)
            Edge { origin: 4, destiny: 12 },
            Edge { origin: 12, destiny: 29 },
            Edge { origin: 29, destiny: 5 },
            Edge { origin: 5, destiny: 13 },

            Edge { origin: 28, destiny: 16 },
            Edge { origin: 29, destiny: 17 },
            Edge { origin: 4, destiny: 0 },
            Edge { origin: 5, destiny: 2 },
            Edge { origin: 28, destiny: 29 },

            // Base
            Edge { origin: 30, destiny: 6 }, // Base (índice 50)
            Edge { origin: 6, destiny: 14 },
            Edge { origin: 14, destiny: 31 },
            Edge { origin: 31, destiny: 7 },
            Edge { origin: 7, destiny: 15 },

            Edge { origin: 30, destiny: 18 },
            Edge { origin: 31, destiny: 19 },
            Edge { origin: 6, destiny: 1 },
            Edge { origin: 7, destiny: 3 },
            Edge { origin: 30, destiny: 31 },
        ],
        faces: vec! [
            // 30 faces rômbicas agrupadas por região (índices da primeira aresta de cada face)
            Face { base_edge: 0 },  // Frente 1
            Face { base_edge: 1 },  // Frente 2
            Face { base_edge: 2 },  // Frente 3
            Face { base_edge: 3 },  // Frente 4
            Face { base_edge: 4 },  // Frente 5

            Face { base_edge: 10 }, // Fundo 1
            Face { base_edge: 11 }, // Fundo 2
            Face { base_edge: 12 }, // Fundo 3
            Face { base_edge: 13 }, // Fundo 4
            Face { base_edge: 14 }, // Fundo 5

            Face { base_edge: 20 }, // Esquerda 1
            Face { base_edge: 21 }, // Esquerda 2
            Face { base_edge: 22 }, // Esquerda 3
            Face { base_edge: 23 }, // Esquerda 4
            Face { base_edge: 24 }, // Esquerda 5

            Face { base_edge: 30 }, // Direita 1
            Face { base_edge: 31 }, // Direita 2
            Face { base_edge: 32 }, // Direita 3
            Face { base_edge: 33 }, // Direita 4
            Face { base_edge: 34 }, // Direita 5

            Face { base_edge: 40 }, // Topo 1
            Face { base_edge: 41 }, // Topo 2
            Face { base_edge: 42 }, // Topo 3
            Face { base_edge: 43 }, // Topo 4
            Face { base_edge: 44 }, // Topo 5

            Face { base_edge: 50 }, // Base 1
            Face { base_edge: 51 }, // Base 2
            Face { base_edge: 52 }, // Base 3
            Face { base_edge: 53 }, // Base 4
            Face { base_edge: 54 }, // Base 5
        ],
    };

    // Cilindro de 8 lados (mantendo o nome da variável `tetrahedron` conforme o código enviado)
    let mut tetrahedron = Polyhedron {
        vertexes: vec! [
            // Base (y = 0) - 8 vértices octogonais
            Vertex { x: 2 as f32, y: 0 as f32, z: 0 as f32 }, // Base 0 (0°)
            Vertex { x: 1.4142135 as f32, y: 0 as f32, z: 1.4142135 as f32 }, // Base 1 (45°)
            Vertex { x: 0 as f32, y: 0 as f32, z: 2 as f32 }, // Base 2 (90°)
            Vertex { x: -1.4142135 as f32, y: 0 as f32, z: 1.4142135 as f32 }, // Base 3 (135°)
            Vertex { x: -2 as f32, y: 0 as f32, z: 0 as f32 }, // Base 4 (180°)
            Vertex { x: -1.4142135 as f32, y: 0 as f32, z: -1.4142135 as f32 }, // Base 5 (225°)
            Vertex { x: 0 as f32, y: 0 as f32, z: -2 as f32 }, // Base 6 (270°)
            Vertex { x: 1.4142135 as f32, y: 0 as f32, z: -1.4142135 as f32 }, // Base 7 (315°)

            // Topo (y = 5) - 8 vértices octogonais
            Vertex { x: 2 as f32, y: 5 as f32, z: 0 as f32 }, // Topo 8 (0°)
            Vertex { x: 1.4142135 as f32, y: 5 as f32, z: 1.4142135 as f32 }, // Topo 9 (45°)
            Vertex { x: 0 as f32, y: 5 as f32, z: 2 as f32 }, // Topo 10 (90°)
            Vertex { x: -1.4142135 as f32, y: 5 as f32, z: 1.4142135 as f32 }, // Topo 11 (135°)
            Vertex { x: -2 as f32, y: 5 as f32, z: 0 as f32 }, // Topo 12 (180°)
            Vertex { x: -1.4142135 as f32, y: 5 as f32, z: -1.4142135 as f32 }, // Topo 13 (225°)
            Vertex { x: 0 as f32, y: 5 as f32, z: -2 as f32 }, // Topo 14 (270°)
            Vertex { x: 1.4142135 as f32, y: 5 as f32, z: -1.4142135 as f32 }, // Topo 15 (315°)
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
    polyhedrons.push(triacontahedron);
    polyhedrons.push(tetrahedron);
    
}

