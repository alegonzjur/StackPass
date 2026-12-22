//! Mide cuánto tarda Argon2id con los parámetros candidatos (decisión 4).
//!
//! cargo run --release -p stackpass-core --example medir_argon2
//!
//! El núcleo activa `argon2/parallel` (D1.1), así que se mide en paralelo.

use std::time::{Duration, Instant};

use argon2::{Algorithm, Argon2, Params, Version};

const REPETICIONES: usize = 5;

fn medir(memoria_mib: u32, pasadas: u32, hilos: u32) -> Duration {
    let params =
        Params::new(memoria_mib * 1024, pasadas, hilos, Some(32)).expect("parámetros válidos");
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut tiempos: Vec<Duration> = (0..REPETICIONES)
        .map(|_| {
            let mut clave = [0u8; 32];
            let inicio = Instant::now();
            argon2
                .hash_password_into(b"contrasena de prueba larga", &[7u8; 16], &mut clave)
                .expect("derivación");
            inicio.elapsed()
        })
        .collect();
    tiempos.sort();
    tiempos[REPETICIONES / 2]
}

fn main() {
    println!("Memoria  Pasadas  Hilos  Mediana de {REPETICIONES}");
    for memoria in [64, 128, 256, 512] {
        let tiempo = medir(memoria, 3, 4);
        println!(
            "{memoria:>4} MiB  {:>7}  {:>5}  {:.2} s",
            3,
            4,
            tiempo.as_secs_f64()
        );
    }
}
