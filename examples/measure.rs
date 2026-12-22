//! Browser model benchmark. This deliberately excludes WebView2 and disk I/O.
use serde_json::json;
use std::{hint::black_box, time::Instant};
use vale_browser::{Browser, Profile};
fn main() {
    println!("tabs,construct_us,switch_ns_mean,session_encode_us_mean,session_bytes");
    for count in [10, 25, 50, 100] {
        let mut b = Browser::new(
            Profile {
                restore: true,
                ..Default::default()
            },
            false,
        );
        let start = Instant::now();
        for i in 0..count {
            b.act(
                &json!({"cmd":if i==0{"go"}else{"open"},"text":format!("https://example.org/{i}")}),
            );
        }
        let init = start.elapsed().as_micros();
        let next = json!({"cmd":"next"});
        let start = Instant::now();
        for _ in 0..100000 {
            black_box(b.act(black_box(&next)));
        }
        let switch = start.elapsed().as_nanos() / 100000;
        let start = Instant::now();
        let mut size = 0;
        for _ in 0..1000 {
            size = black_box(serde_json::to_vec(&b.snapshot()).unwrap()).len();
        }
        println!(
            "{count},{init},{switch},{:.2},{size}",
            start.elapsed().as_secs_f64() * 1000.
        );
    }
}
