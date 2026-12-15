//! CLI do ARA 827 · Coreografia: demo, sequencia, formacao, grafico, serve.

use std::process::ExitCode;

use ara827::grafico::grafico_svg;
use ara827::nucleo::{
    duracao_segundos, folha_de_ensaio, fmt1, formacao, nome_estilo, nome_formacao,
    passos_do_estilo, relatorio_demo, sequencia, ESTILOS, FORMACOES,
};
use ara827::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 827 · Coreografia — dança, movimento e notação corporal
Frases de 8 tempos, formações no palco e folha de ensaio, 100% local.

Uso:
  ara827 demo                          coreografia de demonstração fixa
  ara827 sequencia [opções]            monta frases de 8 tempos de um estilo
  ara827 formacao [opções]             posições dos bailarinos numa formação
  ara827 passos [--estilo E]           biblioteca de passos
  ara827 grafico [caminho]             gera o SVG do mapa do palco (padrão: assets/grafico.svg)
  ara827 serve [porta]                 estúdio de dança em http://127.0.0.1:8270/
  ara827 help                          esta ajuda
  ara827 --version                     versão

Opções de sequencia:
  --estilo E     bale | contemporaneo | hiphop | salsa (padrão: contemporaneo)
  --bpm N        andamento (padrão: 96)
  --frases N     quantas frases de 8 tempos (padrão: 4)
  --semente N    semente do sequenciador determinístico (padrão: 827)
  --folha        imprime a folha de ensaio completa, pronta para imprimir

Opções de formacao:
  --tipo T       linha | circulo | v | diagonal | xadrez | duas-fileiras
  --bailarinos N quantos bailarinos (padrão: 8)

Exemplos:
  ara827 sequencia --estilo salsa --bpm 180 --frases 6 --folha
  ara827 formacao --tipo circulo --bailarinos 12

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == nome)
        .map(|w| w[1].clone())
}

fn numero<T: std::str::FromStr>(args: &[String], nome: &str, padrao: T) -> T {
    opcao(args, nome)
        .and_then(|v| v.parse().ok())
        .unwrap_or(padrao)
}

fn sequencia_cli(args: &[String]) -> ExitCode {
    let estilo = opcao(args, "--estilo").unwrap_or_else(|| "contemporaneo".into());
    if !ESTILOS.contains(&estilo.as_str()) {
        eprintln!("estilo desconhecido: {estilo} (use {})", ESTILOS.join(", "));
        return ExitCode::from(2);
    }
    let bpm: u32 = numero(args, "--bpm", 96);
    let n_frases: usize = numero(args, "--frases", 4);
    let semente: u64 = numero(args, "--semente", 827);
    let frases = sequencia(&estilo, semente, n_frases);
    if args.iter().any(|a| a == "--folha") {
        print!(
            "{}",
            folha_de_ensaio(
                &format!("{} — semente {}", nome_estilo(&estilo), semente),
                &estilo,
                bpm,
                &frases,
                "circulo",
                "v",
                8,
            )
        );
        return ExitCode::SUCCESS;
    }
    let tempos: u32 = frases.iter().map(|f| f.tempos()).sum();
    println!(
        "{} a {} BPM · {} frases · {} tempos · {} s",
        nome_estilo(&estilo),
        bpm,
        frases.len(),
        tempos,
        fmt1(duracao_segundos(tempos, bpm))
    );
    for (i, f) in frases.iter().enumerate() {
        println!("Frase {}: {} (energia média {})", i + 1, f.notacao(), fmt1(f.energia_media()));
    }
    ExitCode::SUCCESS
}

fn formacao_cli(args: &[String]) -> ExitCode {
    let tipo = opcao(args, "--tipo").unwrap_or_else(|| "circulo".into());
    if !FORMACOES.contains(&tipo.as_str()) {
        eprintln!("formação desconhecida: {tipo} (use {})", FORMACOES.join(", "));
        return ExitCode::from(2);
    }
    let n: usize = numero(args, "--bailarinos", 8);
    println!("{} — {} bailarinos (palco 10 × 6 m, x da esquerda, y do fundo p/ plateia)", nome_formacao(&tipo), n);
    for (i, (x, y)) in formacao(&tipo, n).iter().enumerate() {
        println!("  bailarino {}: x={} m · y={} m", i + 1, fmt1(*x), fmt1(*y));
    }
    ExitCode::SUCCESS
}

fn passos_cli(args: &[String]) -> ExitCode {
    let estilo = opcao(args, "--estilo");
    for e in ESTILOS {
        if estilo.as_deref().map(|s| s != e).unwrap_or(false) {
            continue;
        }
        println!("{}:", nome_estilo(e));
        for p in passos_do_estilo(e) {
            println!(
                "  {:24} nível {} · {:10} · {} tempos · energia {}/5",
                p.nome, p.nivel, p.direcao, p.tempos, p.energia
            );
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            print!("{}", relatorio_demo());
            ExitCode::SUCCESS
        }
        "sequencia" => sequencia_cli(&args[1..]),
        "formacao" => formacao_cli(&args[1..]),
        "passos" => passos_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .and_then(|v| v.parse().ok())
                .unwrap_or(PORTA_PADRAO);
            println!("ARA 827 · Coreografia — estúdio em http://127.0.0.1:{porta}/ (Ctrl+C para parar)");
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor: {e}");
                    ExitCode::from(2)
                }
            }
        }
        "--version" | "version" => {
            println!("ara827 1.0.0");
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::from(2)
        }
    }
}
