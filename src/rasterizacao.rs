// Arquivo para fillpoly e pipeline de alvy ray 

use crate::iluminacao::{limitar_rgb, phong, Material, ModoSombreamento};
use crate::matematica::{Vetor3, VerticeProjetado};

#[derive(Clone, Copy)]
pub struct AtributoVertice {
    pub profundidade: f64,
    pub mundo: Vetor3,
    pub extra: Vetor3,
}

impl AtributoVertice {
    pub fn somar(self, outro: Self) -> Self {
        Self {
            profundidade: self.profundidade + outro.profundidade,
            mundo: self.mundo.somar(outro.mundo),
            extra: self.extra.somar(outro.extra),
        }
    }

    pub fn subtrair(self, outro: Self) -> Self {
        Self {
            profundidade: self.profundidade - outro.profundidade,
            mundo: self.mundo.subtrair(outro.mundo),
            extra: self.extra.subtrair(outro.extra),
        }
    }

    pub fn escalar(self, s: f64) -> Self {
        Self {
            profundidade: self.profundidade * s,
            mundo: self.mundo.escalar(s),
            extra: self.extra.escalar(s),
        }
    }
}

pub struct ArestaAtiva {
    pub y_inicio: i32,
    pub y_fim: i32,
    pub x: f64,
    pub dx_dy: f64,
    pub atributo: AtributoVertice,
    pub d_atributo_dy: AtributoVertice,
}

pub fn passo_aresta_incremental(
    p0: VerticeProjetado,
    p1: VerticeProjetado,
    a0: AtributoVertice,
    a1: AtributoVertice,
) -> Option<ArestaAtiva> {
    let dy = p1.v - p0.v;
    if dy <= 1e-7 {
        return None;
    }
    let y_inicio = p0.v.ceil() as i32;
    let y_fim = p1.v.floor() as i32;
    if y_inicio > y_fim {
        return None;
    }

    let pre_passo = (y_inicio as f64) - p0.v;
    let dx_dy = (p1.u - p0.u) / dy;
    let d_atributo_dy = a1.subtrair(a0).escalar(1.0 / dy);

    let x = p0.u + pre_passo * dx_dy;
    let atributo = a0.somar(d_atributo_dy.escalar(pre_passo));

    Some(ArestaAtiva {
        y_inicio,
        y_fim,
        x,
        dx_dy,
        atributo,
        d_atributo_dy,
    })
}

pub fn desenhar_linha_2d(
    fb: &mut [Vetor3],
    largura: usize,
    altura: usize,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    cor: Vetor3,
) {
    let mut cx = x0;
    let mut cy = y0;
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut erro = dx - dy;

    loop {
        if cx >= 0 && cy >= 0 && (cx as usize) < largura && (cy as usize) < altura {
            fb[(cy as usize) * largura + (cx as usize)] = cor;
        }
        if cx == x1 && cy == y1 {
            break;
        }
        let e2 = 2 * erro;
        if e2 > -dy {
            erro -= dy;
            cx += sx;
        }
        if e2 < dx {
            erro += dx;
            cy += sy;
        }
    }
}

//Devaneio + Z-Buffer ajustado!
#[allow(clippy::too_many_arguments)]
pub fn preencher_poligono(
    fb: &mut [Vetor3],
    zbuffer: &mut [f64],
    largura: usize,
    altura: usize,
    poligono_proj: &[VerticeProjetado],
    atributos: &[AtributoVertice],
    mat: Material,
    pos_sol: Vetor3,
    modo: ModoSombreamento,
    cor_face: Vetor3,
    apenas_wireframe: bool,
) {
    let m = poligono_proj.len();
    if m < 3 {
        return;
    }

    if apenas_wireframe {
        let cor_arame = Vetor3::novo(25.0, 25.0, 25.0);
        for i in 0..m {
            let a = poligono_proj[i];
            let b = poligono_proj[(i + 1) % m];
            desenhar_linha_2d(
                fb,
                largura,
                altura,
                a.u.round() as i32,
                a.v.round() as i32,
                b.u.round() as i32,
                b.v.round() as i32,
                cor_arame,
            );
        }
        return;
    }

    let mut arestas = Vec::new();
    for i in 0..m {
        let j = (i + 1) % m;
        let (p0, p1, a0, a1) = if poligono_proj[i].v <= poligono_proj[j].v {
            (poligono_proj[i], poligono_proj[j], atributos[i], atributos[j])
        } else {
            (poligono_proj[j], poligono_proj[i], atributos[j], atributos[i])
        };

        if let Some(aresta) = passo_aresta_incremental(p0, p1, a0, a1) {
            arestas.push(aresta);
        }
    }

    if arestas.is_empty() {
        return;
    }

    let y_min = arestas.iter().map(|a| a.y_inicio).min().unwrap_or(0).max(0);
    let y_max = arestas
        .iter()
        .map(|a| a.y_fim)
        .max()
        .unwrap_or(-1)
        .min((altura as i32) - 1);
    if y_min > y_max {
        return;
    }

    for a in &mut arestas {
        if a.y_inicio < y_min {
            let pular = (y_min - a.y_inicio) as f64;
            a.x += pular * a.dx_dy;
            a.atributo = a.atributo.somar(a.d_atributo_dy.escalar(pular));
        }
    }

    for y in y_min..=y_max {
        let mut ativas: Vec<(f64, AtributoVertice)> = arestas
            .iter()
            .filter(|a| a.y_inicio <= y && y <= a.y_fim)
            .map(|a| (a.x, a.atributo))
            .collect();

        if ativas.len() >= 2 {
            ativas.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let mut idx = 0;
            while idx + 1 < ativas.len() {
                let (mut x0, mut a0) = ativas[idx];
                let (mut x1, mut a1) = ativas[idx + 1];
                if x1 < x0 {
                    std::mem::swap(&mut x0, &mut x1);
                    std::mem::swap(&mut a0, &mut a1);
                }

                let x_inicio = (x0.ceil() as i32).max(0);
                let x_fim = (x1.floor() as i32).min((largura as i32) - 1);
                if x_inicio <= x_fim {
                    let extensao = x1 - x0;
                    let d_faixa = if extensao > 1e-7 {
                        a1.subtrair(a0).escalar(1.0 / extensao)
                    } else {
                        AtributoVertice {
                            profundidade: 0.0,
                            mundo: Vetor3::novo(0.0, 0.0, 0.0),
                            extra: Vetor3::novo(0.0, 0.0, 0.0),
                        }
                    };

                    let mut atual = a0.somar(d_faixa.escalar((x_inicio as f64) - x0));
                    for x in x_inicio..=x_fim {
                        let idx_px = (y as usize) * largura + (x as usize);
                        if atual.profundidade < zbuffer[idx_px] {
                            zbuffer[idx_px] = atual.profundidade;
                            fb[idx_px] = match modo {
                                ModoSombreamento::Constante => cor_face,
                                ModoSombreamento::Gouraud => limitar_rgb(atual.extra),
                                ModoSombreamento::Phong => phong(atual.mundo, atual.extra, mat, pos_sol),
                            };
                        }
                        atual = atual.somar(d_faixa);
                    }
                }
                idx += 2;
            }
        }

        for a in &mut arestas {
            if y >= a.y_inicio && (y + 1) <= a.y_fim {
                a.x += a.dx_dy;
                a.atributo = a.atributo.somar(a.d_atributo_dy);
            }
        }
    }
}
