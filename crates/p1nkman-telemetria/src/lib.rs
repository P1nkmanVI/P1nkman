//! # p1nkman-telemetria
//!
//! Produtor de telemetria para o Painel P1nkman (MVP-2).
//!
//! - **Caminho quente** (`quadro`, `medir`): atômicos, sem lock, sem alocação, sem espera.
//! - **Thread amostradora** (2–4 Hz): lê o anel de frametimes, calcula p50/p95/p99 da
//!   janela, lê RAM do processo, monta o snapshot JSON.
//! - **Thread do pipe**: `\\.\pipe\p1nkman-telemetry-<pid>`, somente saída, ACL do usuário,
//!   remotos recusados. Cliente lento → fila cheia descarta o mais antigo e soma em
//!   `dropped_events`. Cliente some → volta a esperar outro.
//!
//! ```no_run
//! use p1nkman_telemetria::{Medida, Telemetria};
//! if let Some(t) = Telemetria::se_pedido() {   // só liga com VICTORY_TELEMETRY=1
//!     t.quadro();                               // a cada Present
//!     t.medir(Medida::LandingTheRestMs, 106.5); // onde a log já calcula a média
//! }
//! ```

pub mod anel;
pub mod fila;
pub mod json;
pub mod memoria;
mod pipe;

pub use json::{Evento, Snapshot};

use anel::AnelQuadros;
use fila::Fila;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Métricas que o emulador publica (último valor vence).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Medida {
    SubmitWaitSettleMs,
    LandingTheRestMs,
    PreparingRefreshesMs,
    DescriptorRecordsMs,
    CardBusyPct,
    VramDedicatedUsedMib,
    VramBudgetMib,
    VramSharedUsedMib,
    DrawsPerFrame,
    DroppedNoPipeline,
    TexturesWaiting,
    TexturesUnmapped,
    HeapViewsRequested,
    HeapViewsCap,
    AmbientSpecularDispatches10s,
    ShadersKnown,
    ShadersReady,
    ShadersPending,
    ShadersFailed,
    FgEstimatedFps,
}
const N_MEDIDAS: usize = Medida::FgEstimatedFps as usize + 1;
/// Bits de um NaN: "nunca medido" → `null` no JSON.
const VAZIO: u64 = 0x7FF8_0000_0000_0000;

/// Dados que mudam raramente (fora do caminho quente).
#[derive(Debug, Clone, Default)]
pub struct Info {
    pub build_sha256_short: Option<String>,
    pub driver_version: Option<String>,
    pub console: Option<String>,
    pub render_res: Option<[u32; 2]>,
    pub output_res: Option<[u32; 2]>,
    pub fg_enabled: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub nome_pipe: String,
    /// Amostragem, limitada a 2–4 Hz.
    pub hz: f64,
    /// Janela (s) para p50/p95/p99.
    pub janela_s: f64,
    pub capacidade_quadros: usize,
    pub capacidade_fila: usize,
    pub max_eventos_pendentes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            nome_pipe: nome_pipe_padrao(std::process::id()),
            hz: 4.0,
            janela_s: 10.0,
            capacidade_quadros: 8192,
            capacidade_fila: 64,
            max_eventos_pendentes: 256,
        }
    }
}

/// SDDL aplicada ao pipe: DACL protegida, só SYSTEM e o usuário do processo.
#[cfg(windows)]
pub fn sddl_do_pipe() -> String {
    pipe::sddl()
}

pub fn nome_pipe_padrao(pid: u32) -> String {
    format!(r"\\.\pipe\p1nkman-telemetry-{pid}")
}

struct Compartilhado {
    cfg: Config,
    inicio: Instant,
    anel: AnelQuadros,
    ultimo_present_ns: AtomicU64,
    medidas: [AtomicU64; N_MEDIDAS],
    eventos: Mutex<VecDeque<Evento>>,
    eventos_descartados: AtomicU64,
    info: Mutex<Info>,
    fila: Fila,
    cliente: AtomicBool,
    parar: AtomicBool,
}

pub struct Telemetria {
    c: Arc<Compartilhado>,
    threads: Vec<JoinHandle<()>>,
}

/// Estado da thread amostradora (público para testes e para o simulador).
#[derive(Default)]
pub struct Amostrador {
    cursor: u64,
    janela: VecDeque<u32>,
    soma_us: u64,
    perdidos: u64,
    seq: u64,
}

