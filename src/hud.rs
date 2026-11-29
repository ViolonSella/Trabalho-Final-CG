//Aqui fica a implementação do HUD do jogo
use crate::jogo::{EstadoJogo, JogoTRex3D};

fn fonte_5x7(ch: char) -> Option<[u8; 7]> {
    match ch.to_ascii_uppercase() {
        'A' => Some([0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'C' => Some([0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110]),
        'D' => Some([0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110]),
        'E' => Some([0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111]),
        'F' => Some([0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000]),
        'G' => Some([0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110]),
        'H' => Some([0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'I' => Some([0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        'J' => Some([0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100]),
        'K' => Some([0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001]),
        'L' => Some([0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111]),
        'M' => Some([0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001]),
        'N' => Some([0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001]),
        'O' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'P' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000]),
        'R' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001]),
        'S' => Some([0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110]),
        'T' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        'U' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'V' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100]),
        'W' => Some([0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001]),
        '0' => Some([0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110]),
        '1' => Some([0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        '2' => Some([0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111]),
        '3' => Some([0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110]),
        '4' => Some([0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010]),
        '5' => Some([0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110]),
        '6' => Some([0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110]),
        '7' => Some([0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000]),
        '8' => Some([0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110]),
        '9' => Some([0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110]),
        ':' => Some([0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000]),
        '-' => Some([0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000]),
        '[' => Some([0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110]),
        ']' => Some([0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110]),
        ' ' => Some([0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000]),
        _ => None,
    }
}

fn preencher_retangulo(
    buf: &mut [u32],
    larg: usize,
    alt: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    cor: u32,
) {
    let x_fim = (x0 + w).min(larg);
    let y_fim = (y0 + h).min(alt);
    for y in y0..y_fim {
        for x in x0..x_fim {
            buf[y * larg + x] = cor;
        }
    }
}

fn desenhar_texto(
    buf: &mut [u32],
    larg: usize,
    alt: usize,
    x_ini: usize,
    y_ini: usize,
    escala: usize,
    texto: &str,
    cor: u32,
) {
    let mut cursor_x = x_ini;
    for ch in texto.chars() {
        if let Some(linhas) = fonte_5x7(ch) {
            for (dy, bits) in linhas.iter().enumerate() {
                for dx in 0..5 {
                    if (bits & (1 << (4 - dx))) != 0 {
                        preencher_retangulo(
                            buf,
                            larg,
                            alt,
                            cursor_x + dx * escala,
                            y_ini + dy * escala,
                            escala,
                            escala,
                            cor,
                        );
                    }
                }
            }
        }
        cursor_x += 6 * escala;
    }
}

pub fn desenhar_hud(buf: &mut [u32], larg: usize, alt: usize, jogo: &JogoTRex3D) {
    preencher_retangulo(buf, larg, alt, 0, 0, larg, 28, 0x00181C24);

    let arame_txt = if jogo.apenas_wireframe {
        "WIREFRAME"
    } else {
        "SOLIDO"
    };
    let linha_topo = format!(
        "PTS:{:05}  CACTOS:{}  [M]:{}  [W]:{}",
        jogo.pontuacao as u32,
        jogo.obstaculos_ultrapassados,
        jogo.modo_sombreamento.rotulo(),
        arame_txt
    );
    desenhar_texto(buf, larg, alt, 12, 8, 2, &linha_topo, 0x00F4F6F8);

    match jogo.estado {
        EstadoJogo::Aguardando => {
            let msg = "ESPACO PARA INICIAR E PULAR";
            let largura_msg = msg.len() * 18;
            let x_msg = larg.saturating_sub(largura_msg) / 2;
            preencher_retangulo(
                buf,
                larg,
                alt,
                x_msg.saturating_sub(12),
                110,
                largura_msg + 24,
                34,
                0x00181C24,
            );
            desenhar_texto(buf, larg, alt, x_msg, 118, 3, msg, 0x00FFE047);
        }
        EstadoJogo::FimDeJogo => {
            let msg = "GAME OVER - ESPACO REINICIA";
            let largura_msg = msg.len() * 18;
            let x_msg = larg.saturating_sub(largura_msg) / 2;
            preencher_retangulo(
                buf,
                larg,
                alt,
                x_msg.saturating_sub(12),
                110,
                largura_msg + 24,
                34,
                0x002B1111,
            );
            desenhar_texto(buf, larg, alt, x_msg, 118, 3, msg, 0x00FF6B6B);
        }
        EstadoJogo::Jogando => {}
    }
}
