
// Arquivo para calculos de iluminacao

use crate::matematica::Vetor3;

#[derive(Clone, Copy)]
pub struct Material {
    pub cor: Vetor3,
    pub ka: f64,
    pub kd: f64,
    pub ks: f64,
    pub brilho: f64,
    pub emissivo: bool,
}

#[derive(Clone, Copy)]
pub enum ModoSombreamento {
    Constante,
    Gouraud,
    Phong,
}

impl ModoSombreamento {
    pub fn proximo(self) -> Self {
        match self {
            Self::Constante => Self::Gouraud,
            Self::Gouraud => Self::Phong,
            Self::Phong => Self::Constante,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Constante => "CONSTANTE",
            Self::Gouraud => "GOURAUD",
            Self::Phong => "PHONG",
        }
    }
}

pub fn limitar_rgb(c: Vetor3) -> Vetor3 {
    Vetor3::novo(
        c.x.clamp(0.0, 255.0),
        c.y.clamp(0.0, 255.0),
        c.z.clamp(0.0, 255.0),
    )
}

pub fn modelo_iluminacao(
    pos_mundo: Vetor3,
    normal_mundo: Vetor3,
    mat: Material,
    pos_sol: Vetor3,
) -> Vetor3 {
    if mat.emissivo {
        return limitar_rgb(mat.cor);
    }

    let n = normal_mundo.normalizar();
    let dir_luz = pos_sol.subtrair(pos_mundo).normalizar();
    let pos_camera = Vetor3::novo(0.0, 2.0, 20.0);
    let dir_visao = pos_camera.subtrair(pos_mundo).normalizar();

    let fator_altura = ((pos_sol.y - 0.2) / 5.4).clamp(0.45, 1.0);
    let fator_dia = 0.75 + 0.65 * fator_altura;
    let intensidade_sol = 1.5;

    let tonalidade_luz = Vetor3::novo(
        1.0,
        0.72 + 0.28 * fator_altura,
        0.48 + 0.52 * fator_altura,
    );

    let ambiente = mat.cor.escalar(mat.ka * (0.65 + 0.50 * fator_altura));

    let n_ponto_l = n.produto_escalar(dir_luz).max(0.0);
    let difusa = mat
        .cor
        .mult_componentes(tonalidade_luz)
        .escalar(mat.kd * n_ponto_l * intensidade_sol * fator_dia);

    let fator_especular = if n_ponto_l > 0.0 {
        let reflexo = n.escalar(2.0 * n_ponto_l).subtrair(dir_luz).normalizar();
        let r_ponto_v = reflexo.produto_escalar(dir_visao).max(0.0);
        r_ponto_v.powf(mat.brilho) * mat.ks * intensidade_sol * fator_dia
    } else {
        0.0
    };

    let especular = Vetor3::novo(255.0, 255.0, 255.0)
        .mult_componentes(tonalidade_luz)
        .escalar(fator_especular);

    limitar_rgb(ambiente.somar(difusa).somar(especular))
}

pub fn sombreamento_constante(
    pos_face: Vetor3,
    normal_face: Vetor3,
    mat: Material,
    pos_sol: Vetor3,
) -> Vetor3 {
    modelo_iluminacao(pos_face, normal_face, mat, pos_sol)
}

pub fn gouraud(
    vertices_mundo: &[Vetor3],
    normais_vertices: &[Vetor3],
    mat: Material,
    pos_sol: Vetor3,
) -> Vec<Vetor3> {
    vertices_mundo
        .iter()
        .zip(normais_vertices.iter())
        .map(|(&pm, &nm)| modelo_iluminacao(pm, nm, mat, pos_sol))
        .collect()
}

pub fn phong(
    pos_mundo: Vetor3,
    normal_mundo: Vetor3,
    mat: Material,
    pos_sol: Vetor3,
) -> Vetor3 {
    modelo_iluminacao(pos_mundo, normal_mundo, mat, pos_sol)
}