impl Telemetria {
    /// Cria sem threads (útil para testes); `iniciar` cria as threads.
    pub fn sem_threads(cfg: Config) -> Self {
        let cap = cfg.capacidade_quadros;
        let fila = cfg.capacidade_fila;
        Telemetria {
            c: Arc::new(Compartilhado {
                cfg,
                inicio: Instant::now(),
                anel: AnelQuadros::new(cap),
                ultimo_present_ns: AtomicU64::new(0),
                medidas: std::array::from_fn(|_| AtomicU64::new(VAZIO)),
                eventos: Mutex::new(VecDeque::new()),
                eventos_descartados: AtomicU64::new(0),
                info: Mutex::new(Info::default()),
                fila: Fila::new(fila),
                cliente: AtomicBool::new(false),
                parar: AtomicBool::new(false),
            }),
            threads: Vec::new(),
        }
    }

    pub fn iniciar(mut cfg: Config) -> std::io::Result<Self> {
        cfg.hz = cfg.hz.clamp(2.0, 4.0);
        let mut t = Self::sem_threads(cfg);
        let c = t.c.clone();
        t.threads.push(
            std::thread::Builder::new().name("p1nkman-telemetria-amostra".into()).spawn(move || {
                let periodo = Duration::from_secs_f64(1.0 / c.cfg.hz);
                let mut a = Amostrador::default();
                while !c.parar.load(Ordering::Acquire) {
                    std::thread::sleep(periodo);
                    let s = montar(&c, &mut a);
                    if c.cliente.load(Ordering::Acquire) {
                        c.fila.empurrar(s.to_json());
                    }
                }
            })?,
        );
        let c = t.c.clone();
        t.threads.push(std::thread::Builder::new().name("p1nkman-telemetria-pipe".into()).spawn(move || servir(&c))?);
        Ok(t)
    }

