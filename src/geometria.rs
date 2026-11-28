// Arquivo aramzenador das estruturas geometricas dos objetos do jogo

pub struct Vertex {
    pub x: f32, pub y: f32, pub z: f32,
}

pub struct Edge {
    pub origin: usize,  
    pub destiny: usize,  
}

pub struct Face {
    pub base_edge: Edge, 
}

pub struct Polyhedron {
    pub vertexes: Vec<Vertex>, 
    pub edges: Vec<Edge>,   
    pub faces: Vec<Face>,
}   

pub fn polyhedrons(){
    
    vec<Polyhedron> polyhedrons = Vec_with_capacity(4);

    //Cubo
    let mut cubo = Polyhedron {
        vertexes: [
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
        edges:  [   
                    Edge{origin: self.vertexes[0] , destiny:self.vertexes[1]}, //Base
                    Edge{origin: self.vertexes[1] , destiny:self.vertexes[2]},
                    Edge{origin: self.vertexes[2] , destiny:self.vertexes[3]},
                    Edge{origin: self.vertexes[3] , destiny:self.vertexes[0]},
                    
                    Edge{origin: self.vertexes[4] , destiny:self.vertexes[5]}, //Topo
                    Edge{origin: self.vertexes[5] , destiny:self.vertexes[6]},
                    Edge{origin: self.vertexes[6] , destiny:self.vertexes[7]},
                    Edge{origin: self.vertexes[7] , destiny:self.vertexes[4]},

                    Edge{origin: self.vertexes[8] , destiny:self.vertexes[9]}, //Esquerda
                    Edge{origin: self.vertexes[9] , destiny:self.vertexes[10]},
                    Edge{origin: self.vertexes[10] , destiny:self.vertexes[11]},
                    Edge{origin: self.vertexes[11] , destiny:self.vertexes[8]},
                    
                    Edge{origin: self.vertexes[12] , destiny:self.vertexes[13]}, //Direita
                    Edge{origin: self.vertexes[13] , destiny:self.vertexes[14]},
                    Edge{origin: self.vertexes[15] , destiny:self.vertexes[16]},
                    Edge{origin: self.vertexes[16] , destiny:self.vertexes[12]},
                    
                    Edge{origin: self.vertexes[17] , destiny:self.vertexes[18]}, //Frente
                    Edge{origin: self.vertexes[18] , destiny:self.vertexes[19]},
                    Edge{origin: self.vertexes[19] , destiny:self.vertexes[20]},
                    Edge{origin: self.vertexes[20] , destiny:self.vertexes[17]},
                    
                    Edge{origin: self.vertexes[21] , destiny:self.vertexes[22]}, //Fundo
                    Edge{origin: self.vertexes[22] , destiny:self.vertexes[23]},
                    Edge{origin: self.vertexes[23] , destiny:self.vertexes[24]},
                    Edge{origin: self.vertexes[24] , destiny:self.vertexes[21]},

                ],
        faces:  [
                Edge{origin: self.vertexes[0] , destiny:self.vertexes[1]}, //Base
                Edge{origin: self.vertexes[4] , destiny:self.vertexes[5]}, //Topo
                Edge{origin: self.vertexes[8] , destiny:self.vertexes[9]}, //Esquerda
                Edge{origin: self.vertexes[12] , destiny:self.vertexes[13]}, //Direita
                Edge{origin: self.vertexes[17] , destiny:self.vertexes[18]}, //Frente
                Edge{origin: self.vertexes[21] , destiny:self.vertexes[22]}, //Fundo
                ],
    };

    // Triacontaedro rômbico (32 vértices, 60 arestas, 30 faces rômbicas)
    let mut triacontahedron = Polyhedron {
        vertexes: [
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
        edges: [
            // Frente
            Edge { origin: self.vertexes[20], destiny: self.vertexes[12] }, // Frente
            Edge { origin: self.vertexes[12], destiny: self.vertexes[24] },
            Edge { origin: self.vertexes[24], destiny: self.vertexes[21] },
            Edge { origin: self.vertexes[21], destiny: self.vertexes[13] },
            Edge { origin: self.vertexes[13], destiny: self.vertexes[20] },

            Edge { origin: self.vertexes[20], destiny: self.vertexes[0] },
            Edge { origin: self.vertexes[21], destiny: self.vertexes[1] },
            Edge { origin: self.vertexes[24], destiny: self.vertexes[8] },
            Edge { origin: self.vertexes[12], destiny: self.vertexes[4] },
            Edge { origin: self.vertexes[13], destiny: self.vertexes[5] },

            // Fundo
            Edge { origin: self.vertexes[22], destiny: self.vertexes[16] }, // Fundo
            Edge { origin: self.vertexes[16], destiny: self.vertexes[25] },
            Edge { origin: self.vertexes[25], destiny: self.vertexes[23] },
            Edge { origin: self.vertexes[23], destiny: self.vertexes[17] },
            Edge { origin: self.vertexes[17], destiny: self.vertexes[22] },

            Edge { origin: self.vertexes[22], destiny: self.vertexes[2] },
            Edge { origin: self.vertexes[23], destiny: self.vertexes[3] },
            Edge { origin: self.vertexes[25], destiny: self.vertexes[9] },
            Edge { origin: self.vertexes[16], destiny: self.vertexes[4] },
            Edge { origin: self.vertexes[17], destiny: self.vertexes[5] },

            // Esquerda
            Edge { origin: self.vertexes[26], destiny: self.vertexes[13] }, // Esquerda
            Edge { origin: self.vertexes[13], destiny: self.vertexes[10] },
            Edge { origin: self.vertexes[10], destiny: self.vertexes[15] },
            Edge { origin: self.vertexes[15], destiny: self.vertexes[27] },
            Edge { origin: self.vertexes[27], destiny: self.vertexes[11] },

            Edge { origin: self.vertexes[26], destiny: self.vertexes[1] },
            Edge { origin: self.vertexes[27], destiny: self.vertexes[3] },
            Edge { origin: self.vertexes[15], destiny: self.vertexes[7] },
            Edge { origin: self.vertexes[17], destiny: self.vertexes[11] },
            Edge { origin: self.vertexes[11], destiny: self.vertexes[26] },

            // Direita
            Edge { origin: self.vertexes[24], destiny: self.vertexes[8] }, // Direita
            Edge { origin: self.vertexes[8], destiny: self.vertexes[14] },
            Edge { origin: self.vertexes[14], destiny: self.vertexes[25] },
            Edge { origin: self.vertexes[25], destiny: self.vertexes[9] },
            Edge { origin: self.vertexes[9], destiny: self.vertexes[18] },

            Edge { origin: self.vertexes[24], destiny: self.vertexes[12] },
            Edge { origin: self.vertexes[14], destiny: self.vertexes[6] },
            Edge { origin: self.vertexes[18], destiny: self.vertexes[3] },
            Edge { origin: self.vertexes[16], destiny: self.vertexes[9] },
            Edge { origin: self.vertexes[8], destiny: self.vertexes[0] },

            // Topo
            Edge { origin: self.vertexes[28], destiny: self.vertexes[4] }, // Topo
            Edge { origin: self.vertexes[4], destiny: self.vertexes[12] },
            Edge { origin: self.vertexes[12], destiny: self.vertexes[29] },
            Edge { origin: self.vertexes[29], destiny: self.vertexes[5] },
            Edge { origin: self.vertexes[5], destiny: self.vertexes[13] },

            Edge { origin: self.vertexes[28], destiny: self.vertexes[16] },
            Edge { origin: self.vertexes[29], destiny: self.vertexes[17] },
            Edge { origin: self.vertexes[4], destiny: self.vertexes[0] },
            Edge { origin: self.vertexes[5], destiny: self.vertexes[2] },
            Edge { origin: self.vertexes[28], destiny: self.vertexes[29] },

            // Base
            Edge { origin: self.vertexes[30], destiny: self.vertexes[6] }, // Base
            Edge { origin: self.vertexes[6], destiny: self.vertexes[14] },
            Edge { origin: self.vertexes[14], destiny: self.vertexes[31] },
            Edge { origin: self.vertexes[31], destiny: self.vertexes[7] },
            Edge { origin: self.vertexes[7], destiny: self.vertexes[15] },

            Edge { origin: self.vertexes[30], destiny: self.vertexes[18] },
            Edge { origin: self.vertexes[31], destiny: self.vertexes[19] },
            Edge { origin: self.vertexes[6], destiny: self.vertexes[1] },
            Edge { origin: self.vertexes[7], destiny: self.vertexes[3] },
            Edge { origin: self.vertexes[30], destiny: self.vertexes[31] },
        ],
        faces: [
            // 30 faces rômbicas agrupadas por região
            Edge { origin: self.vertexes[20], destiny: self.vertexes[12] }, // Frente 1
            Edge { origin: self.vertexes[20], destiny: self.vertexes[24] }, // Frente 2
            Edge { origin: self.vertexes[20], destiny: self.vertexes[21] }, // Frente 3
            Edge { origin: self.vertexes[20], destiny: self.vertexes[13] }, // Frente 4
            Edge { origin: self.vertexes[21], destiny: self.vertexes[14] }, // Frente 5

            Edge { origin: self.vertexes[22], destiny: self.vertexes[16] }, // Fundo 1
            Edge { origin: self.vertexes[22], destiny: self.vertexes[25] }, // Fundo 2
            Edge { origin: self.vertexes[22], destiny: self.vertexes[23] }, // Fundo 3
            Edge { origin: self.vertexes[22], destiny: self.vertexes[17] }, // Fundo 4
            Edge { origin: self.vertexes[23], destiny: self.vertexes[19] }, // Fundo 5

            Edge { origin: self.vertexes[26], destiny: self.vertexes[13] }, // Esquerda 1
            Edge { origin: self.vertexes[26], destiny: self.vertexes[10] }, // Esquerda 2
            Edge { origin: self.vertexes[26], destiny: self.vertexes[15] }, // Esquerda 3
            Edge { origin: self.vertexes[27], destiny: self.vertexes[10] }, // Esquerda 4
            Edge { origin: self.vertexes[27], destiny: self.vertexes[17] }, // Esquerda 5

            Edge { origin: self.vertexes[24], destiny: self.vertexes[8] }, // Direita 1
            Edge { origin: self.vertexes[24], destiny: self.vertexes[14] }, // Direita 2
            Edge { origin: self.vertexes[25], destiny: self.vertexes[8] }, // Direita 3
            Edge { origin: self.vertexes[25], destiny: self.vertexes[16] }, // Direita 4
            Edge { origin: self.vertexes[25], destiny: self.vertexes[18] }, // Direita 5

            Edge { origin: self.vertexes[28], destiny: self.vertexes[4] }, // Topo 1
            Edge { origin: self.vertexes[28], destiny: self.vertexes[12] }, // Topo 2
            Edge { origin: self.vertexes[28], destiny: self.vertexes[16] }, // Topo 3
            Edge { origin: self.vertexes[29], destiny: self.vertexes[5] }, // Topo 4
            Edge { origin: self.vertexes[29], destiny: self.vertexes[17] }, // Topo 5

            Edge { origin: self.vertexes[30], destiny: self.vertexes[6] }, // Base 1
            Edge { origin: self.vertexes[30], destiny: self.vertexes[14] }, // Base 2
            Edge { origin: self.vertexes[30], destiny: self.vertexes[18] }, // Base 3
            Edge { origin: self.vertexes[31], destiny: self.vertexes[7] }, // Base 4
            Edge { origin: self.vertexes[31], destiny: self.vertexes[19] }, // Base 5
        ],
    };

    //Cilindro de 8 lados
    let mut cylinder = Polyhedron {
        vertexes: [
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
        edges: [
            // Base (8 arestas)
            Edge { origin: self.vertexes[0], destiny: self.vertexes[1] }, // Base
            Edge { origin: self.vertexes[1], destiny: self.vertexes[2] },
            Edge { origin: self.vertexes[2], destiny: self.vertexes[3] },
            Edge { origin: self.vertexes[3], destiny: self.vertexes[4] },
            Edge { origin: self.vertexes[4], destiny: self.vertexes[5] },
            Edge { origin: self.vertexes[5], destiny: self.vertexes[6] },
            Edge { origin: self.vertexes[6], destiny: self.vertexes[7] },
            Edge { origin: self.vertexes[7], destiny: self.vertexes[0] },

            // Topo (8 arestas)
            Edge { origin: self.vertexes[8], destiny: self.vertexes[9] }, // Topo
            Edge { origin: self.vertexes[9], destiny: self.vertexes[10] },
            Edge { origin: self.vertexes[10], destiny: self.vertexes[11] },
            Edge { origin: self.vertexes[11], destiny: self.vertexes[12] },
            Edge { origin: self.vertexes[12], destiny: self.vertexes[13] },
            Edge { origin: self.vertexes[13], destiny: self.vertexes[14] },
            Edge { origin: self.vertexes[14], destiny: self.vertexes[15] },
            Edge { origin: self.vertexes[15], destiny: self.vertexes[8] },

            // Laterais (8 arestas verticais conectando base ao topo)
            Edge { origin: self.vertexes[0], destiny: self.vertexes[8] }, // Lado 0
            Edge { origin: self.vertexes[1], destiny: self.vertexes[9] }, // Lado 1
            Edge { origin: self.vertexes[2], destiny: self.vertexes[10] }, // Lado 2
            Edge { origin: self.vertexes[3], destiny: self.vertexes[11] }, // Lado 3
            Edge { origin: self.vertexes[4], destiny: self.vertexes[12] }, // Lado 4
            Edge { origin: self.vertexes[5], destiny: self.vertexes[13] }, // Lado 5
            Edge { origin: self.vertexes[6], destiny: self.vertexes[14] }, // Lado 6
            Edge { origin: self.vertexes[7], destiny: self.vertexes[15] }, // Lado 7
        ],
        faces: [
            Edge { origin: self.vertexes[0], destiny: self.vertexes[1] }, // Base
            Edge { origin: self.vertexes[8], destiny: self.vertexes[9] }, // Topo
            Edge { origin: self.vertexes[0], destiny: self.vertexes[8] }, // Lateral 0
            Edge { origin: self.vertexes[1], destiny: self.vertexes[9] }, // Lateral 1
            Edge { origin: self.vertexes[2], destiny: self.vertexes[10] }, // Lateral 2
            Edge { origin: self.vertexes[3], destiny: self.vertexes[11] }, // Lateral 3
            Edge { origin: self.vertexes[4], destiny: self.vertexes[12] }, // Lateral 4
            Edge { origin: self.vertexes[5], destiny: self.vertexes[13] }, // Lateral 5
            Edge { origin: self.vertexes[6], destiny: self.vertexes[14] }, // Lateral 6
            Edge { origin: self.vertexes[7], destiny: self.vertexes[15] }, // Lateral 7
        ],
    };

    polyhedrons.push(cubo);
    polyhedrons.push(triacontahedron);
    polyhedrons.push(cylinder);

}

