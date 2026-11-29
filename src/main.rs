//Função Main...
mod geometria;
mod hud;
mod iluminacao;
mod jogo;
mod matematica;
mod rasterizacao;

use hud::desenhar_hud;
use jogo::{EstadoJogo, JogoTRex3D};
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::time::Instant;

fn main() {
    let larg_janela = 800usize;
    let alt_janela = 450usize;
    let larg_render = 320usize;
    let alt_render = 180usize;

    let mut janela = Window::new(
        "T-Rex Game 3D (Rust) - Computação Gráfica",
        larg_janela,
        alt_janela,
        WindowOptions::default(),
    )
    .expect("Falha ao criar janela minifb");

    janela.set_target_fps(60);

    let mut jogo = JogoTRex3D::novo(larg_render, alt_render);
    let mut rng = rand::thread_rng();
    let mut ultimo_instante = Instant::now();
    let mut buffer_exibicao = vec![0u32; larg_janela * alt_janela];

    while janela.is_open() && !janela.is_key_down(Key::Escape) {
        let agora = Instant::now();
        let dt = agora
            .duration_since(ultimo_instante)
            .as_secs_f64()
            .clamp(0.001, 0.05);
        ultimo_instante = agora;

        if janela.is_key_pressed(Key::Space, KeyRepeat::No) {
            jogo.ao_pressionar_espaco();
        }
        if janela.is_key_pressed(Key::M, KeyRepeat::No) {
            jogo.modo_sombreamento = jogo.modo_sombreamento.proximo();
        }
        if janela.is_key_pressed(Key::W, KeyRepeat::No) {
            jogo.apenas_wireframe = !jogo.apenas_wireframe;
        }

        jogo.atualizar_simulacao(dt, &mut rng);
        let pequeno = jogo.renderizar_cena();

        for wy in 0..alt_janela {
            let sy = (wy * alt_render) / alt_janela;
            for wx in 0..larg_janela {
                let sx = (wx * larg_render) / larg_janela;
                buffer_exibicao[wy * larg_janela + wx] = pequeno[sy * larg_render + sx];
            }
        }

        desenhar_hud(&mut buffer_exibicao, larg_janela, alt_janela, &jogo);

        janela
            .update_with_buffer(&buffer_exibicao, larg_janela, alt_janela)
            .expect("Falha ao atualizar buffer da janela");

        let texto_estado = match jogo.estado {
            EstadoJogo::Aguardando => "ESPACO: INICIAR",
            EstadoJogo::Jogando => "JOGANDO",
            EstadoJogo::FimDeJogo => "GAME OVER (ESPACO: REINICIAR)",
        };
        let texto_arame = if jogo.apenas_wireframe {
            "WIREFRAME"
        } else {
            "SOLIDO"
        };
        janela.set_title(&format!(
            "T-Rex 3D [Rust] | PTS: {:05} | CACTOS: {} | [M] {} | [W] {} | {}",
            jogo.pontuacao as u32,
            jogo.obstaculos_ultrapassados,
            jogo.modo_sombreamento.rotulo(),
            texto_arame,
            texto_estado
        ));
    }
}
