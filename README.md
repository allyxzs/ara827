<p align="center">
  <img src="assets/logo.svg" width="120" alt="Logo do ARA 827 · Coreografia: bailarina diante do espelho, barra de balé e assoalho de madeira">
</p>

# ARA 827 · Coreografia

> **5, 6, 7, 8 — e entra.**

![Demonstração do ARA 827 · Coreografia: os oito bailarinos dançando do círculo para o V no estúdio, com a contagem avançando](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:8270` · `sem crates externas` · `MIT`

Dança, movimento e notação corporal na sua máquina: **biblioteca de 32
passos** em quatro estilos (balé clássico, contemporâneo, hip-hop e
salsa), **frases de 8 tempos** com notação por contagens
(`1-2 plié · 3-6 pirouette · 7-8 relevé`), **sequenciador
determinístico** por semente, **formações espaciais** num palco de
10 × 6 m com trajetórias dançadas entre elas e **folha de ensaio**
exportável para imprimir e levar para a sala. Nenhum dado sai do
computador: não há conta, nuvem, telemetria nem fonte externa.

![Print do estúdio de dança do ARA 827: espelho com reflexos, barra de balé, assoalho e os bailarinos em V](assets/print.png)

![Mapa do palco em SVG gerado pelo próprio código: grade de 1 m, trajetórias tracejadas do círculo para o V e bailarinos numerados](assets/grafico.svg)

## O que ele faz

| Peça | Como funciona |
|---|---|
| Biblioteca de passos | 32 passos (8 por estilo), cada um com nível (1–3), direção, tempos que ocupa (2 ou 4) e energia (1–5) |
| Frase de 8 tempos | A unidade da coreografia: passos somando exatamente 8 tempos, sem repetir o mesmo passo duas vezes seguidas |
| Notação por contagens | `1-2 espiral do tronco · 3-6 rolamento no chão · 7-8 balanço pendular` — do jeito que se fala no ensaio |
| Sequenciador determinístico | Mesma semente → mesma coreografia, em qualquer máquina (LCG próprio, sem relógio nem rede) |
| Duração pelo BPM | 32 tempos a 96 BPM = 20,0 s; a folha marca em que segundo cada frase entra |
| Formações | Linha, círculo, V, diagonal, xadrez e duas fileiras, com posições em metros num palco de 10 × 6 |
| Trajetórias | O caminho curvo de cada bailarino entre duas formações e a distância total dançada |
| Folha de ensaio | Texto puro pronto para imprimir: estilo, BPM, formações, frases com contagens e energia média |

## Demonstração (valores reais)

`./bin/ara827 demo` monta sempre a mesma coreografia — contemporâneo a
96 BPM, semente 827, 8 bailarinos saindo do círculo para o V:

```text
ARA 827 · Coreografia — coreografia de demonstração
Estilo: Contemporâneo · 96 BPM · semente 827 · 8 bailarinos
4 frases de 8 tempos = 32 tempos · duração 20,0 s
Frase 1: 1-2 espiral do tronco · 3-6 rolamento no chão · 7-8 balanço pendular (energia média 1,5)
Frase 2: 1-2 espiral do tronco · 3-6 rolamento no chão · 7-8 suspensão (energia média 1,8)
Frase 3: 1-4 queda e recuperação · 5-8 corrida em curva (energia média 3,5)
Frase 4: 1-2 contração · 3-6 corrida em curva · 7-8 suspensão (energia média 3,0)
Formação: Círculo → V (ponta para a plateia) · distância total dançada: 35,7 m
Biblioteca: 32 passos em 4 estilos
```

A leitura coreográfica: a peça **começa no chão e cresce** — energia
média 1,5 nas frases de abertura (espiral, rolamento) e 3,5 no clímax
da frase 3 (queda e recuperação, corrida em curva), enquanto os oito
bailarinos percorrem juntos **35,7 m** de trajetória até fechar no V.

## Como rodar

Pré-requisito: Rust (`cargo`) instalado. Nenhuma crate é baixada — só a
stdlib.

```sh
cargo build --release
./bin/ara827 demo        # coreografia de demonstração
./bin/ara827 serve       # estúdio em http://127.0.0.1:8270/
./bin/ara827 help        # todos os comandos
```

Ou pelo Makefile: `make demo`, `make serve`, `make test`, `make grafico`,
`make assets`, `make check` (testes + gráfico conferido byte a byte).

### CLI

```text
ara827 demo                          coreografia de demonstração fixa
ara827 sequencia [opções]            monta frases de 8 tempos de um estilo
ara827 formacao [opções]             posições dos bailarinos numa formação
ara827 passos [--estilo E]           biblioteca de passos
ara827 grafico [caminho]             gera o SVG do mapa do palco (padrão: assets/grafico.svg)
ara827 serve [porta]                 estúdio de dança em http://127.0.0.1:8270/
ara827 help                          esta ajuda
ara827 --version                     versão
```

Opções de `sequencia`: `--estilo bale|contemporaneo|hiphop|salsa`,
`--bpm N`, `--frases N`, `--semente N` e `--folha` (folha de ensaio
completa). Opções de `formacao`: `--tipo
linha|circulo|v|diagonal|xadrez|duas-fileiras` e `--bailarinos N`.

Exemplos reais:

```sh
./bin/ara827 sequencia --estilo salsa --bpm 180 --frases 2
# Salsa a 180 BPM · 2 frases · 16 tempos · 5,3 s
# Frase 1: 1-4 volta simples · 5-8 suzy Q (energia média 3,0)
# Frase 2: 1-4 volta dupla · 5-8 básico frente-trás (energia média 3,0)

./bin/ara827 formacao --tipo v --bailarinos 4
# V (ponta para a plateia) — 4 bailarinos (palco 10 × 6 m, ...)
#   bailarino 1: x=1,2 m · y=1,2 m
#   bailarino 2: x=3,7 m · y=3,6 m
#   bailarino 3: x=6,3 m · y=3,6 m
#   bailarino 4: x=8,8 m · y=1,2 m

./bin/ara827 sequencia --folha   # folha de ensaio da demo, pronta p/ imprimir
```

O arquivo `exemplo/coreografia.txt` guarda os comandos que reproduzem
a demonstração.

## O estúdio web

`./bin/ara827 serve` abre um **estúdio de dança** em
`http://127.0.0.1:8270/`: parede de espelho com o reflexo dos
bailarinos, barra de balé, assoalho de madeira em tábuas e a lousa do
professor. Escolha estilo, BPM, semente e formação, monte a
coreografia e aperte **Dançar**: a contagem 1–8 avança no andamento
escolhido, a frase atual acende na lousa e os oito bailarinos migram
de formação em formação (círculo → V → duas fileiras → diagonal →
linha → xadrez) a cada frase. Tudo inline, sem CDN e sem fonte
externa; o servidor escuta só em `127.0.0.1`.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara827","nome":"Coreografia","porta":8270}` |
| `GET /api/demo` | relatório da demonstração em texto |
| `GET /api/sequencia?estilo=salsa&bpm=180&semente=5` | frases com notação, energia, tempos e duração |
| `GET /api/formacao?tipo=v&bailarinos=8` | posições (x, y) em metros de cada bailarino |
| `GET /api/demo-formacoes` | posições iniciais (círculo) e finais (V) da demo |

## Testes

```sh
cargo test
```

12 testes de integração cobrem a biblioteca (4 estilos × 8 passos),
frases somando sempre 8 tempos, determinismo do sequenciador,
notação, duração pelo BPM, formações dentro do palco, simetria do
círculo, valores fixos da demo, folha de ensaio, gráfico SVG
determinístico, rotas do servidor (health, sequência, formação,
página, erros) e o binário (`demo`, `--version`).

## Privacidade

100% local: sem rede, sem conta, sem telemetria. O servidor escuta
apenas em `127.0.0.1:8270` e nada é gravado em disco além do que você
pedir explicitamente (o `grafico.svg`). É o agente **827** da família
ARA, na família 8xx Criação & Mídia.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.