    /// Instância global, ligada só se `VICTORY_TELEMETRY` for `1`/`on`/`true`.
    /// Desligada, custa uma leitura de `OnceLock` por chamada.
    pub fn se_pedido() -> Option<&'static Telemetria> {
        static G: OnceLock<Option<Telemetria>> = OnceLock::new();
        G.get_or_init(|| {
            let v = std::env::var("VICTORY_TELEMETRY").ok()?;
            if !matches!(v.to_ascii_lowercase().as_str(), "1" | "on" | "true") {
                return None;
            }
            Telemetria::iniciar(Config::default()).ok()
        })
        .as_ref()
    }

    pub fn nome_pipe(&self) -> &str {
        &self.c.cfg.nome_pipe
    }

    /// Chamar uma vez por Present (thread de apresentação). Wait-free.
    #[inline]
    pub fn quadro(&self) {
        let agora = self.c.inicio.elapsed().as_nanos() as u64;
        let ant = self.c.ultimo_present_ns.swap(agora, Ordering::Relaxed);
        if ant != 0 && agora > ant {
            self.quadro_us(((agora - ant) / 1000).min(u32::MAX as u64) as u32);
        }
    }

    /// Frametime já medido pelo chamador, em µs. Wait-free.
    #[inline]
    pub fn quadro_us(&self, us: u32) {
        self.c.anel.escrever(us);
    }

    /// Publica uma medida. Wait-free.
    #[inline]
    pub fn medir(&self, m: Medida, v: f64) {
        self.c.medidas[m as usize].store(if v.is_finite() { v.to_bits() } else { VAZIO }, Ordering::Relaxed);
    }

    /// Volta a medida para "indisponível".
    #[inline]
    pub fn limpar(&self, m: Medida) {
        self.c.medidas[m as usize].store(VAZIO, Ordering::Relaxed);
    }

    pub fn valor(&self, m: Medida) -> Option<f64> {
        let b = self.c.medidas[m as usize].load(Ordering::Relaxed);
        let v = f64::from_bits(b);
        v.is_finite().then_some(v)
    }

    /// Evento/alerta. Nunca bloqueia: com o lock ocupado ou a fila cheia, descarta e conta.
    /// Aloca a String: não chamar por quadro.
    pub fn evento(&self, nivel: &'static str, texto: impl Into<String>) {
        let t_s = self.c.inicio.elapsed().as_secs_f64();
        match self.c.eventos.try_lock() {
            Ok(mut q) if q.len() < self.c.cfg.max_eventos_pendentes => q.push_back(Evento { t_s, nivel, texto: texto.into() }),
            _ => {
                self.c.eventos_descartados.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Atualiza build, driver, resoluções, FG (raramente).
    pub fn info(&self, f: impl FnOnce(&mut Info)) {
        let mut i = self.c.info.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut i);
    }

    pub fn cliente_conectado(&self) -> bool {
        self.c.cliente.load(Ordering::Acquire)
    }

    /// Monta um snapshot agora (o que a thread amostradora faz a cada período).
    pub fn snapshot(&self, a: &mut Amostrador) -> Snapshot {
        montar(&self.c, a)
    }
}

impl Drop for Telemetria {
    fn drop(&mut self) {
        if self.threads.is_empty() {
            return;
        }
        self.c.parar.store(true, Ordering::Release);
        self.c.fila.acordar();
        pipe::cutucar(&self.c.cfg.nome_pipe);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

fn percentil(ord: &[u32], p: f64) -> Option<f64> {
    if ord.is_empty() {
        return None;
    }
    let pos = p / 100.0 * (ord.len() - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    Some((ord[lo] as f64 + (ord[hi] as f64 - ord[lo] as f64) * (pos - lo as f64)) / 1000.0)
}

fn montar(c: &Compartilhado, a: &mut Amostrador) -> Snapshot {
    // Frametimes novos entram na janela; saem os mais antigos além de janela_s.
    let lidos = c.anel.ler_desde(&mut a.cursor);
    a.perdidos += lidos.perdidos;
    for us in lidos.valores_us {
        a.janela.push_back(us);
        a.soma_us += us as u64;
    }
    let lim_us = (c.cfg.janela_s * 1e6) as u64;
    while a.soma_us > lim_us && a.janela.len() > 1 {
        a.soma_us -= a.janela.pop_front().unwrap() as u64;
    }
    let mut ord: Vec<u32> = a.janela.iter().copied().collect();
    ord.sort_unstable();
    let n = ord.len();
    let base_fps = (n > 0 && a.soma_us > 0).then(|| n as f64 * 1e6 / a.soma_us as f64);
    let acima = (n > 0).then(|| 100.0 * ord.iter().filter(|v| **v as f64 > 1e6 / 30.0).count() as f64 / n as f64);

    let m = |x: Medida| {
        let v = f64::from_bits(c.medidas[x as usize].load(Ordering::Relaxed));
        v.is_finite().then_some(v)
    };
    let (ws, commit) = memoria::ram_processo();
    let info = c.info.lock().map(|i| i.clone()).unwrap_or_default();
    let events: Vec<Evento> = c.eventos.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
    a.seq += 1;
    let agora = c.inicio.elapsed();
    Snapshot {
        seq: a.seq,
        pid: std::process::id(),
        timestamp_qpc_us: agora.as_micros() as u64,
        uptime_s: agora.as_secs_f64(),
        build_sha256_short: info.build_sha256_short,
        driver_version: info.driver_version,
        console: info.console,
        render_res: info.render_res,
        output_res: info.output_res,
        fg_enabled: info.fg_enabled,
        dropped_events: c.fila.descartados.load(Ordering::Relaxed) + a.perdidos + c.eventos_descartados.load(Ordering::Relaxed),
        frames_in_window: n as u64,
        window_s: a.soma_us as f64 / 1e6,
        base_fps,
        p50_ms: percentil(&ord, 50.0),
        p95_ms: percentil(&ord, 95.0),
        p99_ms: percentil(&ord, 99.0),
        max_ms: ord.last().map(|v| *v as f64 / 1000.0),
        pct_over_33ms: acima,
        fg_estimated_fps: m(Medida::FgEstimatedFps),
        submitting_wait_settle_ms: m(Medida::SubmitWaitSettleMs),
        landing_the_rest_ms: m(Medida::LandingTheRestMs),
        preparing_refreshes_ms: m(Medida::PreparingRefreshesMs),
        descriptor_records_ms: m(Medida::DescriptorRecordsMs),
        card_busy_pct: m(Medida::CardBusyPct),
        ram_working_set_mib: ws,
        ram_private_commit_mib: commit,
        vram_dedicated_used_mib: m(Medida::VramDedicatedUsedMib),
        vram_budget_mib: m(Medida::VramBudgetMib),
        vram_shared_used_mib: m(Medida::VramSharedUsedMib),
        draws_per_frame: m(Medida::DrawsPerFrame),
        dropped_no_pipeline: m(Medida::DroppedNoPipeline),
        textures_waiting: m(Medida::TexturesWaiting),
        textures_unmapped: m(Medida::TexturesUnmapped),
        heap_views_requested: m(Medida::HeapViewsRequested),
        heap_views_cap: m(Medida::HeapViewsCap),
        ambient_specular_dispatches_10s: m(Medida::AmbientSpecularDispatches10s),
        shaders_known: m(Medida::ShadersKnown),
        shaders_ready: m(Medida::ShadersReady),
        shaders_pending: m(Medida::ShadersPending),
        shaders_failed: m(Medida::ShadersFailed),
        events,
    }
}

fn servir(c: &Compartilhado) {
    while !c.parar.load(Ordering::Acquire) {
        let p = match pipe::criar(&c.cfg.nome_pipe) {
            Ok(p) => p,
            Err(_) => {
                // Nome em uso (outra instância) ou falha transitória: tenta de novo.
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        if p.aguardar_cliente().is_err() || c.parar.load(Ordering::Acquire) {
            continue;
        }
        c.fila.limpar();
        c.cliente.store(true, Ordering::Release);
        'cliente: while !c.parar.load(Ordering::Acquire) {
            for linha in c.fila.tirar_todos(Duration::from_millis(500)) {
                if p.escrever(linha.as_bytes()).is_err() {
                    break 'cliente;
                }
            }
        }
        c.cliente.store(false, Ordering::Release);
        p.desconectar();
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cfg() -> Config {
        Config { janela_s: 1.0, capacidade_quadros: 64, ..Default::default() }
    }

    #[test]
    fn medidas_comecam_indisponiveis() {
        let t = Telemetria::sem_threads(cfg());
        assert_eq!(t.valor(Medida::LandingTheRestMs), None);
        t.medir(Medida::LandingTheRestMs, 106.5);
        assert_eq!(t.valor(Medida::LandingTheRestMs), Some(106.5));
        t.medir(Medida::LandingTheRestMs, f64::NAN);
        assert_eq!(t.valor(Medida::LandingTheRestMs), None);
        let s = t.snapshot(&mut Amostrador::default());
        assert_eq!(s.p50_ms, None);
        assert_eq!(s.base_fps, None);
        assert_eq!(s.vram_dedicated_used_mib, None);
    }

    #[test]
    fn janela_e_percentis() {
        let t = Telemetria::sem_threads(cfg());
        let mut a = Amostrador::default();
        // 10 quadros de 100 ms = 1 s exato de janela.
        for _ in 0..10 {
            t.quadro_us(100_000);
        }
        let s = t.snapshot(&mut a);
        assert_eq!(s.frames_in_window, 10);
        assert!((s.base_fps.unwrap() - 10.0).abs() < 1e-9);
        assert_eq!(s.p50_ms, Some(100.0));
        assert_eq!(s.pct_over_33ms, Some(100.0));
        // Mais 20 quadros de 25 ms: os de 100 ms saem da janela de 1 s.
        for _ in 0..40 {
            t.quadro_us(25_000);
        }
        let s = t.snapshot(&mut a);
        assert_eq!(s.p50_ms, Some(25.0));
        assert_eq!(s.p99_ms, Some(25.0));
        assert_eq!(s.pct_over_33ms, Some(0.0));
        assert_eq!(s.seq, 2);
    }

    #[test]
    fn perdas_do_anel_somam_em_dropped_events() {
        let t = Telemetria::sem_threads(cfg()); // anel de 64
        for _ in 0..200 {
            t.quadro_us(1000);
        }
        let s = t.snapshot(&mut Amostrador::default());
        assert_eq!(s.dropped_events, 200 - 64);
    }

    #[test]
    fn eventos_saem_no_snapshot_e_fila_de_eventos_e_limitada() {
        let mut c = cfg();
        c.max_eventos_pendentes = 2;
        let t = Telemetria::sem_threads(c);
        t.evento("WARN", "um");
        t.evento("WARN", "dois");
        t.evento("WARN", "três");
        let s = t.snapshot(&mut Amostrador::default());
        assert_eq!(s.events.len(), 2);
        assert_eq!(s.dropped_events, 1);
        assert!(t.snapshot(&mut Amostrador::default()).events.is_empty());
    }

    #[test]
    fn quadro_mede_intervalo_entre_presents() {
        let t = Telemetria::sem_threads(cfg());
        t.quadro();
        std::thread::sleep(Duration::from_millis(20));
        t.quadro();
        let s = t.snapshot(&mut Amostrador::default());
        assert_eq!(s.frames_in_window, 1);
        assert!(s.p50_ms.unwrap() >= 19.0, "{:?}", s.p50_ms);
    }
}
