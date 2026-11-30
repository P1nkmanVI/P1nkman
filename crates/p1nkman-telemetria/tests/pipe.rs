//! Ponta a ponta no Windows: servidor real, cliente lendo pelo pipe.
#![cfg(windows)]

use p1nkman_telemetria::{Config, Medida, Telemetria};
use std::io::{BufRead, BufReader};
use std::time::{Duration, Instant};

fn nome(sufixo: &str) -> String {
    format!(r"\\.\pipe\p1nkman-telemetry-teste-{}-{sufixo}", std::process::id())
}

fn conectar(nome: &str) -> std::fs::File {
    let t = Instant::now();
    loop {
        match std::fs::File::open(nome) {
            Ok(f) => return f,
            Err(e) if t.elapsed() < Duration::from_secs(5) => {
                let _ = e;
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => panic!("não conectou em {nome}: {e}"),
        }
    }
}

#[test]
fn cliente_recebe_snapshots_e_reconecta() {
    let n = nome("a");
    let t = Telemetria::iniciar(Config { nome_pipe: n.clone(), ..Default::default() }).unwrap();
    t.medir(Medida::LandingTheRestMs, 106.46);
    t.info(|i| i.build_sha256_short = Some("176C2416".into()));
    for _ in 0..30 {
        t.quadro_us(149_100);
    }
    t.evento("WARN", "shader wave64 sem lowering");

    for rodada in 0..2 {
        let f = conectar(&n);
        let mut r = BufReader::new(f);
        let mut linha = String::new();
        r.read_line(&mut linha).unwrap();
        assert!(linha.starts_with("{\"schema_version\":\"1.0.0\""), "rodada {rodada}: {linha}");
        assert!(linha.contains("\"landing_the_rest_ms\":106.46"));
        assert!(linha.contains("\"build_sha256_short\":\"176C2416\""));
        assert!(linha.contains("\"ram_working_set_mib\":"));
        assert!(!linha.contains("\"ram_working_set_mib\":null"), "RAM deve ser medida");
        if rodada == 0 {
            assert!(linha.contains("\"p50_ms\":149.1"), "{linha}");
        }
        // Fecha o cliente; o servidor deve aceitar outro.
    }
    drop(t); // encerra sem travar (desbloqueia o ConnectNamedPipe)
}

#[test]
fn cliente_lento_nao_trava_e_conta_descartes() {
    let n = nome("b");
    let t = Telemetria::iniciar(Config { nome_pipe: n.clone(), capacidade_fila: 2, ..Default::default() }).unwrap();
    let f = conectar(&n);
    // Não lê nada por um tempo: o buffer do pipe (64 KiB) e a fila (2) enchem
    // com eventos grandes; o caminho quente continua livre.
    let grande = "x".repeat(200);
    let inicio = Instant::now();
    let mut chamadas = 0u64;
    while inicio.elapsed() < Duration::from_millis(1500) {
        for _ in 0..1000 {
            t.quadro_us(10_000);
        }
        chamadas += 1000;
        if chamadas.is_multiple_of(50_000) {
            for _ in 0..200 {
                t.evento("WARN", grande.clone());
            }
        }
    }
    // Agora lê: deve haver linhas válidas e dropped_events > 0 em algum momento.
    let mut r = BufReader::new(f);
    let mut maior = 0u64;
    let fim = Instant::now() + Duration::from_secs(3);
    let mut linha = String::new();
    while Instant::now() < fim {
        linha.clear();
        if r.read_line(&mut linha).unwrap_or(0) == 0 {
            break;
        }
        assert!(linha.ends_with("]}\n"), "linha cortada");
        if let Some(p) = linha.find("\"dropped_events\":") {
            let resto = &linha[p + 17..];
            let n: u64 = resto[..resto.find(',').unwrap()].parse().unwrap();
            maior = maior.max(n);
        }
        if maior > 0 {
            break;
        }
    }
    assert!(maior > 0, "esperava descartes com cliente lento");
    drop(r);
    drop(t);
}

#[test]
fn acl_tem_so_system_e_o_usuario() {
    // A DACL é protegida (P) e não inclui Everyone (WD), Anonymous (AN) nem rede (NU).
    let sddl = p1nkman_telemetria::sddl_do_pipe();
    assert!(sddl.starts_with("D:P(A;;GA;;;SY)(A;;GA;;;S-1-5-"), "{sddl}");
    for proibido in [";WD)", ";AN)", ";NU)", ";BU)"] {
        assert!(!sddl.contains(proibido), "{sddl}");
    }
    // E o próprio usuário consegue conectar.
    let t = Telemetria::iniciar(Config { nome_pipe: nome("c"), ..Default::default() }).unwrap();
    let f = conectar(t.nome_pipe());
    drop(f);
    drop(t);
}
