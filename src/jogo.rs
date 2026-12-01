use rand::Rng;

use crate::geometria::{
    calcular_normais_vertices, criar_malha_cacto, criar_malha_cubo, criar_malha_esfera,
    criar_malha_marcador, criar_malha_nuvem, criar_malha_terreno, Malha,
};
use crate::iluminacao::{gouraud, sombreamento_constante, Material, ModoSombreamento};
use crate::matematica::{projetar_ortografico, Matriz4, VerticeProjetado, Vetor3};
use crate::rasterizacao::{preencher_poligono, AtributoVertice};

pub fn verificar_colisao(
    centro_trex: Vetor3,
    meia_aresta: f64,
    centro_esfera: Vetor3,
    raio: f64,
) -> bool {
    let min_b = centro_trex.subtrair(Vetor3::novo(meia_aresta, meia_aresta, meia_aresta));
    let max_b = centro_trex.somar(Vetor3::novo(meia_aresta, meia_aresta, meia_aresta));
    let mais_proximo = Vetor3::novo(
        centro_esfera.x.clamp(min_b.x, max_b.x),
        centro_esfera.y.clamp(min_b.y, max_b.y),
        centro_esfera.z.clamp(min_b.z, max_b.z),
    );
    centro_esfera.subtrair(mais_proximo).norma_quadrada() <= raio * raio
}

#[derive(Clone)]
pub struct CactoFundo {
    pub x_inicial: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub malha: Malha,
}

#[derive(Clone)]
pub struct NuvemFundo {
    pub x_inicial: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vel_fator: f64,
    pub malha: Malha,
}

#[derive(Clone)]
pub struct MarcadorSolo {
    pub x_inicial: f64,
    pub x: f64,
    pub z: f64,
}

