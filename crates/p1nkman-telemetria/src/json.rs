//! Snapshot do protocolo (schema 1.0.0) e sua serialização em JSON de uma linha.
//! Sem dependências: o P1nkman não precisa ganhar serde por causa disto.
//! `None` vira `null` (indisponível) — nunca zero inventado.

use std::fmt::Write;

pub const SCHEMA: &str = "1.0.0";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Evento {
    pub t_s: f64,
    pub nivel: &'static str,
    pub texto: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub seq: u64,
    pub pid: u32,
    pub timestamp_qpc_us: u64,
    pub uptime_s: f64,
    pub build_sha256_short: Option<String>,
    pub driver_version: Option<String>,
    pub console: Option<String>,
    pub render_res: Option<[u32; 2]>,
    pub output_res: Option<[u32; 2]>,
    pub fg_enabled: Option<bool>,
    pub dropped_events: u64,
    // frame_metrics
    pub frames_in_window: u64,
    pub window_s: f64,
    pub base_fps: Option<f64>,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub pct_over_33ms: Option<f64>,
    pub fg_estimated_fps: Option<f64>,
    // cpu_sync_ms
    pub submitting_wait_settle_ms: Option<f64>,
    pub landing_the_rest_ms: Option<f64>,
    pub preparing_refreshes_ms: Option<f64>,
    pub descriptor_records_ms: Option<f64>,
    pub card_busy_pct: Option<f64>,
    // memory_mib
    pub ram_working_set_mib: Option<f64>,
    pub ram_private_commit_mib: Option<f64>,
    pub vram_dedicated_used_mib: Option<f64>,
    pub vram_budget_mib: Option<f64>,
    pub vram_shared_used_mib: Option<f64>,
    // render_counters
    pub draws_per_frame: Option<f64>,
    pub dropped_no_pipeline: Option<f64>,
    pub textures_waiting: Option<f64>,
    pub textures_unmapped: Option<f64>,
    pub heap_views_requested: Option<f64>,
    pub heap_views_cap: Option<f64>,
    pub ambient_specular_dispatches_10s: Option<f64>,
    // shaders (contagens absolutas)
    pub shaders_known: Option<f64>,
    pub shaders_ready: Option<f64>,
    pub shaders_pending: Option<f64>,
    pub shaders_failed: Option<f64>,
    pub events: Vec<Evento>,
}

fn num(s: &mut String, v: Option<f64>) {
    match v.filter(|x| x.is_finite()) {
        Some(x) if x.fract() == 0.0 && x.abs() < 9e15 => {
            let _ = write!(s, "{}", x as i64);
        }
        Some(x) => {
            let _ = write!(s, "{}", (x * 1000.0).round() / 1000.0);
        }
        None => s.push_str("null"),
    }
}

