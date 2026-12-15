//! Testes de integração do ARA 827: núcleo, demo, gráfico e servidor.

use ara827::grafico::grafico_svg;
use ara827::nucleo::{
    demo, distancia_total, duracao_segundos, folha_de_ensaio, formacao, passos_do_estilo,
    relatorio_demo, sequencia, ESTILOS, FORMACOES, PASSOS,
};
use ara827::web::responder;

#[test]
fn biblioteca_tem_quatro_estilos_com_oito_passos() {
    assert_eq!(PASSOS.len(), 32);
    for estilo in ESTILOS {
        assert_eq!(passos_do_estilo(estilo).len(), 8, "estilo {estilo}");
    }
    for p in PASSOS {
        assert!((1..=3).contains(&p.nivel));
        assert!((1..=5).contains(&p.energia));
        assert!(p.tempos == 2 || p.tempos == 4);
    }
}

#[test]
fn toda_frase_soma_oito_tempos() {
    for estilo in ESTILOS {
        for semente in [1u64, 42, 827, 9999] {
            for frase in sequencia(estilo, semente, 6) {
                assert_eq!(frase.tempos(), 8, "{estilo} semente {semente}");
            }
        }
    }
}

#[test]
fn sequencia_e_deterministica_e_varia_com_a_semente() {
    let a = sequencia("salsa", 7, 4);
    let b = sequencia("salsa", 7, 4);
    let c = sequencia("salsa", 8, 4);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn notacao_comeca_no_tempo_um_e_termina_no_oito() {
    let frases = sequencia("bale", 3, 4);
    for f in &frases {
        let n = f.notacao();
        assert!(n.starts_with("1-"), "{n}");
        assert!(n.contains("-8 ") || n.ends_with(" 8") || n.contains("7-8"), "{n}");
    }
}

#[test]
fn duracao_respeita_o_bpm() {
    assert!((duracao_segundos(32, 96) - 20.0).abs() < 1e-9);
    assert!((duracao_segundos(8, 120) - 4.0).abs() < 1e-9);
    assert!((duracao_segundos(8, 60) - 8.0).abs() < 1e-9);
}

#[test]
fn formacoes_ficam_dentro_do_palco() {
    for tipo in FORMACOES {
        for n in [1usize, 5, 8, 12, 24] {
            let pos = formacao(tipo, n);
            assert_eq!(pos.len(), n, "{tipo} com {n}");
            for (x, y) in pos {
                assert!((0.0..=10.0).contains(&x), "{tipo}: x={x}");
                assert!((0.0..=6.0).contains(&y), "{tipo}: y={y}");
            }
        }
    }
}

#[test]
fn circulo_e_simetrico_em_torno_do_centro() {
    let pos = formacao("circulo", 8);
    let mx: f64 = pos.iter().map(|p| p.0).sum::<f64>() / 8.0;
    let my: f64 = pos.iter().map(|p| p.1).sum::<f64>() / 8.0;
    assert!((mx - 5.0).abs() < 0.01);
    assert!((my - 3.0).abs() < 0.01);
}

#[test]
fn demo_tem_valores_fixos() {
    let d = demo();
    assert_eq!(d.bpm, 96);
    assert_eq!(d.frases.len(), 4);
    assert_eq!(d.bailarinos, 8);
    let tempos: u32 = d.frases.iter().map(|f| f.tempos()).sum();
    assert_eq!(tempos, 32);
    assert!(distancia_total(&d.trajs) > 10.0);
    let rel = relatorio_demo();
    assert!(rel.contains("96 BPM"));
    assert!(rel.contains("32 tempos"));
    assert!(rel.contains("20,0 s"));
}

#[test]
fn folha_de_ensaio_traz_contagens_e_duracao() {
    let frases = sequencia("hiphop", 11, 2);
    let folha = folha_de_ensaio("Teste", "hiphop", 100, &frases, "linha", "v", 6);
    assert!(folha.contains("FOLHA DE ENSAIO"));
    assert!(folha.contains("100 BPM"));
    assert!(folha.contains("Frase 1"));
    assert!(folha.contains("Frase 2"));
}

#[test]
fn grafico_e_svg_deterministico_com_bailarinos() {
    let a = grafico_svg();
    let b = grafico_svg();
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("mapa do palco"));
    assert!(a.contains("PLATEIA"));
    assert_eq!(a.matches("<polyline").count(), 8);
}

#[test]
fn servidor_responde_health_e_rotas_do_dominio() {
    let health = responder("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("\"ara827\""));

    let seq = responder("GET /api/sequencia?estilo=salsa&bpm=180&semente=5 HTTP/1.1\r\n\r\n");
    assert!(seq.contains("200 OK"));
    assert!(seq.contains("\"tempos\":32"));

    let form = responder("GET /api/formacao?tipo=v&bailarinos=8 HTTP/1.1\r\n\r\n");
    assert!(form.contains("\"bailarinos\":8"));

    let pagina = responder("GET / HTTP/1.1\r\n\r\n");
    assert!(pagina.contains("estúdio de dança"));
    assert!(pagina.contains("barra"));

    let erro = responder("GET /api/sequencia?estilo=valsa HTTP/1.1\r\n\r\n");
    assert!(erro.contains("400"));
    let nf = responder("GET /nada HTTP/1.1\r\n\r\n");
    assert!(nf.contains("404"));
}

#[test]
fn binario_roda_demo_e_version() {
    let bin = env!("CARGO_BIN_EXE_ara827");
    let demo = std::process::Command::new(bin).arg("demo").output().unwrap();
    assert!(demo.status.success());
    let texto = String::from_utf8(demo.stdout).unwrap();
    assert!(texto.contains("Coreografia de demonstração") || texto.contains("demonstração"));
    let versao = std::process::Command::new(bin).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8(versao.stdout).unwrap().trim(), "ara827 1.0.0");
}
