//! Núcleo de coreografia: biblioteca de passos, frases de 8 tempos,
//! sequenciador determinístico por estilo, formações espaciais no palco
//! (grade de 10 m × 6 m), trajetórias entre formações e folha de ensaio.

/// Um passo da biblioteca. `tempos` é quanto ele ocupa numa frase de 8.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passo {
    pub nome: &'static str,
    pub estilo: &'static str,
    pub nivel: u8, // 1 iniciante, 2 intermediário, 3 avançado
    pub direcao: &'static str,
    pub tempos: u8,
    pub energia: u8, // 1 suave .. 5 explosivo
}

pub const ESTILOS: [&str; 4] = ["bale", "contemporaneo", "hiphop", "salsa"];

pub fn nome_estilo(estilo: &str) -> &'static str {
    match estilo {
        "bale" => "Balé clássico",
        "contemporaneo" => "Contemporâneo",
        "hiphop" => "Hip-hop",
        "salsa" => "Salsa",
        _ => "Estilo livre",
    }
}

pub const PASSOS: &[Passo] = &[
    // Balé clássico
    Passo { nome: "plié", estilo: "bale", nivel: 1, direcao: "no lugar", tempos: 2, energia: 1 },
    Passo { nome: "tendu", estilo: "bale", nivel: 1, direcao: "frente", tempos: 2, energia: 1 },
    Passo { nome: "relevé", estilo: "bale", nivel: 1, direcao: "no lugar", tempos: 2, energia: 2 },
    Passo { nome: "glissade", estilo: "bale", nivel: 2, direcao: "lateral", tempos: 2, energia: 2 },
    Passo { nome: "pirouette", estilo: "bale", nivel: 3, direcao: "giro", tempos: 4, energia: 3 },
    Passo { nome: "arabesque", estilo: "bale", nivel: 2, direcao: "trás", tempos: 4, energia: 2 },
    Passo { nome: "grand jeté", estilo: "bale", nivel: 3, direcao: "diagonal", tempos: 4, energia: 5 },
    Passo { nome: "port de bras", estilo: "bale", nivel: 1, direcao: "no lugar", tempos: 4, energia: 1 },
    // Contemporâneo
    Passo { nome: "queda e recuperação", estilo: "contemporaneo", nivel: 2, direcao: "chão", tempos: 4, energia: 3 },
    Passo { nome: "espiral do tronco", estilo: "contemporaneo", nivel: 1, direcao: "giro", tempos: 2, energia: 1 },
    Passo { nome: "contração", estilo: "contemporaneo", nivel: 1, direcao: "no lugar", tempos: 2, energia: 2 },
    Passo { nome: "rolamento no chão", estilo: "contemporaneo", nivel: 2, direcao: "lateral", tempos: 4, energia: 2 },
    Passo { nome: "suspensão", estilo: "contemporaneo", nivel: 2, direcao: "frente", tempos: 2, energia: 2 },
    Passo { nome: "salto em arco", estilo: "contemporaneo", nivel: 3, direcao: "diagonal", tempos: 4, energia: 5 },
    Passo { nome: "balanço pendular", estilo: "contemporaneo", nivel: 1, direcao: "lateral", tempos: 2, energia: 1 },
    Passo { nome: "corrida em curva", estilo: "contemporaneo", nivel: 2, direcao: "curva", tempos: 4, energia: 4 },
    // Hip-hop
    Passo { nome: "bounce", estilo: "hiphop", nivel: 1, direcao: "no lugar", tempos: 2, energia: 3 },
    Passo { nome: "rock step", estilo: "hiphop", nivel: 1, direcao: "frente", tempos: 2, energia: 3 },
    Passo { nome: "kriss kross", estilo: "hiphop", nivel: 2, direcao: "lateral", tempos: 4, energia: 4 },
    Passo { nome: "freeze", estilo: "hiphop", nivel: 3, direcao: "chão", tempos: 4, energia: 4 },
    Passo { nome: "top rock", estilo: "hiphop", nivel: 2, direcao: "giro", tempos: 4, energia: 4 },
    Passo { nome: "slide", estilo: "hiphop", nivel: 2, direcao: "lateral", tempos: 2, energia: 3 },
    Passo { nome: "body roll", estilo: "hiphop", nivel: 1, direcao: "no lugar", tempos: 2, energia: 2 },
    Passo { nome: "jump spin", estilo: "hiphop", nivel: 3, direcao: "giro", tempos: 4, energia: 5 },
    // Salsa
    Passo { nome: "básico frente-trás", estilo: "salsa", nivel: 1, direcao: "frente", tempos: 4, energia: 2 },
    Passo { nome: "volta simples", estilo: "salsa", nivel: 1, direcao: "giro", tempos: 4, energia: 3 },
    Passo { nome: "cruzado lateral", estilo: "salsa", nivel: 2, direcao: "lateral", tempos: 4, energia: 3 },
    Passo { nome: "suzy Q", estilo: "salsa", nivel: 2, direcao: "lateral", tempos: 4, energia: 3 },
    Passo { nome: "shine de pés", estilo: "salsa", nivel: 3, direcao: "no lugar", tempos: 4, energia: 5 },
    Passo { nome: "passo cubano", estilo: "salsa", nivel: 1, direcao: "lateral", tempos: 2, energia: 2 },
    Passo { nome: "mambo jazz", estilo: "salsa", nivel: 2, direcao: "frente", tempos: 2, energia: 3 },
    Passo { nome: "volta dupla", estilo: "salsa", nivel: 3, direcao: "giro", tempos: 4, energia: 4 },
];