#[derive(Clone)]
pub struct Obstaculo {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub raio: f64,
    pub angulo_rolagem: f64,
    pub fase_quique: f64,
    pub amp_quique: f64,
    pub freq_quique: f64,
    pub ultrapassado: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EstadoJogo {
    Aguardando,
    Jogando,
    FimDeJogo,
}

pub struct JogoTRex3D {
    pub largura_render: usize,
    pub altura_render: usize,
    pub estado: EstadoJogo,
    pub pontuacao: f64,
    pub obstaculos_ultrapassados: u32,
    pub trex_x: f64,
    pub trex_y: f64,
    pub trex_vy: f64,
    pub trex_meia_aresta: f64,
    pub vel_pulo: f64,
    pub gravidade: f64,
    pub fase_sol: f64,
    pub vel_sol: f64,
    pub pos_sol: Vetor3,
    pub vel_rolagem_base: f64,
    pub tempo_geracao: f64,
    pub modo_sombreamento: ModoSombreamento,
    pub apenas_wireframe: bool,
    malha_cubo: Malha,
    malha_esfera: Malha,
    malha_sol: Malha,
    malha_terreno: Malha,
    malha_marcador: Malha,
    cactos_fundo: Vec<CactoFundo>,
    nuvens_fundo: Vec<NuvemFundo>,
    marcadores: Vec<MarcadorSolo>,
    obstaculos: Vec<Obstaculo>,
    mat_trex: Material,
    mat_esfera: Material,
    mat_terreno: Material,
    mat_marcador: Material,
    mat_cacto_fundo: Material,
    mat_nuvem: Material,
    mat_sol: Material,
}

impl JogoTRex3D {
    pub fn novo(largura_render: usize, altura_render: usize) -> Self {
        let specs_fundo = [
            (-9.0, 0.65, -2.5),
            (-2.5, 1.15, -3.1),
            (4.0, 0.85, -2.6),
            (10.5, 1.30, -3.2),
        ];
        let cactos_fundo = specs_fundo
            .iter()
            .map(|&(x, esc, z)| CactoFundo {
                x_inicial: x,
                x,
                y: 0.0,
                z,
                malha: criar_malha_cacto(esc),
            })
            .collect();

        // Nuvens
        let specs_nuvens = [
            (-8.5, 3.3, -5.5, 0.85, 0.14),
            (-3.2, 2.5, -6.2, 0.65, 0.10),
            (2.8, 3.6, -5.8, 0.95, 0.16),
            (7.6, 2.7, -6.0, 0.72, 0.12),
        ];
        let nuvens_fundo = specs_nuvens
            .iter()
            .map(|&(x, y, z, esc, vel_fator)| NuvemFundo {
                x_inicial: x,
                x,
                y,
                z,
                vel_fator,
                malha: criar_malha_nuvem(esc),
            })
            .collect();

        let marcadores = (0..8)
            .map(|i| {
                let bx = -11.5 + (i as f64) * 3.3;
                let z = if i % 2 == 0 { 0.65 } else { -0.45 };
                MarcadorSolo {
                    x_inicial: bx,
                    x: bx,
                    z,
                }
            })
            .collect();

        let mut jogo = Self {
            largura_render,
            altura_render,
            estado: EstadoJogo::Aguardando,
            pontuacao: 0.0,
            obstaculos_ultrapassados: 0,
            trex_x: -7.5,
            trex_y: 0.55,
            trex_vy: 0.0,
            trex_meia_aresta: 0.55,
            vel_pulo: 14.5,
            gravidade: -30.0,
            fase_sol: 0.14,
            vel_sol: 0.025,
            pos_sol: Vetor3::novo(0.0, 0.0, 0.0),
            vel_rolagem_base: 7.2,
            tempo_geracao: 0.6,
            modo_sombreamento: ModoSombreamento::Gouraud,
            apenas_wireframe: false,
            malha_cubo: criar_malha_cubo(1.1),
            malha_esfera: criar_malha_esfera(0.55, 6, 8),
            malha_sol: criar_malha_esfera(0.88, 10, 12), //Sol 3D
            malha_terreno: criar_malha_terreno(40.0, 8.0, 14.0),
            malha_marcador: criar_malha_marcador(0.90, 0.07, 0.40),
            cactos_fundo,
            nuvens_fundo,
            marcadores,
            obstaculos: Vec::new(),
            mat_trex: Material {
                cor: Vetor3::novo(182.0, 176.0, 170.0),
                ka: 0.28,
                kd: 0.72,
                ks: 0.22,
                brilho: 14.0,
                emissivo: false,
            },
            mat_esfera: Material {
                cor: Vetor3::novo(66.0, 142.0, 52.0),
                ka: 0.24,
                kd: 0.76,
                ks: 0.28,
                brilho: 20.0,
                emissivo: false,
            },
            mat_terreno: Material {
                cor: Vetor3::novo(216.0, 174.0, 118.0),
                ka: 0.36,
                kd: 0.62,
                ks: 0.04,
                brilho: 6.0,
                emissivo: false,
            },
            mat_marcador: Material {
                cor: Vetor3::novo(156.0, 116.0, 72.0),
                ka: 0.30,
                kd: 0.68,
                ks: 0.06,
                brilho: 6.0,
                emissivo: false,
            },
            mat_cacto_fundo: Material {
                cor: Vetor3::novo(58.0, 128.0, 58.0),
                ka: 0.30,
                kd: 0.68,
                ks: 0.14,
                brilho: 12.0,
                emissivo: false,
            },
            mat_nuvem: Material {
                cor: Vetor3::novo(244.0, 247.0, 252.0),
                ka: 0.78,
                kd: 0.22,
                ks: 0.04,
                brilho: 8.0,
                emissivo: false,
            },
            mat_sol: Material {
                cor: Vetor3::novo(255.0, 226.0, 66.0),
                ka: 1.0,
                kd: 0.0,
                ks: 0.0,
                brilho: 1.0,
                emissivo: true,
            },
        };
        jogo.pos_sol = jogo.calcular_posicao_sol();
        jogo
    }

    fn matriz_camera(&self) -> Matriz4 {
        Matriz4::transladar(0.0, -0.6, -10.5)
            .multiplicar_matrizes(Matriz4::rotacionar_x(0.18))
            .multiplicar_matrizes(Matriz4::rotacionar_y(-0.14))
    }

    pub fn calcular_posicao_sol(&self) -> Vetor3 {
        let x = 10.5 - self.fase_sol * 21.0;
        let y = 2.4 + 2.8 * (std::f64::consts::PI * self.fase_sol).sin();
        Vetor3::novo(x, y, -5.8)
    }

    pub fn reiniciar_estado(&mut self) {
        self.estado = EstadoJogo::Aguardando;
        self.pontuacao = 0.0;
        self.obstaculos_ultrapassados = 0;
        self.trex_y = self.trex_meia_aresta;
        self.trex_vy = 0.0;
        self.fase_sol = 0.14;
        self.pos_sol = self.calcular_posicao_sol();
        self.tempo_geracao = 0.6;
        self.obstaculos.clear();

        for c in &mut self.cactos_fundo {
            c.x = c.x_inicial;
            c.y = 0.0;
        }
        for n in &mut self.nuvens_fundo {
            n.x = n.x_inicial;
        }
        for m in &mut self.marcadores {
            m.x = m.x_inicial;
        }
    }

