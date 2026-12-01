use crate::matematica::{Matriz4, Vetor3};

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
        (0.0, 0.72, 0.0, 0.34, 0.72, 0.34),
        (-0.34, 0.86, 0.0, 0.20, 0.34, 0.20),
        (0.34, 0.66, 0.0, 0.20, 0.30, 0.20),
    ];
    let base = criar_malha_esfera(1.0, 8, 10);
    let mut todos_v = Vec::new();
    let mut todas_f = Vec::new();
    let mut deslocamento = 0;

    for (px, py, pz, sx, sy, sz) in partes {
        let m = Matriz4::transladar(px, py, pz).multiplicar_matrizes(Matriz4::escalar(sx, sy, sz));
        for &v in &base.vertices {
            todos_v.push(m.transformar_ponto(v).escalar(fator_escala));
        }
        for f in &base.faces {
            todas_f.push(f.iter().map(|&idx| idx + deslocamento).collect());
        }
        deslocamento += base.vertices.len();
    }
    Malha {
        vertices: todos_v,
        faces: todas_f,
    }
}

pub fn criar_malha_nuvem(fator_escala: f64) -> Malha {
    //Conjunto de esferas/elipsoides suaves para formar nuvens volumosas!
    let partes = [
        (0.0, 0.14, 0.0, 0.68, 0.42, 0.46),
        (-0.56, 0.02, 0.04, 0.46, 0.28, 0.36),
        (0.58, 0.0, -0.03, 0.48, 0.26, 0.36),
        (0.18, 0.26, 0.05, 0.40, 0.30, 0.34),
    ];
    let base = criar_malha_esfera(1.0, 8, 10);
    let mut todos_v = Vec::new();
    let mut todas_f = Vec::new();
    let mut deslocamento = 0;

    for (px, py, pz, sx, sy, sz) in partes {
        let m = Matriz4::transladar(px, py, pz).multiplicar_matrizes(Matriz4::escalar(sx, sy, sz));
        for &v in &base.vertices {
            todos_v.push(m.transformar_ponto(v).escalar(fator_escala));
        }
        for f in &base.faces {
            todas_f.push(f.iter().map(|&idx| idx + deslocamento).collect());
        }
        deslocamento += base.vertices.len();
    }
    Malha {
        vertices: todos_v,
        faces: todas_f,
    }
}

pub fn criar_malha_terreno(largura: f64, profundidade: f64, espessura: f64) -> Malha {
    let base = criar_malha_cubo(1.0);
    let m = Matriz4::transladar(0.0, -espessura * 0.5, 0.0)
        .multiplicar_matrizes(Matriz4::escalar(largura, espessura, profundidade));
    Malha {
        vertices: base.vertices.into_iter().map(|v| m.transformar_ponto(v)).collect(),
        faces: base.faces,
    }
}

pub fn criar_malha_marcador(lx: f64, ay: f64, pz: f64) -> Malha {
    let base = criar_malha_cubo(1.0);
    let m = Matriz4::escalar(lx, ay, pz);
    Malha {
        vertices: base.vertices.into_iter().map(|v| m.transformar_ponto(v)).collect(),
        faces: base.faces,
    }
}

pub fn calcular_normal_face(
    v0: Vetor3,
    v1: Vetor3,
    v2: Vetor3,
    dica_centro: Option<Vetor3>,
) -> Vetor3 {
    let mut n = v1.subtrair(v0).produto_vetorial(v2.subtrair(v0)).normalizar();
    if let Some(c) = dica_centro {
        if n.produto_escalar(v0.subtrair(c)) < 0.0 {
            n = n.escalar(-1.0);
        }
    }
    n
}

pub fn calcular_normais_vertices(
    malha: &Malha,
    para_fora_do_centro: bool,
) -> (Vec<Vetor3>, Vec<Vetor3>) {
    let centro = if para_fora_do_centro && !malha.vertices.is_empty() {
        let mut soma = Vetor3::novo(0.0, 0.0, 0.0);
        for &v in &malha.vertices {
            soma = soma.somar(v);
        }
        Some(soma.escalar(1.0 / (malha.vertices.len() as f64)))
    } else {
        None
    };

    let mut normais_faces = Vec::with_capacity(malha.faces.len());
    let mut acum_vertices = vec![Vetor3::novo(0.0, 0.0, 0.0); malha.vertices.len()];

    for f in &malha.faces {
        let p0 = malha.vertices[f[0]];
        let p1 = malha.vertices[f[1]];
        let p2 = malha.vertices[f[2]];
        let nf = calcular_normal_face(p0, p1, p2, centro);
        normais_faces.push(nf);
        for &vi in f {
            acum_vertices[vi] = acum_vertices[vi].somar(nf);
        }
    }

    let normais_vertices = acum_vertices.into_iter().map(|v| v.normalizar()).collect();
    (normais_faces, normais_vertices)
}