pub fn passos_do_estilo(estilo: &str) -> Vec<&'static Passo> {
    PASSOS.iter().filter(|p| p.estilo == estilo).collect()
}

/// Gerador pseudoaleatório determinístico (LCG de 64 bits, constantes
/// de Knuth). Mesma semente → mesma sequência, em qualquer máquina.
pub struct Sorteio(u64);

impl Sorteio {
    pub fn novo(semente: u64) -> Self {
        Sorteio(semente ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn proximo(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    pub fn abaixo(&mut self, n: usize) -> usize {
        (self.proximo() % n as u64) as usize
    }
}

/// Uma frase coreográfica: passos somando exatamente 8 tempos.
#[derive(Debug, Clone, PartialEq)]
pub struct Frase {
    pub passos: Vec<&'static Passo>,
}

impl Frase {
    pub fn tempos(&self) -> u32 {
        self.passos.iter().map(|p| p.tempos as u32).sum()
    }
    pub fn energia_media(&self) -> f64 {
        let soma: u32 = self
            .passos
            .iter()
            .map(|p| p.energia as u32 * p.tempos as u32)
            .sum();
        soma as f64 / self.tempos().max(1) as f64
    }
    /// Notação em contagens: "1-2 plié · 3-4 tendu · 5-8 pirouette".
    pub fn notacao(&self) -> String {
        let mut tempo = 1u32;
        let mut partes = Vec::new();
        for p in &self.passos {
            let fim = tempo + p.tempos as u32 - 1;
            if p.tempos == 1 {
                partes.push(format!("{} {}", tempo, p.nome));
            } else {
                partes.push(format!("{}-{} {}", tempo, fim, p.nome));
            }
            tempo = fim + 1;
        }
        partes.join(" · ")
    }
}

/// Monta `n_frases` frases de 8 tempos do estilo, deterministicamente.
/// Nunca repete o mesmo passo duas vezes seguidas dentro da frase.
pub fn sequencia(estilo: &str, semente: u64, n_frases: usize) -> Vec<Frase> {
    let biblioteca = passos_do_estilo(estilo);
    assert!(!biblioteca.is_empty(), "estilo desconhecido: {estilo}");
    let mut sorteio = Sorteio::novo(semente);
    let mut frases = Vec::new();
    for _ in 0..n_frases {
        let mut frase = Frase { passos: Vec::new() };
        while frase.tempos() < 8 {
            let restantes = 8 - frase.tempos();
            let candidatos: Vec<&&Passo> = biblioteca
                .iter()
                .filter(|p| (p.tempos as u32) <= restantes)
                .filter(|p| frase.passos.last().map(|u| u.nome) != Some(p.nome))
                .collect();
            let escolhido = candidatos[sorteio.abaixo(candidatos.len())];
            frase.passos.push(escolhido);
        }
        frases.push(frase);
    }
    frases
}

/// Duração em segundos de `tempos` tempos a `bpm` batidas por minuto.
pub fn duracao_segundos(tempos: u32, bpm: u32) -> f64 {
    tempos as f64 * 60.0 / bpm as f64
}

/// Formata com uma casa decimal e vírgula, como se escreve em pt-BR.
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

pub const FORMACOES: [&str; 6] = ["linha", "circulo", "v", "diagonal", "xadrez", "duas-fileiras"];

pub fn nome_formacao(tipo: &str) -> &'static str {
    match tipo {
        "linha" => "Linha",
        "circulo" => "Círculo",
        "v" => "V (ponta para a plateia)",
        "diagonal" => "Diagonal",
        "xadrez" => "Xadrez (grade desencontrada)",
        "duas-fileiras" => "Duas fileiras",
        _ => "Formação livre",
    }
}

/// Posições (x, y) em metros num palco de 10 × 6 (origem no fundo
/// esquerdo; y cresce em direção à plateia). Sempre dentro do palco.
pub fn formacao(tipo: &str, n: usize) -> Vec<(f64, f64)> {
    let n = n.max(1);
    let mut pos = Vec::with_capacity(n);
    match tipo {
        "circulo" => {
            for i in 0..n {
                let ang = std::f64::consts::TAU * i as f64 / n as f64 - std::f64::consts::FRAC_PI_2;
                pos.push((5.0 + 3.4 * ang.cos(), 3.0 + 2.1 * ang.sin()));
            }
        }
        "v" => {
            for i in 0..n {
                let t = if n == 1 { 0.0 } else { i as f64 / (n - 1) as f64 };
                let x = 1.2 + 7.6 * t;
                let y = 1.2 + 3.6 * (1.0 - (2.0 * t - 1.0).abs());
                pos.push((x, y));
            }
        }
        "diagonal" => {
            for i in 0..n {
                let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
                pos.push((1.0 + 8.0 * t, 0.9 + 4.2 * t));
            }
        }
        "xadrez" => {
            let colunas = ((n as f64).sqrt().ceil() as usize).max(1);
            for i in 0..n {
                let (linha, col) = (i / colunas, i % colunas);
                let x = 1.6 + col as f64 * (6.8 / (colunas.max(2) - 1) as f64)
                    + if linha % 2 == 1 { 0.7 } else { 0.0 };
                let linhas = (n + colunas - 1) / colunas;
                let y = if linhas == 1 {
                    3.0
                } else {
                    1.2 + linha as f64 * (3.6 / (linhas - 1) as f64)
                };
                pos.push((x.min(9.2), y));
            }
        }
        "duas-fileiras" => {
            let metade = (n + 1) / 2;
            for i in 0..n {
                let (fileira, idx, total) = if i < metade {
                    (0, i, metade)
                } else {
                    (1, i - metade, n - metade)
                };
                let x = if total <= 1 {
                    5.0
                } else {
                    1.4 + idx as f64 * (7.2 / (total - 1) as f64)
                };
                pos.push((x, if fileira == 0 { 1.8 } else { 4.2 }));
            }
        }
        _ => {
            // "linha" (e qualquer nome desconhecido cai na linha)
            for i in 0..n {
                let x = if n == 1 {
                    5.0
                } else {
                    1.0 + i as f64 * (8.0 / (n - 1) as f64)
                };
                pos.push((x, 3.0));
            }
        }
    }
    pos
}

/// Trajetória de cada bailarino entre duas formações: pontos
/// intermediários com uma leve curva (desvio perpendicular), como
/// quem dança o caminho em vez de andar em linha reta.
pub fn trajetorias(de: &[(f64, f64)], para: &[(f64, f64)], passos: usize) -> Vec<Vec<(f64, f64)>> {
    de.iter()
        .zip(para.iter())
        .enumerate()
        .map(|(i, (&a, &b))| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            let curva = if i % 2 == 0 { 0.45 } else { -0.45 } * dist.min(1.0);
            let (px, py) = (-dy / dist * curva, dx / dist * curva);
            (0..=passos)
                .map(|k| {
                    let t = k as f64 / passos as f64;
                    let arco = (std::f64::consts::PI * t).sin();
                    (
                        a.0 + dx * t + px * arco,
                        a.1 + dy * t + py * arco,
                    )
                })
                .collect()
        })
        .collect()
}

pub fn distancia_total(trajs: &[Vec<(f64, f64)>]) -> f64 {
    trajs
        .iter()
        .flat_map(|t| t.windows(2))
        .map(|w| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            (dx * dx + dy * dy).sqrt()
        })
        .sum()
}

