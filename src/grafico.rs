//! grafico.svg gerado pelo próprio código: a grade do palco (10 × 6 m),
//! as trajetórias da demo (círculo → V) e os bailarinos numerados nas
//! duas formações. Determinístico byte a byte.

use crate::nucleo::{demo, distancia_total, fmt1};

const CORES: [&str; 8] = [
    "#c0392b", "#2471a3", "#229954", "#b7950b", "#7d3c98", "#ca6f1e", "#148f77", "#a93226",
];

fn px(x: f64) -> f64 {
    70.0 + x * 68.0 // palco 10 m → 680 px
}
fn py(y: f64) -> f64 {
    90.0 + y * 68.0 // palco 6 m → 408 px (y cresce p/ plateia, p/ baixo)
}

pub fn grafico_svg() -> String {
    let d = demo();
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"620\" viewBox=\"0 0 820 620\">\n");
    s.push_str("<rect width=\"820\" height=\"620\" fill=\"#f7f0e3\"/>\n");
    s.push_str("<text x=\"70\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#4a3220\">ARA 827 · Coreografia — mapa do palco</text>\n");
    s.push_str(&format!(
        "<text x=\"70\" y=\"66\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#7a5c3e\">Demo: {} a {} BPM · círculo → V · {} bailarinos · {} m dançados no total</text>\n",
        crate::nucleo::nome_estilo(d.estilo),
        d.bpm,
        d.bailarinos,
        fmt1(distancia_total(&d.trajs))
    ));
    // Assoalho do palco
    s.push_str("<rect x=\"70\" y=\"90\" width=\"680\" height=\"408\" fill=\"#d9a86c\" stroke=\"#8a5a2b\" stroke-width=\"3\"/>\n");
    for i in 0..12 {
        let y = 90.0 + i as f64 * 34.0;
        s.push_str(&format!(
            "<line x1=\"70\" y1=\"{y:.0}\" x2=\"750\" y2=\"{y:.0}\" stroke=\"#c08d4e\" stroke-width=\"1\"/>\n"
        ));
    }
    // Grade de 1 m
    for i in 1..10 {
        let x = px(i as f64);
        s.push_str(&format!(
            "<line x1=\"{x:.0}\" y1=\"90\" x2=\"{x:.0}\" y2=\"498\" stroke=\"#b9834a\" stroke-width=\"1\" stroke-dasharray=\"3 5\"/>\n"
        ));
    }
    for i in 1..6 {
        let y = py(i as f64);
        s.push_str(&format!(
            "<line x1=\"70\" y1=\"{y:.0}\" x2=\"750\" y2=\"{y:.0}\" stroke=\"#b9834a\" stroke-width=\"1\" stroke-dasharray=\"3 5\"/>\n"
        ));
    }
    s.push_str("<text x=\"410\" y=\"82\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5c3e\">FUNDO DO PALCO</text>\n");
    s.push_str("<text x=\"410\" y=\"522\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5c3e\">PLATEIA ↓</text>\n");
    // Trajetórias
    for (i, traj) in d.trajs.iter().enumerate() {
        let pontos: Vec<String> = traj
            .iter()
            .map(|&(x, y)| format!("{:.1},{:.1}", px(x), py(y)))
            .collect();
        s.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-dasharray=\"6 4\" opacity=\"0.75\"/>\n",
            pontos.join(" "),
            CORES[i % CORES.len()]
        ));
    }
    // Bailarinos: círculo vazado = início, cheio numerado = fim
    for (i, &(x, y)) in d.inicial.iter().enumerate() {
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"11\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\"/>\n",
            px(x),
            py(y),
            CORES[i % CORES.len()]
        ));
    }
    for (i, &(x, y)) in d.final_.iter().enumerate() {
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"13\" fill=\"{}\" stroke=\"#fff8ec\" stroke-width=\"2\"/>\n",
            px(x),
            py(y),
            CORES[i % CORES.len()]
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"13\" font-weight=\"bold\" fill=\"#fff8ec\">{}</text>\n",
            px(x),
            py(y) + 4.5,
            i + 1
        ));
    }
    s.push_str("<text x=\"70\" y=\"556\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#4a3220\">○ posição inicial (círculo) · ● posição final (V) · tracejado: trajetória dançada de cada bailarino</text>\n");
    s.push_str(&format!(
        "<text x=\"70\" y=\"582\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#4a3220\">Frase 1: {}</text>\n",
        d.frases[0].notacao()
    ));
    s.push_str("</svg>\n");
    s
}