fn texto(s: &mut String, v: Option<&str>) {
    let Some(v) = v else {
        s.push_str("null");
        return;
    };
    s.push('"');
    for c in v.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

fn par(s: &mut String, v: Option<[u32; 2]>) {
    match v {
        Some([a, b]) => {
            let _ = write!(s, "[{a},{b}]");
        }
        None => s.push_str("null"),
    }
}

macro_rules! campos {
    ($s:ident, $self:ident; $($k:literal => $v:ident),* $(,)?) => {{
        let mut primeiro = true;
        $(
            if !primeiro { $s.push(','); }
            primeiro = false;
            $s.push_str(concat!("\"", $k, "\":"));
            num($s, $self.$v);
        )*
        let _ = primeiro;
    }};
}

impl Snapshot {
    /// Uma linha JSON terminada em `\n`.
    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(1536);
        let _ = write!(s, "{{\"schema_version\":\"{SCHEMA}\",\"seq\":{},\"pid\":{},\"timestamp_qpc_us\":{},\"uptime_s\":", self.seq, self.pid, self.timestamp_qpc_us);
        num(&mut s, Some(self.uptime_s));
        s.push_str(",\"build_sha256_short\":");
        texto(&mut s, self.build_sha256_short.as_deref());
        s.push_str(",\"driver_version\":");
        texto(&mut s, self.driver_version.as_deref());
        s.push_str(",\"console\":");
        texto(&mut s, self.console.as_deref());
        s.push_str(",\"render_res\":");
        par(&mut s, self.render_res);
        s.push_str(",\"output_res\":");
        par(&mut s, self.output_res);
        s.push_str(",\"fg_enabled\":");
        s.push_str(match self.fg_enabled {
            Some(true) => "true",
            Some(false) => "false",
            None => "null",
        });
        let _ = write!(s, ",\"dropped_events\":{}", self.dropped_events);

        let _ = write!(s, ",\"frame_metrics\":{{\"frames_in_window\":{},\"window_s\":", self.frames_in_window);
        num(&mut s, Some(self.window_s));
        s.push(',');
        {
            let s = &mut s;
            campos!(s, self; "base_fps" => base_fps, "p50_ms" => p50_ms, "p95_ms" => p95_ms, "p99_ms" => p99_ms,
                "max_ms" => max_ms, "pct_over_33ms" => pct_over_33ms, "fg_estimated_fps" => fg_estimated_fps);
        }
        s.push_str("},\"cpu_sync_ms\":{");
        {
            let s = &mut s;
            campos!(s, self; "submitting_wait_settle_ms" => submitting_wait_settle_ms, "landing_the_rest_ms" => landing_the_rest_ms,
                "preparing_refreshes_ms" => preparing_refreshes_ms, "descriptor_records_ms" => descriptor_records_ms,
                "card_busy_pct" => card_busy_pct);
        }
        s.push_str("},\"memory_mib\":{");
        {
            let s = &mut s;
            campos!(s, self; "ram_working_set_mib" => ram_working_set_mib, "ram_private_commit_mib" => ram_private_commit_mib,
                "vram_dedicated_used_mib" => vram_dedicated_used_mib, "vram_budget_mib" => vram_budget_mib,
                "vram_shared_used_mib" => vram_shared_used_mib);
        }
        s.push_str("},\"render_counters\":{");
        {
            let s = &mut s;
            campos!(s, self; "draws_per_frame" => draws_per_frame, "dropped_no_pipeline" => dropped_no_pipeline,
                "textures_waiting" => textures_waiting, "textures_unmapped" => textures_unmapped,
                "heap_views_requested" => heap_views_requested, "heap_views_cap" => heap_views_cap,
                "ambient_specular_dispatches_10s" => ambient_specular_dispatches_10s);
        }
        s.push_str("},\"shaders\":{");
        {
            let s = &mut s;
            campos!(s, self; "known" => shaders_known, "ready" => shaders_ready, "pending" => shaders_pending, "failed" => shaders_failed);
        }
        s.push_str("},\"events\":[");
        for (i, e) in self.events.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str("{\"t_s\":");
            num(&mut s, Some(e.t_s));
            s.push_str(",\"level\":");
            texto(&mut s, Some(e.nivel));
            s.push_str(",\"text\":");
            texto(&mut s, Some(&e.texto));
            s.push('}');
        }
        s.push_str("]}\n");
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nulos_e_escape() {
        let s = Snapshot {
            seq: 3,
            pid: 42,
            base_fps: Some(6.7),
            p50_ms: Some(149.1),
            p95_ms: None,
            vram_dedicated_used_mib: Some(11044.0),
            render_res: Some([1280, 720]),
            fg_enabled: Some(false),
            events: vec![Evento { t_s: 1.5, nivel: "WARN", texto: "aspas \" e \\barra\nlinha".into() }],
            ..Default::default()
        };
        let j = s.to_json();
        assert!(j.ends_with("]}\n"));
        assert_eq!(j.matches('\n').count(), 1, "deve ser uma linha só");
        assert!(j.contains("\"schema_version\":\"1.0.0\""));
        assert!(j.contains("\"base_fps\":6.7"));
        assert!(j.contains("\"p95_ms\":null"));
        assert!(j.contains("\"vram_dedicated_used_mib\":11044"));
        assert!(j.contains("\"render_res\":[1280,720]"));
        assert!(j.contains("\"ram_working_set_mib\":null"));
        assert!(j.contains(r#"aspas \" e \\barra\nlinha"#));
        assert!(!j.contains("NaN"));
    }

    #[test]
    fn nao_finito_vira_null() {
        let s = Snapshot { base_fps: Some(f64::NAN), p50_ms: Some(f64::INFINITY), ..Default::default() };
        let j = s.to_json();
        assert!(j.contains("\"base_fps\":null"));
        assert!(j.contains("\"p50_ms\":null"));
    }
}
