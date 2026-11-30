//! Fila limitada de snapshots entre a thread amostradora e a do pipe.
//! Cheia → descarta o mais antigo e conta em `descartados` (nunca cresce sem limite).
//! Nenhuma das duas threads é a de render.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub struct Fila {
    itens: Mutex<VecDeque<String>>,
    sinal: Condvar,
    capacidade: usize,
    pub descartados: AtomicU64,
}

impl Fila {
    pub fn new(capacidade: usize) -> Self {
        let capacidade = capacidade.max(1);
        Fila { itens: Mutex::new(VecDeque::with_capacity(capacidade)), sinal: Condvar::new(), capacidade, descartados: AtomicU64::new(0) }
    }

    pub fn empurrar(&self, s: String) {
        let mut q = self.itens.lock().unwrap_or_else(|e| e.into_inner());
        if q.len() >= self.capacidade {
            q.pop_front();
            self.descartados.fetch_add(1, Ordering::Relaxed);
        }
        q.push_back(s);
        drop(q);
        self.sinal.notify_one();
    }

    /// Espera até `limite` por itens e devolve todos.
    pub fn tirar_todos(&self, limite: Duration) -> Vec<String> {
        let q = self.itens.lock().unwrap_or_else(|e| e.into_inner());
        let (mut q, _) = self.sinal.wait_timeout_while(q, limite, |q| q.is_empty()).unwrap_or_else(|e| e.into_inner());
        q.drain(..).collect()
    }

    pub fn limpar(&self) {
        self.itens.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub fn len(&self) -> usize {
        self.itens.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn acordar(&self) {
        self.sinal.notify_all();
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cheia_descarta_o_mais_antigo() {
        let f = Fila::new(3);
        for i in 0..5 {
            f.empurrar(i.to_string());
        }
        assert_eq!(f.descartados.load(Ordering::Relaxed), 2);
        assert_eq!(f.tirar_todos(Duration::ZERO), vec!["2", "3", "4"]);
        assert!(f.is_empty());
    }

    #[test]
    fn espera_com_limite() {
        let f = Fila::new(4);
        let t = std::time::Instant::now();
        assert!(f.tirar_todos(Duration::from_millis(30)).is_empty());
        assert!(t.elapsed() >= Duration::from_millis(25));
    }
}
