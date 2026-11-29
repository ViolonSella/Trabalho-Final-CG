
// Arquivo para calculos de iluminacao

use crate::matematica::Vetor3;
use crate::geometria::{calcular_centroide_face, calcular_normais_vertices, Malha};


pub struct Ilum{ 
    pub il:Vetor3,
    pub ila:Vetor3,
    pub l:Vetor3,
    pub kamb:Vetor3,
    pub kd:Vetor3,
    pub ks:Vetor3,
    pub n: f64,
}

impl Ilum{
    pub fn generate_specs(il:Vetor3, ila:Vetor3, l:Vetor3, kamb:Vetor3, kd:Vetor3, ks:Vetor3, n:f64)->Self{
       Self{
        il,
        ila,
        l,
        kamb,
        kd,
        ks,
        n
       } 
    }
}

pub fn calcular_r(vetor_l:Vetor3, vetor_n: Vetor3)-> Vetor3{
    let vetor_r:Vetor3= (((vetor_l.escalar(2)).produto_escalar(vetor_n)).produto_vetorial(vetor_n)).subtrair(vetor_l);
}

pub fn calcular_luminosidade_poliedro(poliedro:&Malha, vrp: Vetor3, lum_specs: Ilum){
    let lum_face: Vec<Vetor3>;
    let result: Vetor3;
    let intensidade_ambiente :Vetor3;
    let intensidade_difusa:Vetor3;
    let intensidade_difusa_especular: Vetor3;

    for i in 0..poliedro.faces.len(){
        let L :Vetor3 = lum_specs.l.subtrair(calcular_centroide_face(poliedro)[i]).normalizar();
        let N :Vetor3 = (calcular_normais_vertices(poliedro, true).0[i]).normalizar();
        let R :Vetor3 = calcular_r(L, N);
        let S :Vetor3 = vrp.subtrair(calcular_centroide_face(poliedro)[i]).normalizar();   
        let cos_theta:f64 = N.produto_escalar(L);
        let cos_alpha:f64 = R.produto_escalar(S);
        intensidade_ambiente = lum_specs.ila.mult_componentes(lum_specs.kamb);
        intensidade_difusa_especular = lum_specs.il.mult_componentes((lum_specs.kd.mult_componentes(N.produto_vetorial(L))).somar((lum_specs.ks.mult_componentes(R.produto_vetorial(S))).powf(lum_specs.n)));
        result=(intensidade_ambiente.somar(intensidade_ambiente)).somar(intensidade_difusa_especular);
        lum_face.push(result);
    }
}