    pub fn ao_pressionar_espaco(&mut self) {
        match self.estado {
            EstadoJogo::Aguardando => {
                self.estado = EstadoJogo::Jogando;
                self.trex_vy = self.vel_pulo;
            }
            EstadoJogo::Jogando => {
                if (self.trex_y - self.trex_meia_aresta).abs() < 0.04 {
                    self.trex_y = self.trex_meia_aresta;
                    self.trex_vy = self.vel_pulo;
                }
            }
            EstadoJogo::FimDeJogo => {
                self.reiniciar_estado();
                self.estado = EstadoJogo::Jogando;
            }
        }
    }

    pub fn gerar_obstaculo<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let amplitudes = [0.0, 0.14, 0.24];
        let amp = amplitudes[rng.gen_range(0..amplitudes.len())];
        self.obstaculos.push(Obstaculo {
            x: 13.5,
            y: 0.55,
            z: 0.0,
            raio: 0.55,
            angulo_rolagem: 0.0,
            fase_quique: rng.gen_range(0.0..(std::f64::consts::TAU)),
            amp_quique: amp,
            freq_quique: rng.gen_range(4.5..6.0),
            ultrapassado: false,
        });
    }

    pub fn atualizar_simulacao<R: Rng + ?Sized>(&mut self, dt: f64, rng: &mut R) {
        self.fase_sol = (self.fase_sol + self.vel_sol * dt) % 1.0;
        self.pos_sol = self.calcular_posicao_sol();

        //Nuvens 
        let vel_base_nuvem = if self.estado == EstadoJogo::Jogando {
            self.vel_rolagem_base + (self.pontuacao * 0.12).min(5.5)
        } else {
            self.vel_rolagem_base * 0.35
        };
        for n in &mut self.nuvens_fundo {
            n.x -= vel_base_nuvem * n.vel_fator * dt;
            if n.x < -14.5 {
                n.x += 29.0;
            }
        }

        if self.estado != EstadoJogo::Jogando {
            return;
        }

        let velocidade = self.vel_rolagem_base + (self.pontuacao * 0.12).min(5.5);
        self.pontuacao += dt * 10.0;

        let vel_fundo = velocidade * 0.55;
        for c in &mut self.cactos_fundo {
            c.x -= vel_fundo * dt;
            c.y = 0.0;
            if c.x < -13.5 {
                c.x += 26.5;
            }
        }

        for m in &mut self.marcadores {
            m.x -= velocidade * dt;
            if m.x < -13.5 {
                m.x += 26.4;
            }
        }

        self.trex_vy += self.gravidade * dt;
        self.trex_y += self.trex_vy * dt;
        if self.trex_y <= self.trex_meia_aresta {
            self.trex_y = self.trex_meia_aresta;
            self.trex_vy = 0.0;
        }

        self.tempo_geracao -= dt;
        if self.tempo_geracao <= 0.0 {
            self.gerar_obstaculo(rng);
            self.tempo_geracao = rng.gen_range(1.45..2.25);
        }

        let centro_trex = Vetor3::novo(self.trex_x, self.trex_y, 0.0);
        let mut proximos_obs = Vec::new();
        for mut obs in self.obstaculos.drain(..) {
            obs.x -= velocidade * dt;
            obs.angulo_rolagem += (velocidade / obs.raio.max(0.1)) * dt;
            obs.fase_quique += obs.freq_quique * dt;
            let pulo_quique = obs.fase_quique.sin().abs() * obs.amp_quique;
            obs.y = obs.raio + pulo_quique;

            let centro_esfera = Vetor3::novo(obs.x, obs.y, obs.z);
            if verificar_colisao(centro_trex, self.trex_meia_aresta, centro_esfera, obs.raio) {
                self.estado = EstadoJogo::FimDeJogo;
            }

            if !obs.ultrapassado && obs.x < self.trex_x {
                obs.ultrapassado = true;
                self.obstaculos_ultrapassados += 1;
            }

            if obs.x > -14.0 {
                proximos_obs.push(obs);
            }
        }
        self.obstaculos = proximos_obs;
    }