/// Folha de ensaio exportável (texto puro, pronta para imprimir).
pub fn folha_de_ensaio(
    titulo: &str,
    estilo: &str,
    bpm: u32,
    frases: &[Frase],
    formacao_inicial: &str,
    formacao_final: &str,
    bailarinos: usize,
) -> String {
    let tempos: u32 = frases.iter().map(|f| f.tempos()).sum();
    let mut s = String::new();
    s.push_str(&format!("FOLHA DE ENSAIO — {titulo}\n"));
    s.push_str(&format!(
        "Estilo: {} · Andamento: {} BPM · Bailarinos: {}\n",
        nome_estilo(estilo),
        bpm,
        bailarinos
    ));
    s.push_str(&format!(
        "Formação inicial: {} → final: {}\n",
        nome_formacao(formacao_inicial),
        nome_formacao(formacao_final)
    ));
    s.push_str(&format!(
        "Frases: {} ({} tempos) · Duração: {} s\n\n",
        frases.len(),
        tempos,
        fmt1(duracao_segundos(tempos, bpm))
    ));
    for (i, frase) in frases.iter().enumerate() {
        let inicio = duracao_segundos(i as u32 * 8, bpm);
        s.push_str(&format!(
            "Frase {} (entra aos {} s) — energia média {}\n  {}\n",
            i + 1,
            fmt1(inicio),
            fmt1(frase.energia_media()),
            frase.notacao()
        ));
    }
    s.push_str("\nContagem falada: 5, 6, 7, 8 — e entra. Boa dança!\n");
    s
}

