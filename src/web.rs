//! Servidor local (só stdlib, só 127.0.0.1) e a UI-objeto: um ESTÚDIO
//! DE DANÇA — parede de espelho com reflexo, barra de balé, assoalho de
//! madeira em tábuas e bailarinos que dançam entre formações ao som da
//! contagem 1–8. Sem CDN, sem fonte externa.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{
    demo, duracao_segundos, formacao, nome_estilo, relatorio_demo, sequencia, ESTILOS, FORMACOES,
};

pub const PORTA_PADRAO: u16 = 8270;

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 8192];
    let lidos = s.read(&mut buf)?;
    let requisicao = String::from_utf8_lossy(&buf[..lidos]);
    let resposta = responder(&requisicao);
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

fn http(status: &str, tipo: &str, corpo: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn parametro<'a>(consulta: &'a str, nome: &str) -> Option<&'a str> {
    consulta.split('&').find_map(|par| {
        let (k, v) = par.split_once('=')?;
        if k == nome {
            Some(v)
        } else {
            None
        }
    })
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Roteador puro (testável sem abrir socket): recebe a requisição HTTP
/// crua e devolve a resposta crua.
pub fn responder(requisicao: &str) -> String {
    let linha = requisicao.lines().next().unwrap_or("");
    let caminho = linha.split_whitespace().nth(1).unwrap_or("/");
    let (rota, consulta) = caminho.split_once('?').unwrap_or((caminho, ""));
    match rota {
        "/" => http("200 OK", "text/html", PAGINA),
        "/api/health" => http(
            "200 OK",
            "application/json",
            "{\"ok\":true,\"agente\":\"ara827\",\"nome\":\"Coreografia\",\"porta\":8270}",
        ),
        "/api/demo" => {
            let corpo = format!(
                "{{\"relatorio\":\"{}\"}}",
                escapar(&relatorio_demo()).replace('\n', "\\n")
            );
            http("200 OK", "application/json", &corpo)
        }
        "/api/sequencia" => {
            let estilo = parametro(consulta, "estilo").unwrap_or("contemporaneo");
            if !ESTILOS.contains(&estilo) {
                return http("400 Bad Request", "application/json", "{\"erro\":\"estilo desconhecido\"}");
            }
            let bpm: u32 = parametro(consulta, "bpm").and_then(|v| v.parse().ok()).unwrap_or(96);
            let semente: u64 = parametro(consulta, "semente").and_then(|v| v.parse().ok()).unwrap_or(827);
            let frases = sequencia(estilo, semente, 4);
            let tempos: u32 = frases.iter().map(|f| f.tempos()).sum();
            let itens: Vec<String> = frases
                .iter()
                .map(|f| {
                    format!(
                        "{{\"notacao\":\"{}\",\"energia\":{:.1}}}",
                        escapar(&f.notacao()),
                        f.energia_media()
                    )
                })
                .collect();
            let corpo = format!(
                "{{\"estilo\":\"{}\",\"nome\":\"{}\",\"bpm\":{},\"semente\":{},\"tempos\":{},\"duracao_s\":{:.1},\"frases\":[{}]}}",
                estilo,
                nome_estilo(estilo),
                bpm,
                semente,
                tempos,
                duracao_segundos(tempos, bpm),
                itens.join(",")
            );
            http("200 OK", "application/json", &corpo)
        }
        "/api/formacao" => {
            let tipo = parametro(consulta, "tipo").unwrap_or("circulo");
            if !FORMACOES.contains(&tipo) {
                return http("400 Bad Request", "application/json", "{\"erro\":\"formação desconhecida\"}");
            }
            let n: usize = parametro(consulta, "bailarinos")
                .and_then(|v| v.parse().ok())
                .unwrap_or(8)
                .clamp(1, 24);
            let pontos: Vec<String> = formacao(tipo, n)
                .iter()
                .map(|(x, y)| format!("{{\"x\":{x:.2},\"y\":{y:.2}}}"))
                .collect();
            let corpo = format!(
                "{{\"tipo\":\"{tipo}\",\"bailarinos\":{n},\"posicoes\":[{}]}}",
                pontos.join(",")
            );
            http("200 OK", "application/json", &corpo)
        }
        "/api/demo-formacoes" => {
            let d = demo();
            let fmt_pos = |v: &[(f64, f64)]| {
                v.iter()
                    .map(|(x, y)| format!("{{\"x\":{x:.2},\"y\":{y:.2}}}"))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let corpo = format!(
                "{{\"inicial\":[{}],\"final\":[{}]}}",
                fmt_pos(&d.inicial),
                fmt_pos(&d.final_)
            );
            http("200 OK", "application/json", &corpo)
        }
        _ => http("404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 827 · Coreografia — estúdio de dança</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;background:#2b1d12;color:#f3e7d3}
.estudio{max-width:980px;margin:0 auto;padding:18px 16px 30px}
h1{margin:4px 0 2px;font-size:30px;font-weight:normal;letter-spacing:.04em}
h1 b{color:#e8b04b}.sub{color:#cbb391;font-style:italic;margin:0 0 14px}
/* parede de espelho */
.espelho{position:relative;border:10px solid #6b4423;border-bottom:none;border-radius:6px 6px 0 0;
 background:linear-gradient(115deg,#b8cdd4 0%,#dcebee 38%,#a9c0c9 55%,#e6f1f3 78%,#b3c9d1 100%);
 height:300px;overflow:hidden}
.espelho:before,.espelho:after{content:"";position:absolute;top:0;bottom:0;width:3px;background:rgba(90,110,118,.55)}
.espelho:before{left:33.3%}.espelho:after{left:66.6%}
.reflexo{position:absolute;bottom:52px;width:26px;height:64px;opacity:.34;filter:blur(.6px);
 transition:left 1.6s ease-in-out}
.reflexo i{display:block;margin:0 auto;width:14px;height:14px;border-radius:50%;background:#5a4632}
.reflexo b{display:block;margin:2px auto 0;width:6px;height:34px;background:#5a4632;border-radius:3px}
.reflexo s{display:block;margin:0 auto;width:22px;height:16px;border-left:5px solid #5a4632;border-right:5px solid #5a4632;text-decoration:none}
/* barra de balé */
.barra{position:relative;height:34px;background:linear-gradient(#8a5a2b,#6b4423);border-left:10px solid #6b4423;border-right:10px solid #6b4423}
.barra i{position:absolute;left:4%;right:4%;top:6px;height:9px;border-radius:5px;
 background:linear-gradient(#e0aa6e,#b97f42);box-shadow:0 3px 4px rgba(0,0,0,.45)}
.barra b{position:absolute;top:12px;width:6px;height:22px;background:#4c4c4c}
.barra b:nth-child(2){left:8%}.barra b:nth-child(3){left:49%}.barra b:nth-child(4){right:8%}
/* assoalho de madeira */
.chao{position:relative;height:230px;border:10px solid #6b4423;border-top:none;border-radius:0 0 6px 6px;overflow:hidden;
 background:repeating-linear-gradient(90deg,#c98f4e 0 118px,#b57f40 118px 122px),
            repeating-linear-gradient(0deg,rgba(0,0,0,.07) 0 2px,transparent 2px 46px),#c98f4e}
.chao:before{content:"";position:absolute;inset:0;background:linear-gradient(rgba(255,240,210,.20),rgba(60,30,5,.28))}
.bailarino{position:absolute;width:34px;margin-left:-17px;text-align:center;transition:left 1.6s ease-in-out,top 1.6s ease-in-out;z-index:2}
.bailarino i{display:block;margin:0 auto;width:16px;height:16px;border-radius:50%;border:2px solid #fff3dd}
.bailarino b{display:block;margin:1px auto 0;width:7px;height:30px;border-radius:3px}
.bailarino s{display:block;margin:0 auto;width:26px;height:18px;border-left:6px solid;border-right:6px solid;text-decoration:none}
.bailarino span{font-size:11px;background:rgba(43,29,18,.75);color:#ffe9bd;border-radius:8px;padding:0 5px}
.dancando .bailarino i{animation:pulso .5s ease-in-out infinite alternate}
@keyframes pulso{from{transform:translateY(0)}to{transform:translateY(-5px)}}
.contagem{position:absolute;top:10px;right:16px;font-size:52px;color:rgba(74,50,32,.55);font-style:italic;z-index:3}
/* controles: lousa do professor */
.lousa{margin-top:16px;background:#22392e;border:8px solid #6b4423;border-radius:6px;padding:14px 18px;color:#eef3e4}
.lousa h2{margin:0 0 8px;font-size:19px;font-weight:normal;color:#f5e6b8}
.linha{display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin:8px 0}
label{font-size:14px}select,input{background:#f7f0e3;border:1px solid #6b4423;border-radius:4px;padding:5px 7px;font-family:inherit}
button{background:#e8b04b;border:none;border-radius:4px;padding:7px 16px;font-family:inherit;font-size:15px;cursor:pointer;color:#3a2610}
button:hover{background:#f2c266}
#frases{margin:10px 0 0;padding-left:22px;line-height:1.65}
#frases li.ativa{background:rgba(232,176,75,.22);border-radius:4px}
.meta{color:#cfe0c2;font-size:14px}
footer{color:#a98d68;font-size:13px;margin-top:14px;text-align:center}
</style></head><body><div class="estudio">
<h1>ARA <b>827</b> · Coreografia</h1>
<p class="sub">estúdio de dança local — espelho, barra e assoalho; nada sai da sua máquina (127.0.0.1:8270)</p>
<div class="espelho" id="espelho"><div class="contagem" id="contagem">5·6·7·8</div></div>
<div class="barra"><i></i><b></b><b></b><b></b></div>
<div class="chao" id="chao"></div>
<div class="lousa">
<h2>Lousa do ensaio</h2>
<div class="linha">
<label>Estilo <select id="estilo">
<option value="bale">Balé clássico</option>
<option value="contemporaneo" selected>Contemporâneo</option>
<option value="hiphop">Hip-hop</option>
<option value="salsa">Salsa</option></select></label>
<label>BPM <input id="bpm" type="number" value="96" min="40" max="220" style="width:70px"></label>
<label>Semente <input id="semente" type="number" value="827" style="width:80px"></label>
<label>Formação <select id="formacao">
<option value="circulo" selected>Círculo</option><option value="v">V</option>
<option value="linha">Linha</option><option value="diagonal">Diagonal</option>
<option value="xadrez">Xadrez</option><option value="duas-fileiras">Duas fileiras</option></select></label>
<button id="montar">Montar coreografia</button>
<button id="dancar">▶ Dançar (contagem 1–8)</button>
</div>
<p class="meta" id="meta">carregando a demo…</p>
<ol id="frases"></ol>
</div>
<footer>Frases de 8 tempos · formações em palco de 10 × 6 m · folha de ensaio pela CLI: <code>ara827 sequencia --folha</code></footer>
</div>
<script>
const CORES=["#c0392b","#2471a3","#229954","#b7950b","#7d3c98","#ca6f1e","#148f77","#a93226"];
const chao=document.getElementById('chao'),espelho=document.getElementById('espelho');
let bailarinos=[],reflexos=[],timer=null;
function criar(n){chao.querySelectorAll('.bailarino').forEach(e=>e.remove());
 espelho.querySelectorAll('.reflexo').forEach(e=>e.remove());bailarinos=[];reflexos=[];
 for(let i=0;i<n;i++){const d=document.createElement('div');d.className='bailarino';
  d.innerHTML=`<i style="background:${CORES[i%8]}"></i><b style="background:${CORES[i%8]}"></b><s style="border-color:${CORES[i%8]}"></s><span>${i+1}</span>`;
  chao.appendChild(d);bailarinos.push(d);
  const r=document.createElement('div');r.className='reflexo';r.innerHTML='<i></i><b></b><s></s>';
  espelho.appendChild(r);reflexos.push(r);}}
function posicionar(pos){pos.forEach((p,i)=>{if(!bailarinos[i])return;
 bailarinos[i].style.left=(p.x*10)+'%';bailarinos[i].style.top=(8+p.y*13.5)+'%';
 reflexos[i].style.left='calc('+(p.x*10)+'% - 13px)';});}
async function montar(){const estilo=document.getElementById('estilo').value,
 bpm=document.getElementById('bpm').value,semente=document.getElementById('semente').value,
 form=document.getElementById('formacao').value;
 const seq=await(await fetch(`/api/sequencia?estilo=${estilo}&bpm=${bpm}&semente=${semente}`)).json();
 const f=await(await fetch(`/api/formacao?tipo=${form}&bailarinos=8`)).json();
 criar(8);posicionar(f.posicoes);
 document.getElementById('meta').textContent=
  `${seq.nome} a ${seq.bpm} BPM · ${seq.frases.length} frases · ${seq.tempos} tempos · ${String(seq.duracao_s).replace('.',',')} s · formação ${form}`;
 document.getElementById('frases').innerHTML=seq.frases.map(fr=>
  `<li>${fr.notacao} <span class="meta">(energia média ${String(fr.energia).replace('.',',')})</span></li>`).join('');}
async function dancar(){clearInterval(timer);document.body.classList.add('dancando');
 const bpm=+document.getElementById('bpm').value,ms=60000/bpm;
 const formas=['circulo','v','duas-fileiras','diagonal','linha','xadrez'];
 const itens=document.querySelectorAll('#frases li');let tempo=0;
 const passo=async()=>{const frase=Math.floor(tempo/8)%Math.max(itens.length,1);
  document.getElementById('contagem').textContent=(tempo%8)+1;
  itens.forEach((li,i)=>li.classList.toggle('ativa',i===frase));
  if(tempo%8===0){const f=await(await fetch(`/api/formacao?tipo=${formas[Math.floor(tempo/8)%formas.length]}&bailarinos=8`)).json();
   posicionar(f.posicoes);}
  tempo++;if(tempo>=32){clearInterval(timer);document.body.classList.remove('dancando');
   document.getElementById('contagem').textContent='5·6·7·8';}};
 passo();timer=setInterval(passo,ms);}
document.getElementById('montar').onclick=montar;
document.getElementById('dancar').onclick=dancar;
montar();
</script></body></html>
"##;