    pub fn renderizar_malha(
        &self,
        fb: &mut [Vetor3],
        zbuffer: &mut [f64],
        malha: &Malha,
        mat_modelo: Matriz4,
        mat: Material,
    ) {
        let vertices_mundo: Vec<Vetor3> = malha
            .vertices
            .iter()
            .map(|&v| mat_modelo.transformar_ponto(v))
            .collect();

        let (f_local, v_local) = calcular_normais_vertices(malha, true);
        let f_mundo: Vec<Vetor3> = f_local
            .into_iter()
            .map(|n| mat_modelo.transformar_normal(n))
            .collect();
        let v_mundo: Vec<Vetor3> = v_local
            .into_iter()
            .map(|n| mat_modelo.transformar_normal(n))
            .collect();

        let mat_cam = self.matriz_camera();
        let proj_v: Vec<VerticeProjetado> = vertices_mundo
            .iter()
            .map(|&v| {
                let v_cam = mat_cam.transformar_ponto(v);
                projetar_ortografico(v_cam, self.largura_render, self.altura_render)
            })
            .collect();

        let cores_vertices = match self.modo_sombreamento {
            ModoSombreamento::Gouraud => Some(gouraud(&vertices_mundo, &v_mundo, mat, self.pos_sol)),
            _ => None,
        };

        for (idx_face, f) in malha.faces.iter().enumerate() {
            let poligono_proj: Vec<VerticeProjetado> = f.iter().map(|&i| proj_v[i]).collect();

            let mut centro_face = Vetor3::novo(0.0, 0.0, 0.0);
            for &i in f {
                centro_face = centro_face.somar(vertices_mundo[i]);
            }
            centro_face = centro_face.escalar(1.0 / (f.len() as f64));
            let cor_face = sombreamento_constante(centro_face, f_mundo[idx_face], mat, self.pos_sol);

            let atributos: Vec<AtributoVertice> = f
                .iter()
                .map(|&i| {
                    let extra = match self.modo_sombreamento {
                        ModoSombreamento::Gouraud => cores_vertices.as_ref().unwrap()[i],
                        ModoSombreamento::Phong => v_mundo[i],
                        ModoSombreamento::Constante => Vetor3::novo(0.0, 0.0, 0.0),
                    };
                    AtributoVertice {
                        profundidade: proj_v[i].profundidade,
                        mundo: vertices_mundo[i],
                        extra,
                    }
                })
                .collect();

            preencher_poligono(
                fb,
                zbuffer,
                self.largura_render,
                self.altura_render,
                &poligono_proj,
                &atributos,
                mat,
                self.pos_sol,
                self.modo_sombreamento,
                cor_face,
                self.apenas_wireframe,
            );
        }
    }

    pub fn renderizar_cena(&self) -> Vec<u32> {
        let alt_sol = ((self.pos_sol.y - 2.4) / 2.8).clamp(0.0, 1.0);
        let ceu_r = (235.0 * (1.0 - alt_sol) + 115.0 * alt_sol) as u32;
        let ceu_g = (135.0 * (1.0 - alt_sol) + 175.0 * alt_sol) as u32;
        let ceu_b = (95.0 * (1.0 - alt_sol) + 235.0 * alt_sol) as u32;
        let cor_ceu = Vetor3::novo(ceu_r as f64, ceu_g as f64, ceu_b as f64);

        let total_px = self.largura_render * self.altura_render;
        let mut fb = vec![cor_ceu; total_px];
        let mut zb = vec![f64::INFINITY; total_px];

        self.renderizar_malha(
            &mut fb,
            &mut zb,
            &self.malha_sol,
            Matriz4::transladar(self.pos_sol.x, self.pos_sol.y, self.pos_sol.z),
            self.mat_sol,
        );

        for n in &self.nuvens_fundo {
            self.renderizar_malha(
                &mut fb,
                &mut zb,
                &n.malha,
                Matriz4::transladar(n.x, n.y, n.z),
                self.mat_nuvem,
            );
        }

        for c in &self.cactos_fundo {
            self.renderizar_malha(
                &mut fb,
                &mut zb,
                &c.malha,
                Matriz4::transladar(c.x, c.y, c.z),
                self.mat_cacto_fundo,
            );
        }

        self.renderizar_malha(
            &mut fb,
            &mut zb,
            &self.malha_terreno,
            Matriz4::matriz_identidade(),
            self.mat_terreno,
        );

        for m in &self.marcadores {
            self.renderizar_malha(
                &mut fb,
                &mut zb,
                &self.malha_marcador,
                Matriz4::transladar(m.x, 0.035, m.z),
                self.mat_marcador,
            );
        }

        for obs in &self.obstaculos {
            let m = Matriz4::transladar(obs.x, obs.y, obs.z)
                .multiplicar_matrizes(Matriz4::rotacionar_z(obs.angulo_rolagem));
            self.renderizar_malha(&mut fb, &mut zb, &self.malha_esfera, m, self.mat_esfera);
        }

        self.renderizar_malha(
            &mut fb,
            &mut zb,
            &self.malha_cubo,
            Matriz4::transladar(self.trex_x, self.trex_y, 0.0),
            self.mat_trex,
        );

        fb.into_iter()
            .map(|c| {
                let r = (c.x.clamp(0.0, 255.0) as u32) << 16;
                let g = (c.y.clamp(0.0, 255.0) as u32) << 8;
                let b = c.z.clamp(0.0, 255.0) as u32;
                r | g | b
            })
            .collect()
    }
}