/// A coreografia fixa da demonstração (determinística, offline).
pub struct Demo {
    pub estilo: &'static str,
    pub bpm: u32,
    pub semente: u64,
    pub bailarinos: usize,
    pub frases: Vec<Frase>,
    pub inicial: Vec<(f64, f64)>,
    pub final_: Vec<(f64, f64)>,
    pub trajs: Vec<Vec<(f64, f64)>>,
}

pub fn demo() -> Demo {
    let frases = sequencia("contemporaneo", 827, 4);
    let inicial = formacao("circulo", 8);
    let final_ = formacao("v", 8);
    let trajs = trajetorias(&inicial, &final_, 24);
    Demo {
        estilo: "contemporaneo",
        bpm: 96,
        semente: 827,
        bailarinos: 8,
        frases,
        inicial,
        final_,
        trajs,
    }
}

pub fn relatorio_demo() -> String {
    let d = demo();
    let tempos: u32 = d.frases.iter().map(|f| f.tempos()).sum();
    let mut s = String::new();
    s.push_str("ARA 827 · Coreografia — coreografia de demonstração\n");
    s.push_str(&format!(
        "Estilo: {} · {} BPM · semente {} · {} bailarinos\n",
        nome_estilo(d.estilo),
        d.bpm,
        d.semente,
        d.bailarinos
    ));
    s.push_str(&format!(
        "{} frases de 8 tempos = {} tempos · duração {} s\n",
        d.frases.len(),
        tempos,
        fmt1(duracao_segundos(tempos, d.bpm))
    ));
    for (i, f) in d.frases.iter().enumerate() {
        s.push_str(&format!(
            "Frase {}: {} (energia média {})\n",
            i + 1,
            f.notacao(),
            fmt1(f.energia_media())
        ));
    }
    s.push_str(&format!(
        "Formação: Círculo → V (ponta para a plateia) · distância total dançada: {} m\n",
        fmt1(distancia_total(&d.trajs))
    ));
    s.push_str(&format!(
        "Biblioteca: {} passos em {} estilos\n",
        PASSOS.len(),
        ESTILOS.len()
    ));
    s
}
