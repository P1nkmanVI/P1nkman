//! Anel lock-free de frametimes (µs).
//!
//! Escrita (thread de render/present): um `fetch_add` + um `store`, sem alocação,
//! sem lock, sem espera — nunca bloqueia. Cada slot guarda `(número_do_quadro << 32) | µs`,
//! então o leitor detecta slot ainda não escrito ou já sobrescrito e conta como perdido,
//! em vez de ler um valor rasgado. Seguro com mais de um escritor.

use std::sync::atomic::{AtomicU64, Ordering};

pub struct AnelQuadros {
    slots: Box<[AtomicU64]>,
    mascara: u64,
    escritos: AtomicU64,
}

/// Resultado de uma leitura incremental.
#[derive(Debug, Default, PartialEq)]
pub struct Lidos {
    pub valores_us: Vec<u32>,
    /// Quadros que existiram mas foram sobrescritos (ou estavam sendo escritos) antes da leitura.
    pub perdidos: u64,
}

impl AnelQuadros {
    /// `capacidade` é arredondada para potência de 2 (mínimo 16).
    pub fn new(capacidade: usize) -> Self {
        let cap = capacidade.max(16).next_power_of_two();
        AnelQuadros {
            slots: (0..cap).map(|_| AtomicU64::new(u64::MAX)).collect(),
            mascara: cap as u64 - 1,
            escritos: AtomicU64::new(0),
        }
    }

    pub fn capacidade(&self) -> usize {
        self.slots.len()
    }

    /// Caminho quente. Wait-free.
    #[inline]
    pub fn escrever(&self, us: u32) {
        let i = self.escritos.fetch_add(1, Ordering::Relaxed);
        let marcado = ((i & 0xFFFF_FFFF) << 32) | us as u64;
        self.slots[(i & self.mascara) as usize].store(marcado, Ordering::Release);
    }

    pub fn total_escritos(&self) -> u64 {
        self.escritos.load(Ordering::Acquire)
    }

    /// Lê tudo depois de `*cursor` (exclusivo) e avança o cursor.
    pub fn ler_desde(&self, cursor: &mut u64) -> Lidos {
        let fim = self.escritos.load(Ordering::Acquire);
        let cap = self.slots.len() as u64;
        let mut out = Lidos::default();
        let mut i = *cursor;
        if fim > i + cap {
            out.perdidos += fim - cap - i;
            i = fim - cap;
        }
        out.valores_us.reserve((fim - i) as usize);
        while i < fim {
            let v = self.slots[(i & self.mascara) as usize].load(Ordering::Acquire);
            if v >> 32 == (i & 0xFFFF_FFFF) && v != u64::MAX {
                out.valores_us.push(v as u32);
            } else {
                // Ainda não publicado por um escritor concorrente, ou já sobrescrito.
                out.perdidos += 1;
            }
            i += 1;
        }
        *cursor = fim;
        out
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn leitura_simples_e_incremental() {
        let a = AnelQuadros::new(16);
        let mut c = 0;
        for v in 1..=5 {
            a.escrever(v);
        }
        assert_eq!(a.ler_desde(&mut c), Lidos { valores_us: vec![1, 2, 3, 4, 5], perdidos: 0 });
        a.escrever(6);
        assert_eq!(a.ler_desde(&mut c).valores_us, vec![6]);
        assert_eq!(a.ler_desde(&mut c), Lidos::default());
    }

    #[test]
    fn saturacao_e_volta_do_anel() {
        let a = AnelQuadros::new(16);
        let mut c = 0;
        for v in 0..100u32 {
            a.escrever(v);
        }
        let l = a.ler_desde(&mut c);
        // Só os últimos 16 sobrevivem; 84 contados como perdidos.
        assert_eq!(l.valores_us, (84..100).collect::<Vec<_>>());
        assert_eq!(l.perdidos, 84);
        assert_eq!(c, 100);
        // Várias voltas depois, de novo.
        for v in 0..1000u32 {
            a.escrever(v);
        }
        let l = a.ler_desde(&mut c);
        assert_eq!(l.valores_us.len(), 16);
        assert_eq!(l.perdidos, 1000 - 16);
        assert_eq!(*l.valores_us.last().unwrap(), 999);
    }

    #[test]
    fn capacidade_arredondada() {
        assert_eq!(AnelQuadros::new(1).capacidade(), 16);
        assert_eq!(AnelQuadros::new(1000).capacidade(), 1024);
    }

    #[test]
    fn escritores_concorrentes_sem_valor_rasgado() {
        // 4 escritores e 1 leitor ao mesmo tempo. Cada escritor grava um valor
        // que identifica a thread (1..=4). Invariantes: nada fora de 1..=4 e
        // lidos + perdidos == escritos.
        let a = Arc::new(AnelQuadros::new(256));
        let por_thread = 200_000u64;
        let mut hs = Vec::new();
        for t in 1..=4u32 {
            let a = a.clone();
            hs.push(std::thread::spawn(move || {
                for _ in 0..por_thread {
                    a.escrever(t);
                }
            }));
        }
        let leitor = {
            let a = a.clone();
            std::thread::spawn(move || {
                let mut c = 0u64;
                let (mut lidos, mut perdidos) = (0u64, 0u64);
                loop {
                    let l = a.ler_desde(&mut c);
                    assert!(l.valores_us.iter().all(|v| (1..=4).contains(v)), "valor rasgado");
                    lidos += l.valores_us.len() as u64;
                    perdidos += l.perdidos;
                    if c >= 4 * por_thread {
                        return (lidos, perdidos);
                    }
                    std::hint::spin_loop();
                }
            })
        };
        for h in hs {
            h.join().unwrap();
        }
        let (lidos, perdidos) = leitor.join().unwrap();
        assert_eq!(lidos + perdidos, 4 * por_thread);
    }
}
