#[derive(Clone, Copy, Debug)]
pub struct Vetor3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vetor3 {
    pub fn novo(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn somar(self, outro: Self) -> Self {
        Self::novo(self.x + outro.x, self.y + outro.y, self.z + outro.z)
    }

    pub fn subtrair(self, outro: Self) -> Self {
        Self::novo(self.x - outro.x, self.y - outro.y, self.z - outro.z)
    }

    pub fn escalar(self, s: f64) -> Self {
        Self::novo(self.x * s, self.y * s, self.z * s)
    }

    pub fn mult_componentes(self, outro: Self) -> Self {
        Self::novo(self.x * outro.x, self.y * outro.y, self.z * outro.z)
    }

    pub fn produto_escalar(self, outro: Self) -> f64 {
        self.x * outro.x + self.y * outro.y + self.z * outro.z
    }

    pub fn produto_vetorial(self, outro: Self) -> Self {
        Self::novo(
            self.y * outro.z - self.z * outro.y,
            self.z * outro.x - self.x * outro.z,
            self.x * outro.y - self.y * outro.x,
        )
    }

    pub fn norma_quadrada(self) -> f64 {
        self.produto_escalar(self)
    }

    pub fn norma(self) -> f64 {
        self.norma_quadrada().sqrt()
    }

    pub fn normalizar(self) -> Self {
        let comp = self.norma();
        if comp < 1e-9 {
            Self::novo(0.0, 0.0, 1.0)
        } else {
            self.escalar(1.0 / comp)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Matriz4 {
    pub m: [[f64; 4]; 4],
}

impl Matriz4 {
    pub fn matriz_identidade() -> Self {
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn transladar(tx: f64, ty: f64, tz: f64) -> Self {
        let mut r = Self::matriz_identidade();
        r.m[0][3] = tx;
        r.m[1][3] = ty;
        r.m[2][3] = tz;
        r
    }

    pub fn escalar(sx: f64, sy: f64, sz: f64) -> Self {
        let mut r = Self::matriz_identidade();
        r.m[0][0] = sx;
        r.m[1][1] = sy;
        r.m[2][2] = sz;
        r
    }

    pub fn rotacionar_x(angulo_rad: f64) -> Self {
        let (s, c) = angulo_rad.sin_cos();
        let mut r = Self::matriz_identidade();
        r.m[1][1] = c;
        r.m[1][2] = -s;
        r.m[2][1] = s;
        r.m[2][2] = c;
        r
    }

    pub fn rotacionar_y(angulo_rad: f64) -> Self {
        let (s, c) = angulo_rad.sin_cos();
        let mut r = Self::matriz_identidade();
        r.m[0][0] = c;
        r.m[0][2] = s;
        r.m[2][0] = -s;
        r.m[2][2] = c;
        r
    }

    pub fn rotacionar_z(angulo_rad: f64) -> Self {
        let (s, c) = angulo_rad.sin_cos();
        let mut r = Self::matriz_identidade();
        r.m[0][0] = c;
        r.m[0][1] = -s;
        r.m[1][0] = s;
        r.m[1][1] = c;
        r
    }

    pub fn multiplicar_matrizes(self, dir: Self) -> Self {
        let mut out = [[0.0_f64; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                let mut soma = 0.0;
                for k in 0..4 {
                    soma += self.m[i][k] * dir.m[k][j];
                }
                out[i][j] = soma;
            }
        }
        Self { m: out }
    }

    pub fn transformar_ponto(self, v: Vetor3) -> Vetor3 {
        let x = self.m[0][0] * v.x + self.m[0][1] * v.y + self.m[0][2] * v.z + self.m[0][3];
        let y = self.m[1][0] * v.x + self.m[1][1] * v.y + self.m[1][2] * v.z + self.m[1][3];
        let z = self.m[2][0] * v.x + self.m[2][1] * v.y + self.m[2][2] * v.z + self.m[2][3];
        let w = self.m[3][0] * v.x + self.m[3][1] * v.y + self.m[3][2] * v.z + self.m[3][3];
        if w.abs() > 1e-9 && (w - 1.0).abs() > 1e-9 {
            Vetor3::novo(x / w, y / w, z / w)
        } else {
            Vetor3::novo(x, y, z)
        }
    }

    pub fn transformar_normal(self, n: Vetor3) -> Vetor3 {
        let tx = self.m[0][0] * n.x + self.m[0][1] * n.y + self.m[0][2] * n.z;
        let ty = self.m[1][0] * n.x + self.m[1][1] * n.y + self.m[1][2] * n.z;
        let tz = self.m[2][0] * n.x + self.m[2][1] * n.y + self.m[2][2] * n.z;
        Vetor3::novo(tx, ty, tz).normalizar()
    }
}

#[derive(Clone, Copy)]
pub struct VerticeProjetado {
    pub u: f64,
    pub v: f64,
    pub profundidade: f64,
}

pub fn projetar_ortografico(v: Vetor3, largura: usize, altura: usize) -> VerticeProjetado {
    let larg_visao = 24.0;
    let alt_visao = 13.5;
    let z_perto = 1.0;
    let z_longe = 20.0;

    let u = ((v.x + larg_visao * 0.5) / larg_visao) * ((largura - 1) as f64);
    let v_tela = ((alt_visao * 0.5 - v.y) / alt_visao) * ((altura - 1) as f64);
    let profundidade = (z_longe - v.z) / (z_longe - z_perto);
    VerticeProjetado {
        u,
        v: v_tela,
        profundidade,
    }
}
